use crate::{Buffer, Render};
use alloc::boxed::Box;
use alloc::string::String;
use core::fmt;
use core::marker::PhantomData;
use core::mem;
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

/// The start of every record that an [`Html`] can point to.
///
/// Both functions take the header they're in, and know what comes after it.
pub(crate) struct Header {
    render: unsafe fn(NonNull<Header>, &mut Buffer),
    /// Called when the `Html` is dropped. `None` if there's nothing to drop,
    /// or if the record is dropped by something else.
    drop: Option<unsafe fn(NonNull<Header>)>,
}

/// A closure with a [`Header`] in front of it.
#[repr(C)]
pub struct Record<F> {
    header: Header,
    closure: F,
}

impl<F: Fn(&mut Buffer) + Send + Sync> Record<F> {
    /// Creates a record that's dropped as a normal value, by whoever holds it.
    pub fn new(closure: F) -> Self {
        Record {
            header: Header {
                render: render_closure::<F>,
                drop: None,
            },
            closure,
        }
    }

    /// Creates a record that's dropped by the `Html` pointing to it.
    pub(crate) fn owned(closure: F) -> Self {
        let drop = mem::needs_drop::<F>().then_some(drop_closure::<F> as _);
        Record {
            header: Header {
                render: render_closure::<F>,
                drop,
            },
            closure,
        }
    }

    /// Returns an `Html` that renders this record for as long as it's borrowed.
    pub fn html(&self) -> Html<'_> {
        // SAFETY: The record outlives the borrow and has no `drop` set.
        unsafe { Html::from_record(ptr::from_ref(self).cast_mut()) }
    }
}

unsafe fn render_closure<F: Fn(&mut Buffer)>(header: NonNull<Header>, buf: &mut Buffer) {
    // SAFETY: This is only put into the header of a `Record<F>`, and the
    // header is at the start of it.
    unsafe { (header.cast::<Record<F>>().as_ref().closure)(buf) }
}

unsafe fn drop_closure<F>(header: NonNull<Header>) {
    // SAFETY: As above, and the one `Html` that owns the record is being
    // dropped.
    unsafe { ptr::drop_in_place(&raw mut (*header.cast::<Record<F>>().as_ptr()).closure) }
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
    /// `record` has to stay valid for `'a`. If it's an owned one, nothing
    /// else may drop it or point an `Html` to it.
    pub(crate) unsafe fn from_record<F>(record: *mut Record<F>) -> Self {
        Html {
            // The pointer is to the whole record and not just to its header,
            // as it's also used to get to the closure. SAFETY: The caller
            // gave us a valid pointer.
            record: unsafe { NonNull::new_unchecked(record.cast()) },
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
