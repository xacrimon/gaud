use crate::{Buffer, Render};
use alloc::boxed::Box;
use alloc::string::String;
use core::fmt;
use core::marker::PhantomData;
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
    record: NonNull<Header>,
    // We own the closure in the record, even though not its memory.
    marker: PhantomData<Box<Closure<'a>>>,
}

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
        // SAFETY: The record outlives the borrow and has no `drop` set.
        unsafe { Html::from_header(NonNull::new_unchecked(header)) }
    }
}

pub(crate) unsafe fn render_closure<F: Fn(&mut Buffer)>(header: NonNull<Header>, buf: &mut Buffer) {
    // SAFETY: This is only put into the header of a `Record<F>`, and the
    // header is at the start of it.
    unsafe { ((*(header.as_ptr() as *const Record<F>)).closure)(buf) }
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
        Html {
            // SAFETY: A reference is never null.
            record: unsafe { NonNull::new_unchecked(ptr::from_ref(record).cast_mut().cast()) },
            marker: PhantomData,
        }
    }

    /// Renders this to a string.
    pub fn render(&self) -> String {
        Render::render(self)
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
}

// SAFETY: The closure in a record is `Send + Sync`, which both ways of making
// a record ask for, and the other thing an `Html` can point to is a constant.
unsafe impl Send for Html<'_> {}
unsafe impl Sync for Html<'_> {}

impl Render for Html<'_> {
    #[inline]
    fn render_to(&self, buf: &mut Buffer) {
        // SAFETY: The record is valid for as long as we are, and `render` is
        // the one that was put there for it.
        unsafe { (self.record.as_ref().render)(self.record, buf) }
    }
}

impl Drop for Html<'_> {
    // Kept out of line since it would otherwise be copied into the cleanup
    // path of every place that renders a temporary `Html`.
    #[inline(never)]
    fn drop(&mut self) {
        // SAFETY: The record is still valid here, and a `drop` is only set
        // for records that this `Html` is the owner of.
        unsafe {
            if let Some(drop) = self.record.as_ref().drop {
                drop(self.record);
            }
        }
    }
}

impl fmt::Debug for Html<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Html").finish_non_exhaustive()
    }
}
