use crate::html::{
    DropFn, Header, Record, RenderFn, drop_closure, render_closure, render_template,
};
use crate::{Buffer, Html};
use alloc::alloc::{Layout, alloc, dealloc, handle_alloc_error};
use core::fmt;
use core::mem;
use core::ptr::{self, NonNull};
use core::sync::atomic::{AtomicIsize, AtomicPtr, Ordering};

/// What everything in a chunk is aligned to. Records that need more than
/// this get extra room to be moved up into.
const ALIGN: usize = 16;
const HEADER_SIZE: usize = size_of::<Chunk>();
/// What we guess the allocator adds to a chunk. Chunks are sized so that
/// they're a round number with this on top, which wastes the least memory.
const MALLOC_OVERHEAD: usize = 16;
const PAGE_SIZE: usize = 4096;

/// Keeps what templates capture, so that an [`Html`] is only a pointer.
///
/// Every [`html!`](crate::html) puts its closure into the scope it's given.
/// Dropping the `Html` drops the closure, but the memory is only given back
/// by [`reset`](Scope::reset) or by dropping the scope, so a scope should
/// live for about one render.
///
/// A scope can be used from several threads at once, and can be held across
/// an `.await`.
pub struct Scope {
    /// The chunk that records are currently taken from. Never null.
    chunk: AtomicPtr<Chunk>,
}

/// The header of a block of memory, which is followed by `capacity` bytes
/// that records are handed out from, last byte first.
#[repr(C, align(16))]
struct Chunk {
    /// The chunk that was in use before this one, or null.
    prev: *mut Chunk,
    capacity: usize,
    /// How many of the bytes haven't been handed out. This goes below zero
    /// when two threads race for the last of them, and then stays there.
    free: AtomicIsize,
}

struct Empty(Chunk);

// SAFETY: `EMPTY` is never written to, as nothing fits into it.
unsafe impl Sync for Empty {}

/// What a scope points to before it has any memory, so that taking a record
/// doesn't have to check for that.
static EMPTY: Empty = Empty(Chunk {
    prev: ptr::null_mut(),
    capacity: 0,
    free: AtomicIsize::new(0),
});

const EMPTY_CHUNK: *mut Chunk = (&raw const EMPTY.0).cast_mut();

impl Chunk {
    /// Allocates a chunk with room for `size` bytes, or twice the capacity
    /// of `prev` if that's more.
    fn new(prev: *mut Chunk, size: usize) -> *mut Chunk {
        // SAFETY: `prev` is `EMPTY_CHUNK` or a chunk of the scope.
        let doubled = unsafe { (*prev).capacity }.saturating_mul(2);
        let overhead = HEADER_SIZE + MALLOC_OVERHEAD;
        let total = size
            .max(doubled)
            .checked_add(overhead)
            .expect("capacity overflow");
        let total = if total <= PAGE_SIZE {
            PAGE_SIZE
        } else {
            total
                .checked_next_multiple_of(PAGE_SIZE)
                .expect("capacity overflow")
        };
        let capacity = total - overhead;

        let layout = Chunk::layout(capacity);
        // SAFETY: `layout` isn't zero sized.
        let chunk = unsafe { alloc(layout) }.cast::<Chunk>();
        if chunk.is_null() {
            handle_alloc_error(layout);
        }
        // SAFETY: We just allocated this with room for the header.
        unsafe {
            chunk.write(Chunk {
                prev: if prev == EMPTY_CHUNK {
                    ptr::null_mut()
                } else {
                    prev
                },
                capacity,
                free: AtomicIsize::new(capacity as isize),
            });
        }
        chunk
    }

    fn layout(capacity: usize) -> Layout {
        Layout::from_size_align(HEADER_SIZE + capacity, ALIGN).expect("capacity overflow")
    }

    /// Takes `size` bytes out of `chunk`, if it has that many left.
    ///
    /// # Safety
    ///
    /// `chunk` has to be `EMPTY_CHUNK` or a chunk of a scope that's borrowed.
    unsafe fn take(chunk: *mut Chunk, size: usize) -> Option<*mut u8> {
        // SAFETY: The caller says that `chunk` is valid.
        let free = unsafe { &(*chunk).free };
        // This is only here to keep a full chunk from being counted down
        // forever. The subtraction below is what decides who gets the bytes.
        if free.load(Ordering::Relaxed) < size as isize {
            return None;
        }
        let left = free.fetch_sub(size as isize, Ordering::Relaxed) - size as isize;
        if left < 0 {
            return None;
        }
        // SAFETY: `left..left + size` is inside the chunk's capacity, and
        // nobody else was handed any of it.
        Some(unsafe { chunk.cast::<u8>().add(HEADER_SIZE + left as usize) })
    }

