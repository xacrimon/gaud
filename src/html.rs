use crate::{Buffer, Render, RenderExt};
use alloc::boxed::Box;
use alloc::string::String;
use core::fmt;
use core::marker::PhantomData;
use core::mem;
use core::num::NonZero;
use core::ptr::{self, NonNull};

/// A piece of HTML that hasn't been rendered yet.
///
/// This is what [`html!`](crate::html) returns. It's one pointer to a closure
/// that a [`Scope`](crate::Scope) keeps, with the type of the closure erased,
/// so every template has this one type no matter what it contains or captures.
///
/// What a template captures has to be `Send + Sync`, which makes this both
/// as well.
pub struct Html<'a> {
    /// The record, with `BORROWED` set in its address if this isn't the
    /// `Html` that owns it.
    record: NonNull<Header>,
    // We own the closure in the record, even though not its memory.
    marker: PhantomData<Box<Closure<'a>>>,
}

/// The lowest bit of a record's address, which is free as a header is
/// aligned to more than a byte.
const BORROWED: usize = 1;
const _: () = assert!(align_of::<Header>() > BORROWED);

type Closure<'a> = dyn Fn(&mut Buffer) + 'a;

pub(crate) type RenderFn = unsafe fn(NonNull<Header>, &mut Buffer);
pub(crate) type DropFn = unsafe fn(NonNull<Header>);

/// The start of every record that an [`Html`] can point to.
///
/// Both functions take the header they're in, and know what comes after it.
pub(crate) struct Header {
    pub(crate) render: RenderFn,
    /// Called when the `Html` is dropped. `None` if there's nothing to drop,
    /// or if the record is dropped by something else.
    pub(crate) drop: Option<DropFn>,
}

/// A closure with a [`Header`] in front of it.
#[repr(C)]
pub struct Record<F> {
    header: Header,
    pub(crate) closure: F,
}

impl<F: Fn(&mut Buffer) + Send + Sync> Record<F> {
    /// Creates a record that's dropped as a normal value, by whoever holds it.
    #[inline]
    pub fn new(closure: F) -> Self {
        Record {
            header: Header {
                render: render_closure::<F>,
                drop: None,
            },
            closure,
        }
    }

    /// Returns an `Html` that renders this record for as long as it's borrowed.
    #[inline]
    pub fn html(&self) -> Html<'_> {
        // The pointer is made from the whole record and not just its header,
        // as it's also used to get to the closure.
        let header = ptr::from_ref(self) as *mut Header;
        // SAFETY: The record outlives the borrow. It's whoever holds the
        // record that drops it, so the `Html` only borrows it.
        unsafe { Html::from_header(NonNull::new_unchecked(header)).into_borrowed() }
    }
}

pub(crate) unsafe fn render_closure<F: Fn(&mut Buffer)>(header: NonNull<Header>, buf: &mut Buffer) {
    // SAFETY: This is only put into the header of a `Record<F>`, and the
    // header is at the start of it.
    unsafe { ((*(header.as_ptr() as *const Record<F>)).closure)(buf) }
}

/// Does what [`render_closure`] does for the template of a component.
pub(crate) unsafe fn render_template<F: Fn(&mut Buffer)>(
    header: NonNull<Header>,
    buf: &mut Buffer,
) {
    // SAFETY: This is only put into the header of a `Record<F>`, and the
    // header is at the start of it.
    call(
        unsafe { &(*(header.as_ptr() as *const Record<F>)).closure },
        buf,
    )
}

/// Renders the template of a component.
///
/// This is where the code of the template ends up, and it's never inlined.
/// A component can be rendered in place and through an `Html`, and from many
/// places. Left to itself the compiler copies the template into some of
/// those, which adds up to more than the calls do.
#[doc(hidden)]
#[inline(never)]
pub fn call<F: Fn(&mut Buffer)>(template: &F, buf: &mut Buffer) {
    template(buf)
}

pub(crate) unsafe fn drop_closure<F>(header: NonNull<Header>) {
    // SAFETY: As above, and the one `Html` that owns the record is being
    // dropped.
    unsafe { ptr::drop_in_place(&raw mut (*(header.as_ptr() as *mut Record<F>)).closure) }
}

/// A string of HTML with a [`Header`] in front of it.
#[repr(C)]
pub struct Static {
    header: Header,
    html: &'static str,
}

