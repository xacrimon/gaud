//! Lazy HTML templates that stay cheap to compile.
//!
//! [`html!`] returns an [`Html`], which is a type-erased closure that writes
//! into a [`Buffer`] when it's rendered. Every template has the same type, so
//! components are plain functions that take and return [`Html`] and never get
//! compiled more than once.
//!
//! ```
//! use gaud::{Html, html};
//!
//! fn panel<'a>(title: &'a str, body: Html<'a>) -> Html<'a> {
//!     html! {
//!         section.panel {
//!             h2 { (title) }
//!             (body)
//!         }
//!     }
//! }
//!
//! let names = ["Lyra", "Bon Bon"];
//! let page = html! {
//!     @panel("Ponies") {
//!         ul { @for name in names { li { (name) } } }
//!     }
//! };
//! assert_eq!(
//!     page.render(),
//!     "<section class=\"panel\"><h2>Ponies</h2><ul><li>Lyra</li><li>Bon Bon</li></ul></section>",
//! );
//! ```

#![no_std]

extern crate alloc;

mod buffer;
mod html;
mod render;

pub use buffer::Buffer;
/// Builds an [`Html`] from a template.
pub use gaud_macros::html;
/// Renders a template into a [`Buffer`], as `html_to!(buf, ..)`.
pub use gaud_macros::html_to;
pub use html::Html;
pub use render::{Raw, Render, Text};

#[doc(hidden)]
pub mod __private {
    use crate::{Buffer, Render, Text};
    use core::fmt::Display;

    // The two traits of each pair share a method name, and the macro calls it
    // on `&&Node(..)`. Method lookup finds the `&Node` impl first, so `Display`
    // is only used for types that don't implement `Render`.
    pub struct Node<'a, T: ?Sized>(pub &'a T);

    pub trait ViaRender {
        fn __gaud_node(&self, buf: &mut Buffer);
    }

    impl<T: Render + ?Sized> ViaRender for &Node<'_, T> {
        #[inline]
        fn __gaud_node(&self, buf: &mut Buffer) {
            self.0.render_to(buf);
        }
    }

    pub trait ViaDisplay {
        fn __gaud_node(&self, buf: &mut Buffer);
    }

    impl<T: Display + ?Sized> ViaDisplay for Node<'_, T> {
        #[inline]
        fn __gaud_node(&self, buf: &mut Buffer) {
            buf.push_display(&self.0);
        }
    }

    pub struct Attr<'a, T: ?Sized>(pub &'a T);

    pub trait ViaText {
        fn __gaud_attr(&self, buf: &mut Buffer);
    }

    impl<T: Text + ?Sized> ViaText for &Attr<'_, T> {
        #[inline]
        fn __gaud_attr(&self, buf: &mut Buffer) {
            self.0.render_to(buf);
        }
    }

    pub trait ViaTextDisplay {
        fn __gaud_attr(&self, buf: &mut Buffer);
    }

    impl<T: Display + ?Sized> ViaTextDisplay for Attr<'_, T> {
        #[inline]
        fn __gaud_attr(&self, buf: &mut Buffer) {
            buf.push_display(&self.0);
        }
    }
}
