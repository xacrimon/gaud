//! Lazy HTML templates that stay cheap to compile.
//!
//! [`html!`] returns an [`Html`], which is a pointer to a closure that writes
//! into a [`Buffer`] when it's rendered. The closure is kept in a [`Scope`]
//! that's passed along, so making an `Html` never touches the allocator, and
//! every template has the same type, so nothing is compiled more than once.
//!
//! A function with [`#[component]`](component) can be used from a template
//! as `@name(..)`, which renders it in place without making an `Html` for it.
//! It can still be called as `name(cx, ..)` when the `Html` is what's needed.
//!
//! ```
//! use gaud::{Html, Scope, component, html};
//!
//! #[component]
//! fn panel(cx: &Scope, title: &str, body: Html) -> Html {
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
//!     @panel("Ponies") {
//!         ul { @for name in names { li { (name) } } }
//!     }
//! );
//! assert_eq!(
//!     page.render(),
//!     "<section class=\"panel\"><h2>Ponies</h2><ul><li>Lyra</li><li>Bon Bon</li></ul></section>",
//! );
//!
//! // The same component as a value.
//! let empty = panel(cx, "Nobody", html!(cx, (0)));
//! assert_eq!(empty.render(), "<section class=\"panel\"><h2>Nobody</h2>0</section>");
//! ```

#![no_std]

extern crate alloc;

mod buffer;
mod constant;
mod html;
mod render;
mod scope;

pub use buffer::Buffer;
pub use constant::Escaped;
/// Turns a function that returns an [`Html`] into a component.
///
/// The first parameter is the context, which is a [`Scope`] or a type of
/// the application's that has one (see [`Context`]). Lifetimes are left
/// out, they're all taken to be the scope's:
///
/// ```
/// # use gaud::{Html, Scope, component, html};
/// #[component]
/// fn card(cx: &Scope, title: &str, body: Html) -> Html {
///     let title = title.to_uppercase();
///     html!(cx, div.card { h2 { (title) } (body) })
/// }
/// ```
///
/// A template renders it in place with `@card("..") { .. }`. The context is
/// passed along for it, and the block is the last argument, which can also
/// be given like any other or left out. A last parameter that's an
/// `Option` gets the block as `Some`. A component that takes nothing but
/// the block is written `@card { .. }`.
///
/// A component that takes markup as a `&Html` can be handed one that's used
/// elsewhere as well, as `@card("..", &body)`. An `Html` that's passed by
/// value is given away, so one that's needed again is passed as
/// `body.by_ref()`. To get an `Html`, it's called like
/// the function it is, as `card(cx, "..", body)`.
///
/// The block is what the last parameter is given if that's written as an
/// `Html`, a `&Html` or an `Option` of either, so not as an alias of one.
///
/// The statements of the body run when the component is called, and only
/// the template is left for when it's rendered. A method that takes `self`
/// or `&self` can be a component, and is used as `@table.row(..)`. So can
/// an `async` function, but only to get an `Html` from, as a template can't
/// wait for one.
///
/// All of the lifetimes that are left out being the same one is a problem for
/// a type whose lifetime can't be shortened, such as a struct with a
/// `Mutex<&str>` in it. That has to be named in a component that takes an
/// `Html` as well, like `fn log<'l>(cx: &Scope, log: &Log<'l>, body: &Html)`.
///
/// Using `@name(..)` on a function that isn't a component gives an error
/// about there being no `__gaud_component_name`. If it's
/// `__gaud_takes_a_block_name` that's missing, the component doesn't take the
/// block it was given.
pub use gaud_macros::component;
/// Escapes text when it's compiled, for a constant that templates put in with
/// `<NAME>`.
///
/// It takes strings and other constants like it, which are joined:
///
/// ```
/// use gaud::{Escaped, escaped, html};
///
/// const CELL: Escaped = escaped!("px-3 [&>a]:underline");
/// const LAST: Escaped = escaped!(<CELL> " text-right");
///
/// assert_eq!(
///     html!(td class=<LAST> { "7" }).render(),
///     "<td class=\"px-3 [&amp;&gt;a]:underline text-right\">7</td>",
/// );
/// ```
pub use gaud_macros::escaped;
/// Builds an [`Html`] from a template, as `html!(scope, ..)`.
///
/// An [`Escaped`] constant is put in with `<NAME>` where a `(name)` could be,
/// and ends up as part of the markup around it when the template is compiled:
///
/// ```
/// # use gaud::{Escaped, escaped, html};
/// const CELL: Escaped = escaped!("px-3 py-2");
/// let cell = html!(td class={ <CELL> " text-right" } { "7" });
/// assert_eq!(cell.render(), "<td class=\"px-3 py-2 text-right\">7</td>");
/// ```
pub use gaud_macros::html;
/// Renders a template into a [`Buffer`], as `html_to!(buf, ..)`.
pub use gaud_macros::html_to;
/// Puts text together when it's rendered, from what could be in an
/// attribute value: `text!("/user/" (id))`.
///
/// It's a [`LazyText`], which can be spliced in like a string and handed to
/// a component, with nothing allocated or formatted for it up front:
///
/// ```
/// use gaud::{Html, LazyText, Scope, component, html, text};
///
/// #[component]
/// fn link(cx: &Scope, href: LazyText, name: &str) -> Html {
///     html!(cx, a href=(href) { (name) })
/// }
///
/// let cx = &Scope::new();
/// let id = 7;
/// let page = html!(cx, @link(text!("/user/" (id)), "Lyra"));
/// assert_eq!(page.render(), "<a href=\"/user/7\">Lyra</a>");
/// ```
///
/// What it's made from is borrowed, so it lives as long as the block it's
/// written in. That makes it something to write in a template, where it's
/// used right away, and not in the statements of a component.
///
/// With `move` in front it owns what it's made from instead, so a function
/// can return it. It's a [`TextFn`] then, which is named as an `impl Text`:
///
/// ```
/// use gaud::{Scope, Text, html, text};
///
/// fn user(id: u32) -> impl Text {
///     text!(move "/user/" (id))
/// }
///
/// let cx = &Scope::new();
/// let page = html!(cx, a href=(user(7)) { "Lyra" });
/// assert_eq!(page.render(), "<a href=\"/user/7\">Lyra</a>");
/// ```
pub use gaud_macros::text;
pub use html::Html;
pub use render::{
    DOCTYPE, Fixed, Integer, LazyText, Node, Padded, Raw, Render, RenderExt, Text, TextFn,
};
pub use scope::Scope;

