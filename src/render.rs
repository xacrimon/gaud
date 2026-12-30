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
pub trait Render {
    /// Appends this value to `buf`.
    fn render_to(&self, buf: &mut Buffer);

    /// Renders this value to a string.
    fn render(&self) -> String {
        let mut buf = Buffer::with_capacity(1024);
        self.render_to(&mut buf);
        buf.into_string()
    }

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

/// Marks a [`Render`] type that only writes escaped text, never markup.
///
/// Attribute values have to implement this (or `Display`), which is what
/// keeps an [`Html`](crate::Html) from ending up inside one.
pub trait Text: Render {}

/// Wraps a string that's already HTML, so that it isn't escaped.
///
/// This is an XSS hole if the string contains anything user controlled that
/// wasn't escaped or sanitized.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Raw<T>(pub T);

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
    ($push:ident $push_after:ident as $wide:ty: $($ty:ty)*) => {$(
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
    )*};
}

via_int!(push_u64 push_u64_after as u64: u8 u16 u32 u64 usize);
via_int!(push_i64 push_i64_after as i64: i8 i16 i32 i64 isize);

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
