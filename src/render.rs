use crate::Buffer;
use alloc::borrow::{Cow, ToOwned};
use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::sync::Arc;
use core::fmt;

/// A value that can be put into a template.
///
/// Types that implement `Display` can be used in templates without
/// implementing this, they're written out escaped.
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't be put into a template",
    label = "this is neither `Render` nor `Display`",
    note = "a template takes what implements `Render`, and writes out anything else that implements `Display` escaped"
)]
pub trait Render {
    /// Appends this value to `buf`.
    fn render_to(&self, buf: &mut Buffer);

    /// Appends `html` as it is and then this value.
    ///
    /// A template calls this for a splice that has markup in front of it.
    /// Types that can do both in one call implement it, which is less code
    /// in the template than two calls.
    #[doc(hidden)]
    #[inline]
    fn __gaud_render_after(&self, buf: &mut Buffer, html: &str) {
        buf.push_unescaped(html);
        self.render_to(buf);
    }
}

/// Renders any [`Render`] value to a string.
///
/// An [`Html`](crate::Html) has its own `render`, so this only has to be
/// imported for other types.
///
/// ```
/// use gaud::{Buffer, Render, RenderExt};
///
/// struct Price(u32);
///
/// impl Render for Price {
///     fn render_to(&self, buf: &mut Buffer) {
///         self.0.render_to(buf);
///         " ISK".render_to(buf);
///     }
/// }
///
/// assert_eq!(Price(5).render(), "5 ISK");
/// ```
// This isn't part of `Render`, as every type that's used as a `dyn Render`
// would then get a copy of it, even if it's never called.
pub trait RenderExt: Render {
    /// Renders this value to a string.
    fn render(&self) -> String {
        let mut buf = Buffer::with_capacity(1024);
        self.render_to(&mut buf);
        buf.into_string()
    }
}

impl<T: Render + ?Sized> RenderExt for T {}

/// Anything that can be put into a template, for a component that takes
/// text from some of its callers and markup from others.
///
/// ```
/// use gaud::{Html, Node, Scope, component, html};
///
/// #[component]
/// fn head(cx: &Scope, title: &str, note: Option<Node>) -> Html {
///     html!(cx, h2 { (title) @if let Some(note) = note { " " small { (note) } } })
/// }
///
/// let cx = &Scope::new();
/// let link = html!(cx, a href="/new" { "new" });
/// let page = html!(cx, @head("Kills", Some(&"today")) @head("Losses", Some(&link)));
/// assert_eq!(
///     page.render(),
///     "<h2>Kills <small>today</small></h2><h2>Losses <small><a href=\"/new\">new</a></small></h2>",
/// );
/// ```
///
/// It's a reference, so what's passed has a `&` in front of it, and a list
/// of them is a `&[Node]`.
pub type Node<'a> = &'a (dyn Render + Sync + 'a);

/// Marks a [`Render`] type that only writes escaped text, never markup.
///
/// Attribute values have to implement this (or `Display`), which is what
/// keeps an [`Html`](crate::Html) from ending up inside one.
#[diagnostic::on_unimplemented(
    message = "`{Self}` can't be put into an attribute value",
    label = "this is neither `Text` nor `Display`",
    note = "an attribute value takes text, which is what implements `Text` or `Display`, and never markup like an `Html`"
)]
pub trait Text: Render {}

/// An integer with zeros in front of it until it's as many characters as
/// the second field says, which is what `{:02}` gives for two.
///
/// ```
/// # use gaud::{Padded, html};
/// let (hour, minute) = (9, 5);
/// # let cx = &gaud::Scope::new();
/// let time = html!(cx, time { (Padded(hour, 2)) ":" (Padded(minute, 2)) });
/// assert_eq!(time.render(), "<time>09:05</time>");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Padded<T>(pub T, pub usize);

impl<T: Integer> Render for Padded<T> {
    fn render_to(&self, buf: &mut Buffer) {
        let (negative, n) = self.0.__gaud_split();
        buf.push_padded(negative, n, self.1);
    }
}

impl<T: Integer> Text for Padded<T> {}

/// A number with as many digits after the point as the second field says,
/// which is what `{:.2}` gives for two.
///
/// This writes the same as `core::fmt` does and is a lot faster at it.
///
/// ```
/// # use gaud::{Fixed, Scope, html};
/// # let cx = &Scope::new();
/// let price = 431.5;
/// assert_eq!(html!(cx, (Fixed(price, 2)) "k").render(), "431.50k");
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fixed<T>(pub T, pub usize);

impl<T: Into<f64> + Copy> Render for Fixed<T> {
    fn render_to(&self, buf: &mut Buffer) {
        buf.push_fixed(self.0.into(), self.1);
    }
}

impl<T: Into<f64> + Copy> Text for Fixed<T> {}

/// The integers that [`Padded`] takes, which are the ones of up to 64 bits.
///
/// It can't be implemented for other types.
pub trait Integer: Copy + Sealed {
    /// Returns whether this is negative, and how far from zero it is.
    #[doc(hidden)]
    fn __gaud_split(self) -> (bool, u64);
}

/// Keeps [`Integer`] to the types that it's implemented for here.
pub trait Sealed {}