    /// Frees `chunk` and every chunk before it.
    ///
    /// # Safety
    ///
    /// `chunk` has to be null or come from [`Chunk::new`], and nothing may
    /// point into it or the chunks before it.
    unsafe fn free_all(mut chunk: *mut Chunk) {
        while !chunk.is_null() {
            // SAFETY: The caller says that `chunk` is valid and unused.
            unsafe {
                let (prev, capacity) = ((*chunk).prev, (*chunk).capacity);
                dealloc(chunk.cast(), Chunk::layout(capacity));
                chunk = prev;
            }
        }
    }
}

/// Puts the closure `$f` into `$scope` with `$render` as what renders it,
/// and evaluates to its `Html`. This is a macro so that the two functions
/// which use it don't share a generic one that's compiled for every template.
macro_rules! put {
    ($scope:expr, $f:expr, $render:ident) => {{
        let size = const { size_of::<Record<F>>().next_multiple_of(ALIGN) };
        let header = if const { align_of::<Record<F>>() > ALIGN } {
            let drop = const {
                if mem::needs_drop::<F>() {
                    Some(drop_closure::<F> as DropFn)
                } else {
                    None
                }
            };
            $scope.record_aligned(size, const { align_of::<Record<F>>() }, $render::<F>, drop)
        } else if const { mem::needs_drop::<F>() } {
            let (render, drop) = ($render::<F>, drop_closure::<F>);
            match size {
                32 => $scope.record_dropped_32(render, drop),
                48 => $scope.record_dropped_48(render, drop),
                64 => $scope.record_dropped_64(render, drop),
                80 => $scope.record_dropped_80(render, drop),
                _ => $scope.record_dropped(size, render, drop),
            }
        } else {
            let render = $render::<F>;
            match size {
                32 => $scope.record_32(render),
                48 => $scope.record_48(render),
                64 => $scope.record_64(render),
                80 => $scope.record_80(render),
                _ => $scope.record(size, render),
            }
        };
        // SAFETY: `header` is ours for as long as `self` is borrowed, and
        // it's the start of memory that's sized and aligned for a
        // `Record<F>`. The `Html` we return is the only pointer to it.
        unsafe {
            let record = header.as_ptr() as *mut Record<F>;
            (&raw mut (*record).closure).write($f);
            Html::from_header(header)
        }
    }};
}

/// Defines `record` and `record_dropped` for one size each, which saves the
/// templates that fit from having to pass it.
macro_rules! sized_records {
    ($($record:ident $dropped:ident $size:literal)*) => {$(
        #[allow(improper_ctypes_definitions)]
        extern "C" fn $record(&self, render: RenderFn) -> NonNull<Header> {
            self.record($size, render)
        }

        #[allow(improper_ctypes_definitions)]
        extern "C" fn $dropped(&self, render: RenderFn, drop: DropFn) -> NonNull<Header> {
            self.record_dropped($size, render, drop)
        }
    )*};
}

impl Scope {
    /// Creates an empty scope. It doesn't allocate until it's used.
    pub const fn new() -> Self {
        Scope {
            chunk: AtomicPtr::new(EMPTY_CHUNK),
        }
    }

    /// Creates a scope with room for `capacity` bytes of captures.
    pub fn with_capacity(capacity: usize) -> Self {
        let scope = Scope::new();
        if capacity > 0 {
            scope
                .chunk
                .store(Chunk::new(EMPTY_CHUNK, capacity), Ordering::Release);
        }
        scope
    }