/// What components are handed, which an application defines to carry its
/// own data next to the [`Scope`].
///
/// ```
/// use gaud::{Context, Scope};
///
/// struct App {
///     scope: Scope,
///     user: String,
/// }
///
/// impl Context for App {
///     fn scope(&self) -> &Scope {
///         &self.scope
///     }
/// }
/// ```
///
/// A `&App` can then be given to [`html!`] where it takes a scope, and be
/// the first parameter of a [`component`]. A `Scope` is used as it is where
/// there's nothing to carry.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't something a template can get a scope from",
    note = "the first parameter of a component is its context, which is a `&Scope` or a reference to a type that implements `Context`"
)]
pub trait Context {
    /// Returns the scope that templates put what they capture into.
    fn scope(&self) -> &Scope;
}

impl<T: Context + ?Sized> Context for &T {
    #[inline]
    fn scope(&self) -> &Scope {
        (**self).scope()
    }
}

#[doc(hidden)]
pub mod __private {
    pub use crate::constant::{escaped, escaped_str, join, joined_len, joined_str};
    pub use crate::html::{Record, Static, call};
    pub use crate::render::{Piece, Pieces};
    use crate::{Buffer, Context, Html, Render, Scope, Text};
    use alloc::string::String;
    use core::fmt::Display;