/// Text that's put together when it's rendered, which is what a component
/// takes to be handed a [`text!`](crate::text).
///
/// It's a reference like [`Node`], so anything else that's text can be
/// passed as well, with a `&` in front of it.
pub type LazyText<'a> = &'a (dyn Text + Sync + 'a);

/// A part of the text of a [`text!`](crate::text).
pub enum Piece<'a> {
    /// Text that's escaped already.
    Html(&'static str),
    Text(&'a (dyn Text + Sync)),
    Display(&'a (dyn fmt::Display + Sync)),
}

/// What [`text!`](crate::text) makes if it only names values. That's a list
/// and not a closure, so all of them share the code to render it.
pub struct Pieces<'a> {
    pub pieces: &'a [Piece<'a>],
}

impl Render for Pieces<'_> {
    fn render_to(&self, buf: &mut Buffer) {
        for piece in self.pieces {
            match piece {
                Piece::Html(html) => buf.push_unescaped(html),
                Piece::Text(text) => text.render_to(buf),
                Piece::Display(value) => buf.push_display(value),
            }
        }
    }
}

impl Text for Pieces<'_> {}

/// What [`text!`](crate::text) makes, which a function returns as an
/// `impl Text`.
#[derive(Clone, Copy)]
pub struct TextFn<F>(#[doc(hidden)] pub F);

impl<F: Fn(&mut Buffer)> Render for TextFn<F> {
    #[inline]
    fn render_to(&self, buf: &mut Buffer) {
        (self.0)(buf);
    }
}

impl<F: Fn(&mut Buffer)> Text for TextFn<F> {}

/// Wraps a string that's already HTML, so that it isn't escaped.
///
/// This is an XSS hole if the string contains anything user controlled that
/// wasn't escaped or sanitized.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Raw<T>(pub T);

/// The doctype of an HTML document, which a page starts with as `(DOCTYPE)`.
pub const DOCTYPE: Raw<&str> = Raw("<!DOCTYPE html>");

impl<T: AsRef<str>> Render for Raw<T> {
    fn render_to(&self, buf: &mut Buffer) {
        buf.push_unescaped(self.0.as_ref());
    }
}

impl Render for str {
    #[inline]
    fn render_to(&self, buf: &mut Buffer) {
        buf.push_text(self);
    }

    #[inline]
    fn __gaud_render_after(&self, buf: &mut Buffer, html: &str) {
        buf.push_text_after(html, self);
    }
}

impl Render for String {
    #[inline]
    fn render_to(&self, buf: &mut Buffer) {
        buf.push_string(self);
    }

    #[inline]
    fn __gaud_render_after(&self, buf: &mut Buffer, html: &str) {
        buf.push_string_after(html, self);
    }
}

impl Render for char {
    fn render_to(&self, buf: &mut Buffer) {
        buf.push_text(self.encode_utf8(&mut [0; 4]));
    }
}

impl Render for bool {
    fn render_to(&self, buf: &mut Buffer) {
        buf.push_unescaped(if *self { "true" } else { "false" });
    }
}

impl Render for fmt::Arguments<'_> {
    fn render_to(&self, buf: &mut Buffer) {
        let _ = fmt::Write::write_fmt(buf, *self);
    }
}

impl Render for () {
    #[inline]
    fn render_to(&self, _: &mut Buffer) {}
}

impl<T: Render> Render for Option<T> {
    #[inline]
    fn render_to(&self, buf: &mut Buffer) {
        if let Some(value) = self {
            value.render_to(buf);
        }
    }
}

impl<B: Render + ToOwned + ?Sized> Render for Cow<'_, B> {
    #[inline]
    fn render_to(&self, buf: &mut Buffer) {
        (**self).render_to(buf);
    }

    #[inline]
    fn __gaud_render_after(&self, buf: &mut Buffer, html: &str) {
        (**self).__gaud_render_after(buf, html);
    }
}

macro_rules! via_deref {
    ($($ty:ty)*) => {$(
        impl<T: Render + ?Sized> Render for $ty {
            #[inline]
            fn render_to(&self, buf: &mut Buffer) {
                (**self).render_to(buf);
            }

            #[inline]
            fn __gaud_render_after(&self, buf: &mut Buffer, html: &str) {
                (**self).__gaud_render_after(buf, html);
            }
        }

        impl<T: Text + ?Sized> Text for $ty {}
    )*};
}

via_deref!(&T &mut T Box<T> Rc<T> Arc<T>);

macro_rules! via_int {
    ($push:ident $push_after:ident as $wide:ty, $split:expr; $($ty:ty)*) => {$(
        impl Render for $ty {
            #[inline]
            fn render_to(&self, buf: &mut Buffer) {
                buf.$push(*self as $wide);
            }

            #[inline]
            fn __gaud_render_after(&self, buf: &mut Buffer, html: &str) {
                buf.$push_after(html, *self as $wide);
            }
        }

        impl Sealed for $ty {}

        impl Integer for $ty {
            #[inline]
            fn __gaud_split(self) -> (bool, u64) {
                $split(self as $wide)
            }
        }
    )*};
}

via_int!(push_u64 push_u64_after as u64, |n: u64| (false, n); u8 u16 u32 u64 usize);
via_int!(push_i64 push_i64_after as i64, |n: i64| (n < 0, n.unsigned_abs()); i8 i16 i32 i64 isize);

macro_rules! via_display {
    ($($ty:ty)*) => {$(
        impl Render for $ty {
            fn render_to(&self, buf: &mut Buffer) {
                buf.push_display(self);
            }
        }
    )*};
}

via_display!(u128 i128 f32 f64);

macro_rules! text {
    ($($ty:ty)*) => {$(impl Text for $ty {})*};
}

text!(str String char bool fmt::Arguments<'_>);
text!(u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64);

impl<T: Text> Text for Option<T> {}
impl<B: Text + ToOwned + ?Sized> Text for Cow<'_, B> {}
