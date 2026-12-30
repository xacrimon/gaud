use crate::html::Record;
use crate::{Buffer, Html, Render};
use alloc::alloc::{Layout, alloc, dealloc, handle_alloc_error};
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};
use core::fmt;
use core::ptr::{self, NonNull};

const FIRST_CHUNK: usize = 4096;
const CHUNK_ALIGN: usize = 16;

/// Keeps what templates capture, so that an [`Html`] is only a pointer.
///
/// Every [`html!`](crate::html) puts its closure into the scope it's given.
/// Dropping the `Html` drops the closure, but the memory is only given back
/// by [`reset`](Scope::reset) or by dropping the scope, so a scope should
/// live for about one render.
pub struct Scope {
    next: Cell<*mut u8>,
    end: Cell<*mut u8>,
    chunks: RefCell<Vec<Chunk>>,
}

struct Chunk {
    start: NonNull<u8>,
    layout: Layout,
}

impl Scope {
    /// Creates an empty scope. It doesn't allocate until it's used.
    pub const fn new() -> Self {
        Scope {
            next: Cell::new(ptr::null_mut()),
            end: Cell::new(ptr::null_mut()),
            chunks: RefCell::new(Vec::new()),
        }
    }

    /// Creates a scope with room for `capacity` bytes of captures.
    pub fn with_capacity(capacity: usize) -> Self {
        let scope = Scope::new();
        if capacity > 0 {
            scope.grow(capacity);
        }
        scope
    }

    /// Creates an `Html` that calls `f` to render itself.
    #[inline]
    pub fn html<'a, F: Fn(&mut Buffer) + 'a>(&'a self, f: F) -> Html<'a> {
        let record = self.alloc(Layout::new::<Record<F>>()).cast::<Record<F>>();
        // SAFETY: `record` is ours for as long as `self` is borrowed, and
        // it's sized and aligned for a `Record<F>`. The `Html` we return is
        // the only pointer to it.
        unsafe {
            record.write(Record::owned(f));
            Html::from_header(record.cast())
        }
    }

    /// Returns an `Html` that renders `html`, for handing one fragment to
    /// several components.
    pub fn by_ref<'a>(&'a self, html: &'a Html<'_>) -> Html<'a> {
        self.html(move |buf: &mut Buffer| html.render_to(buf))
    }

    /// Gives back the memory of everything that was put in the scope, and
    /// keeps the largest piece of it around for reuse.
    pub fn reset(&mut self) {
        let chunks = self.chunks.get_mut();
        let Some(last) = chunks.pop() else {
            return;
        };
        for chunk in chunks.drain(..) {
            // SAFETY: The chunk came from `alloc` with this layout, and
            // nothing points into it, as that would borrow `self`.
            unsafe { dealloc(chunk.start.as_ptr(), chunk.layout) };
        }
        self.next.set(last.start.as_ptr());
        // SAFETY: `layout.size()` is the size of the chunk.
        self.end
            .set(unsafe { last.start.as_ptr().add(last.layout.size()) });
        chunks.push(last);
    }

    fn alloc(&self, layout: Layout) -> NonNull<u8> {
        let next = self.next.get();
        let padding = next.align_offset(layout.align());
        let available = self.end.get() as usize - next as usize;
        if padding.saturating_add(layout.size()) > available {
            // A new chunk is aligned for anything that fits `CHUNK_ALIGN`,
            // the padding is for what doesn't.
            self.grow(layout.size() + layout.align());
            return self.alloc(layout);
        }

        // SAFETY: We just checked that this stays inside the chunk, which
        // also means that `next` isn't null.
        unsafe {
            let start = next.add(padding);
            self.next.set(start.add(layout.size()));
            NonNull::new_unchecked(start)
        }
    }

    /// Makes a new chunk with at least `size` bytes the current one.
    #[cold]
    fn grow(&self, size: usize) {
        let mut chunks = self.chunks.borrow_mut();
        let doubled = chunks
            .last()
            .map_or(FIRST_CHUNK, |chunk| chunk.layout.size() * 2);
        let layout =
            Layout::from_size_align(size.max(doubled), CHUNK_ALIGN).expect("capacity overflow");

        // SAFETY: `layout` isn't zero sized.
        let Some(start) = NonNull::new(unsafe { alloc(layout) }) else {
            handle_alloc_error(layout)
        };
        chunks.push(Chunk { start, layout });
        self.next.set(start.as_ptr());
        // SAFETY: The chunk is `layout.size()` bytes long.
        self.end.set(unsafe { start.as_ptr().add(layout.size()) });
    }
}

impl Drop for Scope {
    fn drop(&mut self) {
        for chunk in self.chunks.get_mut().drain(..) {
            // SAFETY: The chunk came from `alloc` with this layout, and
            // nothing points into it, as that would borrow `self`.
            unsafe { dealloc(chunk.start.as_ptr(), chunk.layout) };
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