    /// Gets from the context that a template has to the one a component
    /// takes, which is the same one or the scope in it.
    #[diagnostic::on_unimplemented(
        message = "a `{Self}` can't be handed over where a `{C}` is the context",
        note = "the first parameter of a component is its context, which is a `&Scope` or a reference to a type that implements `Context`",
        note = "a template can use components that take the same context as it has, or a `&Scope`"
    )]
    pub trait Hand<C: ?Sized> {
        fn hand(&self) -> &C;
    }

    impl<T: ?Sized> Hand<T> for T {
        #[inline]
        fn hand(&self) -> &T {
            self
        }
    }

    impl<T: Context + ?Sized> Hand<Scope> for T {
        #[inline]
        fn hand(&self) -> &Scope {
            self.scope()
        }
    }

    #[inline]
    pub fn hand<T: Hand<C> + ?Sized, C: ?Sized>(cx: &T) -> &C {
        cx.hand()
    }

    /// Returns the scope of what a template was given, which is one or a
    /// context with one in it.
    #[inline]
    pub fn scope<T: Hand<Scope> + ?Sized>(cx: &T) -> &Scope {
        cx.hand()
    }

    /// The closure that renders a template.
    pub trait Template: Fn(&mut Buffer) + Send + Sync {}

    impl<F: Fn(&mut Buffer) + Send + Sync> Template for F {}

    /// What the `{ }` after a component can be passed as, which is its last
    /// parameter.
    #[diagnostic::on_unimplemented(
        message = "the block after a component can't be passed as a `{Self}`",
        note = "the block is the last argument of the component, so its last parameter has to be an `Html` or a `&Html`, or an `Option` of one"
    )]
    pub trait FromBlock<'a> {
        fn from_block(html: &'a Html<'a>) -> Self;
    }

    impl<'a> FromBlock<'a> for &'a Html<'a> {
        #[inline]
        fn from_block(html: &'a Html<'a>) -> Self {
            html
        }
    }

    impl<'a> FromBlock<'a> for Option<&'a Html<'a>> {
        #[inline]
        fn from_block(html: &'a Html<'a>) -> Self {
            Some(html)
        }
    }

    impl<'a> FromBlock<'a> for Html<'a> {
        #[inline]
        fn from_block(html: &'a Html<'a>) -> Self {
            html.by_ref()
        }
    }

    impl<'a> FromBlock<'a> for Option<Html<'a>> {
        #[inline]
        fn from_block(html: &'a Html<'a>) -> Self {
            Some(html.by_ref())
        }
    }

    /// What the code for a template uses, which it imports all of. That's
    /// shorter than writing paths out, and every token takes time to compile.
    pub mod via {
        // These are hidden so that errors call the types by their normal names.
        #[doc(hidden)]
        pub use super::{Attr as __GaudAttr, Node as __GaudNode, hand as __gaud_hand};
        pub use super::{ViaDisplay, ViaDisplayPiece, ViaText, ViaTextDisplay, ViaTextPiece};
        pub use super::{ViaRender, ViaValue};
    }

    // The traits of each group share their method names, which the macro
    // calls on a `Node(..)` or `Attr(..)`. The one ending in `after` is for
    // a splice with markup in front of it, which it's given to push first.
    // Method lookup tries the receiver by value, then by `&` and then by
    // `&mut`, and takes the first trait that fits. So an `Html` or `String`
    // passed by value is consumed, and `Display` is only used for types that
    // don't implement `Render`.
    pub struct Node<T>(pub T);

    pub trait ViaValue {
        fn __gaud_node(self, buf: &mut Buffer);
        fn __gaud_node_after(self, buf: &mut Buffer, html: &str);
    }

    impl ViaValue for Node<Html<'_>> {
        #[inline]
        fn __gaud_node(self, buf: &mut Buffer) {
            self.0.render_once(buf);
        }

        #[inline]
        fn __gaud_node_after(self, buf: &mut Buffer, html: &str) {
            self.0.render_once_after(buf, html);
        }
    }

    impl ViaValue for Node<String> {
        #[inline]
        fn __gaud_node(self, buf: &mut Buffer) {
            buf.push_owned(self.0);
        }

        #[inline]
        fn __gaud_node_after(self, buf: &mut Buffer, html: &str) {
            buf.push_owned_after(html, self.0);
        }
    }

    pub trait ViaRender {
        fn __gaud_node(&self, buf: &mut Buffer);
        fn __gaud_node_after(&self, buf: &mut Buffer, html: &str);
    }

    impl<T: Render> ViaRender for Node<T> {
        #[inline]
        fn __gaud_node(&self, buf: &mut Buffer) {
            self.0.render_to(buf);
        }

        #[inline]
        fn __gaud_node_after(&self, buf: &mut Buffer, html: &str) {
            self.0.__gaud_render_after(buf, html);
        }
    }

    pub trait ViaDisplay {
        fn __gaud_node(&mut self, buf: &mut Buffer);
        fn __gaud_node_after(&mut self, buf: &mut Buffer, html: &str);
    }

    impl<T: Display> ViaDisplay for Node<T> {
        #[inline]
        fn __gaud_node(&mut self, buf: &mut Buffer) {
            buf.push_display(&self.0);
        }

        #[inline]
        fn __gaud_node_after(&mut self, buf: &mut Buffer, html: &str) {
            buf.push_display_after(html, &self.0);
        }
    }

    pub struct Attr<T>(pub T);

    pub trait ViaText {
        fn __gaud_attr(&self, buf: &mut Buffer);
        fn __gaud_attr_after(&self, buf: &mut Buffer, html: &str);
    }

    impl<T: Text> ViaText for Attr<T> {
        #[inline]
        fn __gaud_attr(&self, buf: &mut Buffer) {
            self.0.render_to(buf);
        }

        #[inline]
        fn __gaud_attr_after(&self, buf: &mut Buffer, html: &str) {
            self.0.__gaud_render_after(buf, html);
        }
    }

    pub trait ViaTextDisplay {
        fn __gaud_attr(&mut self, buf: &mut Buffer);
        fn __gaud_attr_after(&mut self, buf: &mut Buffer, html: &str);
    }

    impl<T: Display> ViaTextDisplay for Attr<T> {
        #[inline]
        fn __gaud_attr(&mut self, buf: &mut Buffer) {
            buf.push_display(&self.0);
        }

        #[inline]
        fn __gaud_attr_after(&mut self, buf: &mut Buffer, html: &str) {
            buf.push_display_after(html, &self.0);
        }
    }

    // These two pick what a value in a `text!` is kept as in the same way.
    pub trait ViaTextPiece<'a> {
        fn __gaud_piece(&self) -> Piece<'a>;
    }

    impl<'a, T: Text + Sync> ViaTextPiece<'a> for Attr<&'a T> {
        #[inline]
        fn __gaud_piece(&self) -> Piece<'a> {
            Piece::Text(self.0)
        }
    }

    pub trait ViaDisplayPiece<'a> {
        fn __gaud_piece(&mut self) -> Piece<'a>;
    }

    impl<'a, T: Display + Sync> ViaDisplayPiece<'a> for Attr<&'a T> {
        #[inline]
        fn __gaud_piece(&mut self) -> Piece<'a> {
            Piece::Display(self.0)
        }
    }
}
