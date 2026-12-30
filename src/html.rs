use crate::{Buffer, Render};
use alloc::boxed::Box;
use alloc::string::String;
use core::fmt;
use core::marker::PhantomData;
use core::mem::{self, MaybeUninit};

const INLINE_WORDS: usize = 4;

type Data = MaybeUninit<[*const (); INLINE_WORDS]>;
type Closure<'a> = dyn Fn(&mut Buffer) + 'a;

/// A piece of HTML that hasn't been rendered yet.
///
/// This is what [`html!`](crate::html) returns. It's a closure with its type
/// erased, so every template has this one type no matter what it contains or
/// captures. Closures that capture up to four pointers worth of data are
/// stored inline, larger ones are boxed.
pub struct Html<'a> {
    // Holds either the closure itself or a pointer to it on the heap. Only
    // `call` and `drop` know which, and what type it has.
    data: Data,
    call: unsafe fn(*const Data, &mut Buffer),
    drop: Option<unsafe fn(*mut Data)>,
    marker: PhantomData<Box<Closure<'a>>>,
}

impl<'a> Html<'a> {
    /// Creates an `Html` that calls `f` to render itself.
    ///
    /// Passing a reference to a closure also works and never allocates.
    pub fn new<F: Fn(&mut Buffer) + 'a>(f: F) -> Self {
        let mut data = Data::uninit();
        let fits =
            const { size_of::<F>() <= size_of::<Data>() && align_of::<F>() <= align_of::<Data>() };

        if fits {
            // SAFETY: `data` is large enough and aligned for an `F`.
            unsafe { data.as_mut_ptr().cast::<F>().write(f) };
            Html {
                data,
                call: call_inline::<F>,
                drop: mem::needs_drop::<F>().then_some(drop_inline::<F> as _),
                marker: PhantomData,
            }
        } else {
            let f = Box::into_raw(Box::new(f));
            // SAFETY: `data` is large enough and aligned for a pointer.
            unsafe { data.as_mut_ptr().cast::<*mut F>().write(f) };
            Html {
                data,
                call: call_boxed::<F>,
                drop: Some(drop_boxed::<F>),
                marker: PhantomData,
            }
        }
    }

    /// Creates an `Html` from a string that's already HTML. It isn't escaped.
    pub const fn from_static(html: &'static str) -> Html<'static> {
        let mut data = Data::uninit();
        // SAFETY: `data` is large enough and aligned for a `&str`.
        unsafe { data.as_mut_ptr().cast::<&'static str>().write(html) };
        Html {
            data,
            call: call_static,
            drop: None,
            marker: PhantomData,
        }
    }

    /// Renders this to a string.
    pub fn render(&self) -> String {
        Render::render(self)
    }

    /// Returns an `Html` that renders this one.
    ///
    /// `Html` can't be cloned, so this is how the same fragment is handed to
    /// several components.
    pub fn by_ref(&self) -> Html<'_> {
        Html::new(move |buf: &mut Buffer| self.render_to(buf))
    }
}

unsafe fn call_inline<F: Fn(&mut Buffer)>(data: *const Data, buf: &mut Buffer) {
    // SAFETY: `Html::new` stored an `F` in `data`.
    unsafe { (*data.cast::<F>())(buf) }
}

unsafe fn drop_inline<F>(data: *mut Data) {
    // SAFETY: `Html::new` stored an `F` in `data`, and this is only called
    // from `Html::drop`.
    unsafe { data.cast::<F>().drop_in_place() }
}

unsafe fn call_boxed<F: Fn(&mut Buffer)>(data: *const Data, buf: &mut Buffer) {
    // SAFETY: `Html::new` stored a pointer to a live `Box<F>` in `data`.
    unsafe { (**data.cast::<*mut F>())(buf) }
}

unsafe fn drop_boxed<F>(data: *mut Data) {
    // SAFETY: `Html::new` stored a pointer from `Box::into_raw` in `data`,
    // and this is only called from `Html::drop`.
    unsafe { drop(Box::from_raw(*data.cast::<*mut F>())) }
}

unsafe fn call_static(data: *const Data, buf: &mut Buffer) {
    // SAFETY: `Html::from_static` stored a `&'static str` in `data`.
    buf.push_unescaped(unsafe { *data.cast::<&'static str>() });
}

impl Render for Html<'_> {
    #[inline]
    fn render_to(&self, buf: &mut Buffer) {
        // SAFETY: `call` was picked by the constructor that filled `data`.
        unsafe { (self.call)(&self.data, buf) }
    }
}

impl Drop for Html<'_> {
    // Kept out of line since it would otherwise be copied into the cleanup
    // path of every place that renders a temporary `Html`.
    #[inline(never)]
    fn drop(&mut self) {
        if let Some(drop) = self.drop {
            // SAFETY: `drop` was picked by the constructor that filled `data`.
            unsafe { drop(&mut self.data) }
        }
    }
}

impl fmt::Debug for Html<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Html").finish_non_exhaustive()
    }
}
