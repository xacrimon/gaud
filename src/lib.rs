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

mod attrs;
mod buffer;
mod constant;
mod html;
mod render;
mod scope;

pub use attrs::Attrs;
pub use buffer::Buffer;
pub use constant::Escaped;
/// Makes an [`Attrs`] from what an element can have after its name, as
/// `attrs!(.wide colspan=2)`.
///
/// That's for keeping a set of attributes in a variable, or for handing one
/// to a component that's called as a function. In a template they're written
/// in the `[ ]` of the call instead.
///
/// ```
/// use gaud::{Scope, attrs, html};
///
/// let cx = &Scope::new();
/// let (id, on) = (7, true);
/// let field = attrs!(.field.on[on] type="text" name={ "task-" (id) });
/// let page = html!(cx, input.wide ..field required;);
/// assert_eq!(
///     page.render(),
///     "<input class=\"wide field on\" type=\"text\" name=\"task-7\" required>",
/// );
/// ```
///
/// What it's made from is borrowed, and its values are rendered each time
/// it's put on an element. Bound with a `let` of its own it lives as long as
/// the block that's in. As an argument it only lives until the end of that
/// statement, so the `Html` of `card(cx, attrs!(..))` can't be kept. That
/// makes it something to write where it's used right away, and not in the
/// statements of a component.
///
/// A set that uses no variables borrows nothing, so it can be a constant
/// that several elements share, or what a function returns:
///
/// ```
/// use gaud::{Attrs, Scope, attrs, html};
///
/// const TEXT: Attrs<'static> = attrs!(.field type="text" autocomplete="off");
///
/// let cx = &Scope::new();
/// let page = html!(cx, input ..TEXT name="name";);
/// assert_eq!(
///     page.render(),
///     "<input class=\"field\" type=\"text\" autocomplete=\"off\" name=\"name\">",
/// );
/// ```
pub use gaud_macros::attrs;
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
/// or `&self` can be a component, and is used as `@table.row(..)`.
///
/// A component that may have nothing to show returns an `Option<Html>`, and
/// `@name(..)` renders it if it's a `Some`. One that can fail returns a
/// `Result<Html, E>`. A template has nowhere to hand an error, so that one
/// is only called as a function, which is where the `?` goes. The `Result`
/// has to be written out for that, and can't be an alias of one:
///
/// ```
/// # use gaud::{Html, Scope, component, html};
/// #[component]
/// fn age(cx: &Scope, text: &str) -> Result<Html, std::num::ParseIntError> {
///     let age: u32 = text.parse()?;
///     Ok(html!(cx, b { (age) }))
/// }
///
/// #[component]
/// fn pony(cx: &Scope, name: &str, born: &str) -> Result<Html, std::num::ParseIntError> {
///     let age = age(cx, born)?;
///     Ok(html!(cx, p { (name) " is " (age) }))
/// }
///
/// let cx = &Scope::new();
/// assert_eq!(pony(cx, "Lyra", "7").unwrap().render(), "<p>Lyra is <b>7</b></p>");
/// assert!(pony(cx, "Lyra", "seven").is_err());
/// ```
///
/// An error that the page should show is a `@match age(cx, born) { .. }` in
/// the template.
///
/// An `async` function can be a component as well, and is only called as a
/// function too, as a template can't wait for one.
///
/// All of the lifetimes that are left out being the same one is a problem for
/// a type whose lifetime can't be shortened, such as a struct with a
/// `Mutex<&str>` in it. That has to be named in a component that takes an
/// `Html` as well, like `fn log<'l>(cx: &Scope, log: &Log<'l>, body: &Html)`.
///
/// The scope's lifetime is called `'cx`, for a type that has to be written
/// with it, like a `Cow<'cx, str>`.
///
/// The macro only sees the names of types. A type of the application's that's
/// called `Html`, `Node`, `LazyText` or `Attrs` is taken for the one here and
/// given a lifetime, so it has to go by another name in the parameters of a
/// component.
///
/// A component with an [`Attrs`] among its parameters is handed the attributes
/// that are written in a `[ ]` after its name, as in `@card[.wide]("..")`. It
/// leaves the `Attrs` out of the arguments in a template, and gets
/// [`Attrs::NONE`] from a call that has no `[ ]`. Called as a function it takes
/// one where the parameter is, which [`attrs!`] makes.
///
/// Using `@name(..)` on a function that isn't a component gives an error
/// about there being no `__gaud_component_name`, and so does one that's
/// `async` or returns a `Result`. If it's
/// `__gaud_takes_a_block_name` that's missing, the component doesn't take the
/// block it was given, and it doesn't take attributes if the name starts with
/// `__gaud_attrs`.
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
/// The scope is a [`Scope`] or a [`Context`] with one in it, which keeps what
/// the template captures. A template with nothing dynamic in it is a constant
/// and needs none, as in `html!(p { "Hi" })`.
///
/// # Elements and text
///
/// An element is its name, then its attributes and then its children in
/// `{ }`. A void element like `br` has no children and ends in a `;`. Text is
/// a string literal, and it's escaped.
///
/// ```
/// # use gaud::html;
/// let page = html!(
///     article {
///         h1 { "Ponies & friends" }
///         img src="lyra.png" alt="Lyra";
///         pony-card {}
///     }
/// );
/// assert_eq!(
///     page.render(),
///     "<article><h1>Ponies &amp; friends</h1><img src=\"lyra.png\" alt=\"Lyra\">\
///      <pony-card></pony-card></article>",
/// );
/// ```
///
/// The name has to be an element of HTML, SVG or MathML, or have a `-` in it
/// like a custom element does, so a misspelled one is an error.
///
/// # Splices
///
/// `(expr)` puts in the value of an expression. That can be anything that
/// implements [`Render`], and anything else that implements `Display` is
/// written out escaped. An `Html` is put in as the markup it is, and so is a
/// string that's wrapped in [`Raw`].
///
/// ```
/// # use gaud::{Raw, Scope, html};
/// let cx = &Scope::new();
/// let (name, age) = ("<Lyra>", 7);
/// let badge = html!(cx, b { (age) });
/// let page = html!(cx, p { (name) " is " (badge) (Raw("<hr>")) });
/// assert_eq!(page.render(), "<p>&lt;Lyra&gt; is <b>7</b><hr></p>");
/// ```
///
/// # Attributes
///
/// The value of an attribute is a string literal, an integer or a splice. A
/// `{ }` puts several of those after each other. Only text can be spliced into
/// one, which is what implements [`Text`] or `Display`, so an `Html` can't end
/// up in an attribute.
///
/// An attribute with a `[condition]` after its name or its value is only
/// there if that holds, and one that's given an `Option` as `name=[option]`
/// is left out for a `None`.
///
/// ```
/// # use gaud::{Scope, html};
/// let cx = &Scope::new();
/// let (id, done, title) = (7, true, None::<&str>);
/// let page = html!(cx,
///     input type="checkbox" name={ "task-" (id) } tabindex=1 checked[done]
///         aria-current="true"[done] title=[title] required;
/// );
/// assert_eq!(
///     page.render(),
///     "<input type=\"checkbox\" name=\"task-7\" tabindex=\"1\" checked \
///      aria-current=\"true\" required>",
/// );
/// ```
///
/// A value can also be an `@if` or a `@match` that picks the text, as in
/// `rel=@if external { "noopener" } @else { "next" }`. The attribute is there
/// whatever is picked, with an empty value if that's nothing.
///
/// A name can have `-` and `:` in it and start with `@` or `:`, as in
/// `hx-on:click` and `@click`. Any other name is written as a string literal,
/// like `"x-on:keyup.enter"="save()"`.
///
/// # Classes and ids
///
/// `.name` adds a class and `#name` sets the id, and they come right after the
/// name of the element. A `div` can be left out in front of them. Both also
/// take a string literal or a splice, and a class can have a `[condition]`.
/// A class that's one of two is an `@if` with an `@else`.
///
/// ```
/// # use gaud::{Scope, html};
/// let cx = &Scope::new();
/// let (kind, active) = ("pony", true);
/// let page = html!(cx,
///     .card.(kind).active[active].@if active { "bold" } @else { "faded" }.-mt-2 #main { "Lyra" }
/// );
/// assert_eq!(
///     page.render(),
///     "<div class=\"card pony active bold -mt-2\" id=\"main\">Lyra</div>",
/// );
/// ```
///
/// # Spreading
///
/// `..attrs` puts in the attributes of an [`Attrs`], which is what a component
/// is handed the ones in the `[ ]` of `@name[..]` as. Its classes are added to
/// the ones that the element has, and the rest is written where the `..` is.
/// What comes after the `..` is a name like `attrs` or `self.attrs`, or any
/// expression in parentheses. A `.` after it is read as a field, so classes
/// go in front of the `..`. The expression is evaluated before the other
/// attributes of the element are.
///
/// ```
/// # use gaud::{Attrs, Html, Scope, component, html};
/// #[component]
/// fn button(cx: &Scope, attrs: Attrs, label: &Html) -> Html {
///     html!(cx, button.muted type="button" ..attrs { (label) })
/// }
///
/// let cx = &Scope::new();
/// let page = html!(cx, @button[.small data-close] { "Close" });
/// assert_eq!(
///     page.render(),
///     "<button class=\"muted small\" type=\"button\" data-close>Close</button>",
/// );
/// ```
///
/// # Control flow
///
/// `@if`, `@for`, `@while` and `@match` are the same as in Rust, with a
/// template as what's in their blocks. An `@else` comes right after the block
/// of an `@if`. `@let` binds a value for the rest of the block it's in. They
/// can all be used in the `{ }` of an attribute value as well.
///
/// ```
/// # use gaud::{Scope, html};
/// let cx = &Scope::new();
/// let ponies = [("Lyra", Some(7)), ("Bon Bon", None)];
/// let page = html!(cx,
///     @if ponies.is_empty() {
///         p { "Nobody's here." }
///     } @else {
///         ul {
///             @for (name, age) in ponies {
///                 @let shown = name.to_uppercase();
///                 li {
///                     (shown)
///                     @match age {
///                         Some(age) if age < 10 => " (young)",
///                         Some(_) => {}
///                         None => small { " (unknown)" }
///                     }
///                 }
///             }
///         }
///     }
/// );
/// assert_eq!(
///     page.render(),
///     "<ul><li>LYRA (young)</li><li>BON BON<small> (unknown)</small></li></ul>",
/// );
/// ```
///
/// # Components
///
/// `@name(..)` renders a function that has [`#[component]`](component) on it,
/// and a `{ }` after it is passed as its last argument. Attributes for it
/// go in a `[ ]` after the name, as in `@name[.wide](..)`.
///
/// # Constants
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
///
/// Nothing is kept for later, so this takes no scope and what's spliced in is
/// run right where the macro is. It's what a [`Render`] is implemented with:
///
/// ```
/// use gaud::{Buffer, Render, RenderExt, html_to};
///
/// struct Price(u32);
///
/// impl Render for Price {
///     fn render_to(&self, buf: &mut Buffer) {
///         html_to!(buf, span.price { (self.0) " ISK" });
///     }
/// }
///
/// assert_eq!(Price(5).render(), "<span class=\"price\">5 ISK</span>");
/// ```
///
/// A component can't be used in it, as there's no context to hand to one.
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
    pub use crate::attrs::{Set, close_class, open_class, spread_class};
    pub use crate::constant::{escaped, escaped_str, join, joined_len, joined_str};
    pub use crate::html::{Record, Static, call};
    pub use crate::render::{Piece, Pieces};
    use crate::{Buffer, Context, Html, Render, Scope, Text};
    use alloc::string::String;
    use core::fmt::Display;
    use core::marker::PhantomData;
    use core::ops::Deref;

    /// What a component returns, for a template to render.
    #[diagnostic::on_unimplemented(
        message = "a template can't render what this component returns",
        label = "this returns a `{Self}`",
        note = "a component returns an `Html`, or an `Option<Html>` if it may have nothing to show",
        note = "one that can fail has `Result<..>` written out as its return type, and is only called as a function"
    )]
    pub trait Returned {
        fn render_once(self, buf: &mut Buffer);
    }

    impl Returned for Html<'_> {
        #[inline]
        fn render_once(self, buf: &mut Buffer) {
            Html::render_once(self, buf);
        }
    }

    impl Returned for Option<Html<'_>> {
        #[inline]
        fn render_once(self, buf: &mut Buffer) {
            if let Some(html) = self {
                html.render_once(buf);
            }
        }
    }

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
        pub use super::{ViaNothing, ViaNothingText, ViaOwnedText, ViaRender, ViaValue};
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

    // What a `Node` derefs to, which method lookup only gets to once none of
    // the traits above fit. Its methods can't be called either, but they ask
    // for `Render`, so that's what the error is about and not our traits.
    pub struct Unrendered<T>(PhantomData<T>);

    impl<T> Deref for Node<T> {
        type Target = Unrendered<T>;

        fn deref(&self) -> &Unrendered<T> {
            &Unrendered(PhantomData)
        }
    }

    pub trait ViaNothing<T> {
        fn __gaud_node(&self, _: &mut Buffer)
        where
            T: Render,
        {
        }

        fn __gaud_node_after(&self, _: &mut Buffer, _: &str)
        where
            T: Render,
        {
        }
    }

    impl<T> ViaNothing<T> for Unrendered<T> {}

    pub struct Attr<T>(pub T);

    // This does for an `Attr` what `Unrendered` does for a `Node`.
    pub struct Untexted<T>(PhantomData<T>);

    impl<T> Deref for Attr<T> {
        type Target = Untexted<T>;

        fn deref(&self) -> &Untexted<T> {
            &Untexted(PhantomData)
        }
    }

    pub trait ViaOwnedText {
        fn __gaud_attr(self, buf: &mut Buffer);
        fn __gaud_attr_after(self, buf: &mut Buffer, html: &str);
    }

    impl ViaOwnedText for Attr<String> {
        #[inline]
        fn __gaud_attr(self, buf: &mut Buffer) {
            buf.push_owned(self.0);
        }

        #[inline]
        fn __gaud_attr_after(self, buf: &mut Buffer, html: &str) {
            buf.push_owned_after(html, self.0);
        }
    }

    pub trait ViaNothingText<T> {
        fn __gaud_attr(&self, _: &mut Buffer)
        where
            T: Text,
        {
        }

        fn __gaud_attr_after(&self, _: &mut Buffer, _: &str)
        where
            T: Text,
        {
        }
    }

    impl<T> ViaNothingText<T> for Untexted<T> {}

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