impl Static {
    pub const fn new(html: &'static str) -> Self {
        Static {
            header: Header {
                render: render_static,
                drop: None,
            },
            html,
        }
    }
}

unsafe fn render_static(header: NonNull<Header>, buf: &mut Buffer) {
    // SAFETY: This is only put into the header of a `Static`.
    buf.push_unescaped(unsafe { header.cast::<Static>().as_ref().html });
}

impl<'a> Html<'a> {
    /// # Safety
    ///
    /// `header` has to be the start of a record that stays valid for `'a`,
    /// and the pointer has to be to the whole record. If the header has a
    /// `drop`, nothing else may drop the record or point an `Html` to it.
    #[inline]
    pub(crate) unsafe fn from_header(header: NonNull<Header>) -> Self {
        Html {
            record: header,
            marker: PhantomData,
        }
    }

    #[doc(hidden)]
    pub const fn from_static(record: &'static Static) -> Html<'static> {
        let header = ptr::from_ref(record).cast_mut().cast::<Header>();
        Html {
            // A constant is never dropped, so it's only ever borrowed. Adding
            // one sets `BORROWED`, as the address is even. SAFETY: The byte
            // after the start of a record is still inside it.
            record: unsafe { NonNull::new_unchecked(header.byte_add(BORROWED)) },
            marker: PhantomData,
        }
    }

    /// Makes this an `Html` that doesn't drop the record it points to.
    #[inline]
    fn into_borrowed(self) -> Self {
        let record = self.record.map_addr(|addr| addr | BORROWED);
        mem::forget(self);
        Html {
            record,
            marker: PhantomData,
        }
    }

    /// Returns an `Html` that renders the same as this one for as long as
    /// it's borrowed, for handing one fragment to several components.
    pub fn by_ref(&self) -> Html<'_> {
        Html {
            record: self.record.map_addr(|addr| addr | BORROWED),
            marker: PhantomData,
        }
    }

    /// Renders this to a string.
    pub fn render(&self) -> String {
        RenderExt::render(self)
    }

    /// Renders this into `buf` and drops it.
    ///
    /// A template calls this for a component it renders on the spot. It's
    /// one call that isn't inlined, where rendering and then dropping would
    /// be two and some cleanup code.
    #[doc(hidden)]
    pub fn render_once(self, buf: &mut Buffer) {
        self.render_to(buf);
    }

    /// Appends `html` to `buf` as it is, then renders this into it and
    /// drops it.
    #[doc(hidden)]
    pub fn render_once_after(self, buf: &mut Buffer, html: &str) {
        buf.push_unescaped(html);
        self.render_to(buf);
    }

    fn header(&self) -> NonNull<Header> {
        // SAFETY: Taking the bit out gives back the address of the record.
        self.record
            .map_addr(|addr| unsafe { NonZero::new_unchecked(addr.get() & !BORROWED) })
    }

    #[inline]
    fn is_borrowed(&self) -> bool {
        self.record.addr().get() & BORROWED != 0
    }
}

// SAFETY: The closure in a record is `Send + Sync`, which both ways of making
// a record ask for, and the other thing an `Html` can point to is a constant.
unsafe impl Send for Html<'_> {}
unsafe impl Sync for Html<'_> {}

impl Render for Html<'_> {
    // This isn't inlined, as passing the `Html` along is less code for a
    // template than finding the function to call.
    fn render_to(&self, buf: &mut Buffer) {
        let header = self.header();
        // SAFETY: The record is valid for as long as we are, and `render` is
        // the one that was put there for it.
        unsafe { (header.as_ref().render)(header, buf) }
    }

    fn __gaud_render_after(&self, buf: &mut Buffer, html: &str) {
        buf.push_unescaped(html);
        self.render_to(buf);
    }
}

impl Drop for Html<'_> {
    // Only this check is inlined. It's often of something that's known where
    // the `Html` is dropped, which then needs no code for it at all.
    #[inline]
    fn drop(&mut self) {
        if !self.is_borrowed() {
            drop_owned(self.record);
        }
    }
}

/// Drops the closure of a record that the `Html` being dropped owns.
#[inline(never)]
fn drop_owned(header: NonNull<Header>) {
    // SAFETY: The record is still valid here, and a `drop` is only set for
    // records that the `Html` which isn't borrowed is the owner of.
    unsafe {
        if let Some(drop) = header.as_ref().drop {
            drop(header);
        }
    }
}

impl fmt::Debug for Html<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Html").finish_non_exhaustive()
    }
}
