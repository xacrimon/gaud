//! Lazy HTML templates that stay cheap to compile.
//!
//! [`html!`] returns an [`Html`], which is a pointer to a closure that writes
//! into a [`Buffer`] when it's rendered. The closure is kept in a [`Scope`]
//! that's passed along, so making an `Html` never touches the allocator, and
//! every template has the same type, so components are plain functions that
//! are never compiled more than once.
//!
//! ```
//! use gaud::{Html, Scope, html};
//!
//! fn panel<'a>(cx: &'a Scope, title: &'a str, body: Html<'a>) -> Html<'a> {
//!     html!(cx,
//!         section.panel {
//!             h2 { (title) }
//!             (body)
//!         }
//!     )
//! }
//!
//! let names = ["Lyra", "Bon Bon"];
//! let cx = &Scope::new();
//! let page = html!(cx,
//!     @panel(cx, "Ponies") {
//!         ul { @for name in names { li { (name) } } }
//!     }
//! );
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
mod scope;

pub use buffer::Buffer;
/// Builds an [`Html`] from a template, as `html!(scope, ..)`.
pub use gaud_macros::html;
/// Renders a template into a [`Buffer`], as `html_to!(buf, ..)`.
pub use gaud_macros::html_to;
pub use html::Html;
pub use render::{Raw, Render, Text};
pub use scope::Scope;

#[doc(hidden)]
pub mod __private {
    pub use crate::html::{Record, Static};
    use crate::{Buffer, Html, Render, Text};
    use alloc::string::String;
    use core::fmt::Display;

    // The traits of each group share a method name, which the macro calls on
    // a `Node(..)` or `Attr(..)`. Method lookup tries the receiver by value,
    // then by `&` and then by `&mut`, and takes the first trait that fits. So
    // an `Html` or `String` passed by value is consumed, and `Display` is only
    // used for types that don't implement `Render`.
    pub struct Node<T>(pub T);

    pub trait ViaValue {
        fn __gaud_node(self, buf: &mut Buffer);
    }

    impl ViaValue for Node<Html<'_>> {
        #[inline]
        fn __gaud_node(self, buf: &mut Buffer) {
            self.0.render_once(buf);
        }
    }

    impl ViaValue for Node<String> {
        #[inline]
        fn __gaud_node(self, buf: &mut Buffer) {
            buf.push_owned(self.0);
        }
    }

    pub trait ViaRender {
        fn __gaud_node(&self, buf: &mut Buffer);
    }

    impl<T: Render> ViaRender for Node<T> {
        #[inline]
        fn __gaud_node(&self, buf: &mut Buffer) {
            self.0.render_to(buf);
        }
    }

    pub trait ViaDisplay {
        fn __gaud_node(&mut self, buf: &mut Buffer);
    }

    impl<T: Display> ViaDisplay for Node<T> {
        #[inline]
        fn __gaud_node(&mut self, buf: &mut Buffer) {
            buf.push_display(&self.0);
        }
    }

    pub struct Attr<T>(pub T);

    pub trait ViaText {
        fn __gaud_attr(&self, buf: &mut Buffer);
    }

    impl<T: Text> ViaText for Attr<T> {
        #[inline]
        fn __gaud_attr(&self, buf: &mut Buffer) {
            self.0.render_to(buf);
        }
    }

    pub trait ViaTextDisplay {
        fn __gaud_attr(&mut self, buf: &mut Buffer);
    }

    impl<T: Display> ViaTextDisplay for Attr<T> {
        #[inline]
        fn __gaud_attr(&mut self, buf: &mut Buffer) {
            buf.push_display(&self.0);
        }
    }
}