    /// Creates an `Html` that calls `f` to render itself.
    // This is compiled again for every template, so all it does is make one
    // call that isn't generic and move the closure into place.
    #[inline]
    pub fn html<'a, F>(&'a self, f: F) -> Html<'a>
    where
        F: Fn(&mut Buffer) + Send + Sync + 'a,
    {
        put!(self, f, render_closure)
    }

    /// Creates an `Html` for the template of a component.
    ///
    /// It differs from [`html`](Scope::html) in that rendering it goes
    /// through [`call`](crate::__private::call), which is where a template
    /// that can also be rendered in place is kept.
    #[doc(hidden)]
    #[inline]
    pub fn template<'a, F>(&'a self, f: F) -> Html<'a>
    where
        F: Fn(&mut Buffer) + Send + Sync + 'a,
    {
        put!(self, f, render_template)
    }

    /// Gives back the memory of everything that was put in the scope, and
    /// keeps the largest piece of it around for reuse.
    pub fn reset(&mut self) {
        let chunk = *self.chunk.get_mut();
        if chunk == EMPTY_CHUNK {
            return;
        }
        // SAFETY: `chunk` is a chunk of ours, and nothing points into any of
        // them, as that would borrow `self`.
        unsafe {
            Chunk::free_all((*chunk).prev);
            (*chunk).prev = ptr::null_mut();
            *(*chunk).free.get_mut() = (*chunk).capacity as isize;
        }
    }

    // The three functions below are `extern "C"` because that keeps them from
    // unwinding. A template would otherwise need code that drops what it
    // captured in case making its record panics. Running out of memory
    // aborts either way.

    /// Takes a record of `size` bytes, which has to be a multiple of `ALIGN`,
    /// and writes its header.
    #[allow(improper_ctypes_definitions)]
    extern "C" fn record(&self, size: usize, render: RenderFn) -> NonNull<Header> {
        write_header(self.take(size), render, None)
    }

    /// Does what [`record`](Scope::record) does for a closure that has to be
    /// dropped.
    #[allow(improper_ctypes_definitions)]
    extern "C" fn record_dropped(
        &self,
        size: usize,
        render: RenderFn,
        drop: DropFn,
    ) -> NonNull<Header> {
        write_header(self.take(size), render, Some(drop))
    }

    sized_records! {
        record_32 record_dropped_32 32
        record_48 record_dropped_48 48
        record_64 record_dropped_64 64
        record_80 record_dropped_80 80
    }

    /// Does what [`record`](Scope::record) does for a closure that's aligned
    /// to more than `ALIGN`.
    #[allow(improper_ctypes_definitions)]
    extern "C" fn record_aligned(
        &self,
        size: usize,
        align: usize,
        render: RenderFn,
        drop: Option<DropFn>,
    ) -> NonNull<Header> {
        // We take enough extra to be able to move the record up to where
        // it's aligned.
        let start = self.take(size + align);
        // SAFETY: `align` bytes were added for this.
        let start = unsafe { start.add(start.align_offset(align)) };
        write_header(start, render, drop)
    }

    /// Takes `size` bytes, which has to be a multiple of `ALIGN`.
    #[inline]
    fn take(&self, size: usize) -> *mut u8 {
        let mut chunk = self.chunk.load(Ordering::Acquire);
        loop {
            // SAFETY: `chunk` is the scope's, which is borrowed.
            if let Some(start) = unsafe { Chunk::take(chunk, size) } {
                return start;
            }
            chunk = self.grow(chunk, size);
        }
    }

    /// Returns a chunk to use now that `full` has no room for `size` bytes.
    #[cold]
    #[inline(never)]
    fn grow(&self, full: *mut Chunk, size: usize) -> *mut Chunk {
        let current = self.chunk.load(Ordering::Acquire);
        if current != full {
            // Another thread already replaced it.
            return current;
        }

        let new = Chunk::new(current, size);
        match self
            .chunk
            .compare_exchange(current, new, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(_) => new,
            Err(winner) => {
                // SAFETY: `new` was never shared, so it's still unused. Only
                // it is freed and not the chunks before it.
                unsafe {
                    (*new).prev = ptr::null_mut();
                    Chunk::free_all(new);
                }
                winner
            }
        }
    }
}

/// Writes a header to `start`, which has to come from [`Scope::take`].
#[inline]
fn write_header(start: *mut u8, render: RenderFn, drop: Option<DropFn>) -> NonNull<Header> {
    let header = start.cast::<Header>();
    // SAFETY: `take` gives out at least a header's worth of memory that
    // nobody else has, and it's never null.
    unsafe {
        header.write(Header { render, drop });
        NonNull::new_unchecked(header)
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        let chunk = *self.chunk.get_mut();
        if chunk != EMPTY_CHUNK {
            // SAFETY: `chunk` is a chunk of ours, and nothing points into
            // any of them, as that would borrow `self`.
            unsafe { Chunk::free_all(chunk) };
        }
    }
}

impl Default for Scope {
    fn default() -> Self {
        Scope::new()
    }
}

impl fmt::Debug for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Scope").finish_non_exhaustive()
    }
}
