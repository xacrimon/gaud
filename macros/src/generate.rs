use crate::ast::*;
use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::visit::{self, Visit};

pub fn html(fragment: &Fragment) -> syn::Result<TokenStream> {
    let mut generator = Generator::default();
    generator.nodes(&fragment.template.0, Context::Node);

    let scope = fragment.scope.as_ref();
    if generator.code.is_empty() {
        let html = static_expr(generator.tail.expr());
        // The scope is still used, so that it isn't an unused variable in a
        // component that happens to have nothing dynamic in it.
        let scope = scope.into_iter();
        return Ok(quote!({ #(let _ = &#scope;)* #html }));
    }
    let Some(scope) = scope else {
        return Err(no_scope());
    };

    let imports = imports();
    let code = generator.finish();
    let closure = quote!(move |__gaud_buf: &mut ::gaud::Buffer| { #imports #code });
    let scope_of = scope_of();
    if !has_call(&fragment.template.0) {
        return Ok(quote!(::gaud::Scope::html(#scope_of(#scope), #closure)));
    }
    // Components are handed the context, so it needs a name. A `match` gives
    // it one without ending the life of a scope that was made right in the
    // macro's arguments, which a `let` would do.
    Ok(quote! {
        match #scope {
            __gaud_cx => ::gaud::Scope::html(#scope_of(__gaud_cx), #closure),
        }
    })
}

/// Returns the function that gets the scope out of what a template was
/// given, which is a scope or a context with one in it.
fn scope_of() -> TokenStream {
    quote!(<_ as ::gaud::__private::Hand<::gaud::Scope>>::hand)
}

/// Returns an expression for an `Html` of a constant string.
pub fn static_html(html: &str) -> TokenStream {
    static_expr(quote!(#html))
}

/// Does what [`static_html`] does for an expression that's a constant string.
fn static_expr(html: TokenStream) -> TokenStream {
    quote!(::gaud::Html::from_static(const { &::gaud::__private::Static::new(#html) }))
}

pub fn html_to(write: &Write) -> syn::Result<TokenStream> {
    if let Some(span) = first_call(&write.template.0) {
        let message = "a component can't be used in `html_to!`, which has no context to hand it";
        return Err(syn::Error::new(span, message));
    }
    let buffer = &write.buffer;
    let imports = imports();
    // What's spliced in is run right in the caller's function here, so it
    // can leave it with a `?`.
    let mut generator = Generator {
        can_leave: true,
        ..Generator::default()
    };
    generator.nodes(&write.template.0, Context::Node);
    let code = generator.finish();
    Ok(quote!({
        let __gaud_buf: &mut ::gaud::Buffer = #buffer;
        #imports
        #code
    }))
}

/// Returns an expression for the text of a `text!`. Without `move` it's a
/// reference to a temporary, which lives as long as the `let` that the text
/// is bound with.
pub fn text(template: &TextTemplate) -> TokenStream {
    if !template.owned
        && let Some(pieces) = pieces(&template.nodes)
    {
        return quote!(&::gaud::__private::Pieces { pieces: &[#pieces] });
    }

    let imports = imports();
    let mut generator = Generator::default();
    generator.nodes(&template.nodes, Context::Attribute);
    let code = generator.finish();
    if template.owned {
        return quote! {
            ::gaud::TextFn(move |__gaud_buf: &mut ::gaud::Buffer| { #imports #code })
        };
    }
    quote!(&::gaud::TextFn(|__gaud_buf: &mut ::gaud::Buffer| { #imports #code }))
}

/// Returns the elements of a list that has the same text as `nodes`, which is
/// a lot less code than a closure.
///
/// The list is made before it's rendered, so this only works if that can't be
/// told apart, as nothing is run to get at the values.
fn pieces(nodes: &[Node]) -> Option<TokenStream> {
    let mut pieces = TokenStream::new();
    let mut markup = Generator::default();
    let push_markup = |markup: &mut Generator, pieces: &mut TokenStream| {
        if !markup.tail.is_empty() {
            let html = std::mem::take(&mut markup.tail).expr();
            pieces.extend(quote!(::gaud::__private::Piece::Html(#html),));
        }
    };
    for node in nodes {
        match node {
            Node::Text(text) => markup.text(text),
            Node::Const(path) => markup.constant(path),
            Node::Splice(expr) => {
                let place = place(expr)?;
                push_markup(&mut markup, &mut pieces);
                pieces.extend(quote_spanned! {expr.span()=> {
                    #[allow(unused_imports)]
                    use ::gaud::__private::{ViaDisplayPiece as _, ViaTextPiece as _};
                    ::gaud::__private::Attr(&(#place)).__gaud_piece()
                },});
            }
            _ => return None,
        }
    }
    push_markup(&mut markup, &mut pieces);
    Some(pieces)
}

/// Returns the value that `expr` names, if it does nothing else and so isn't
/// anything that has to be run.
///
/// A reference to a value is taken off, as it would be a temporary that the
/// text can't hold on to.
fn place(expr: &syn::Expr) -> Option<&syn::Expr> {
    match expr {
        syn::Expr::Path(_) | syn::Expr::Lit(_) => Some(expr),
        syn::Expr::Field(field) => place(&field.base).map(|_| expr),
        syn::Expr::Paren(paren) => place(&paren.expr),
        syn::Expr::Reference(reference) => place(&reference.expr),
        _ => None,
    }
}

/// Returns an expression for the constant that an `escaped!` makes.
pub fn escaped(template: &TextTemplate) -> syn::Result<TokenStream> {
    let mut markup = Generator::default();
    for node in &template.nodes {
        match node {
            Node::Text(text) => markup.text(text),
            Node::Const(path) => markup.constant(path),
            _ => {
                let message = "an `escaped!` is put together when it's compiled, so it can only \
                               have text and `<CONSTANT>`s in it";
                return Err(syn::Error::new(Span::call_site(), message));
            }
        }
    }
    let html = markup.tail.expr();
    Ok(quote!(::gaud::__private::escaped(#html)))
}

/// Returns an expression for the closure that renders the template of an
/// `html!`, which is what a component gives as its template.
pub fn template(fragment: &Fragment) -> syn::Result<TokenStream> {
    let render = render(fragment)?;
    Ok(quote!(move |__gaud_buf: &mut ::gaud::Buffer| #render))
}

/// Returns a block that renders the template of an `html!` into `__gaud_buf`.
pub fn render(fragment: &Fragment) -> syn::Result<TokenStream> {
    let mut generator = Generator::default();
    generator.nodes(&fragment.template.0, Context::Node);
    let is_static = generator.code.is_empty();
    let code = generator.finish();
    match &fragment.scope {
        Some(scope) => Ok(with_context(scope, &code)),
        None if is_static => Ok(quote!({ #code })),
        None => Err(no_scope()),
    }
}

/// Returns a block with `code` in it, where components are handed `scope`.
fn with_context(scope: &syn::Expr, code: &TokenStream) -> TokenStream {
    let imports = imports();
    quote!({ match #scope { __gaud_cx => { #imports #code } } })
}

/// The code of a template in two halves, for before and after its block.
pub struct Halves {
    pub before: TokenStream,
    /// This only pushes markup, and there may be none.
    pub after: Option<TokenStream>,
}

/// Splits a template at the splice of `block`.
///
/// Returns `None` if that's inside of any control flow, or if there's anything
/// dynamic after it.
pub fn halves(fragment: &Fragment, block: &syn::Ident) -> Option<Halves> {
    let mut generator = Generator {
        split_at: Some(block),
        ..Generator::default()
    };
    generator.nodes(&fragment.template.0, Context::Node);
    let before = generator.before.take()?;
    if !generator.code.is_empty() {
        return None;
    }
    let after = generator.finish();
    Some(Halves {
        before: with_context(fragment.scope.as_ref()?, &before),
        after: (!after.is_empty()).then_some(after),
    })
}

fn no_scope() -> syn::Error {
    let message = "a template with dynamic parts needs a scope to keep \
                   what it captures, as in `html!(cx, ..)`";
    syn::Error::new(Span::call_site(), message)
}

fn has_call(nodes: &[Node]) -> bool {
    first_call(nodes).is_some()
}

/// Returns where the first component call in `nodes` is.
fn first_call(nodes: &[Node]) -> Option<Span> {
    nodes.iter().find_map(|node| match node {
        Node::Call(call) => Some(call.span),
        Node::Block(block) => first_call(&block.0),
        Node::Element(element) => first_call(&element.children.as_ref()?.0),
        Node::If(conditional) => first_call_in_if(conditional),
        Node::For(For { body, .. }) | Node::While(While { body, .. }) => first_call(&body.0),
        Node::Match(Match { arms, .. }) => arms.iter().find_map(|arm| first_call(&arm.body.0)),
        Node::Text(_) | Node::Splice(_) | Node::Const(_) | Node::Let(_) => None,
    })
}

fn first_call_in_if(conditional: &If) -> Option<Span> {
    first_call(&conditional.then.0).or_else(|| match conditional.otherwise.as_ref()? {
        Else::If(next) => first_call_in_if(next),
        Else::Block(body) => first_call(&body.0),
    })
}

/// The traits that the code for a splice calls its methods through.
fn imports() -> TokenStream {
    quote! {
        #[allow(unused_imports)]
        use ::gaud::__private::via::*;
    }
}

/// Returns the path of one of the functions that `#[component]` adds next to
/// `component`.
fn hidden(what: &str, component: &syn::Path) -> syn::Path {
    let mut path = component.clone();
    if let Some(last) = path.segments.last_mut() {
        last.ident = quote::format_ident!("__gaud_{what}_{}", last.ident);
    }
    path
}

/// How the value of a splice is handed to the code that renders it.
#[derive(Clone, Copy)]
enum Pass {
    /// By reference, so that a variable can still be used afterwards.
    Borrowed,
    /// By value, which lets an `Html` be rendered and dropped in one call.
    Owned,
}

impl Pass {
    /// A call is the one kind of expression that we know makes a new value,
    /// which nothing else can use after it's rendered.
    fn of(expr: &syn::Expr) -> Pass {
        match expr {
            syn::Expr::Call(_) | syn::Expr::MethodCall(_) => Pass::Owned,
            _ => Pass::Borrowed,
        }
    }
}

/// Markup that's known when the template is compiled.
#[derive(Default)]
struct Markup(Vec<Piece>);

enum Piece {
    Html(String),
    /// An `Escaped` constant.
    Const(syn::ExprPath),
}

impl Markup {
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn push_str(&mut self, html: &str) {
        match self.0.last_mut() {
            _ if html.is_empty() => {}
            Some(Piece::Html(last)) => last.push_str(html),
            _ => self.0.push(Piece::Html(html.to_owned())),
        }
    }

    /// Returns an expression for the markup as a `&'static str`.
    fn expr(&self) -> TokenStream {
        if let [] | [Piece::Html(_)] = &*self.0 {
            let html = match self.0.first() {
                Some(Piece::Html(html)) => html.as_str(),
                _ => "",
            };
            return quote!(#html);
        }
        // The constants are only known to the compiler, so the pieces are
        // joined by functions that it runs.
        let parts = self.0.iter().map(|piece| match piece {
            Piece::Html(html) => quote!(#html),
            Piece::Const(path) => quote_spanned! {path.span()=>
                ::gaud::__private::escaped_str(#path)
            },
        });
        let parts = quote!(&[#(#parts),*]);
        // Every constant item costs the compiler some time, so this makes
        // do with one and the length of its type.
        quote!({
            const __GAUD_JOINED: [u8; ::gaud::__private::joined_len(#parts)] =
                ::gaud::__private::join(#parts);
            ::gaud::__private::joined_str(&__GAUD_JOINED)
        })
    }
}

/// Collects the statements that render a list of nodes.
///
/// Static HTML piles up in `tail` and is only turned into a push when code
/// has to go after it, so that neighbouring pieces end up in one literal.
#[derive(Default)]
struct Generator<'a> {
    code: TokenStream,
    tail: Markup,
    /// The parameter for the block of a component, whose splice is where the
    /// template is split.
    split_at: Option<&'a syn::Ident>,
    /// The code from before that splice, once it was reached.
    before: Option<TokenStream>,
    /// Whether the code is put where a splice can leave the function it's
    /// in, which isn't so for the closure of an `html!`.
    can_leave: bool,
}

impl<'a> Generator<'a> {
    /// Returns a generator for code that's nested in what this one makes.
    ///
    /// It doesn't split the template, as the halves of that would be cut off
    /// in the middle of what this is nested in.
    fn nested(&self) -> Generator<'a> {
        Generator {
            can_leave: self.can_leave,
            ..Generator::default()
        }
    }

    /// Returns the statements that render `nodes`.
    fn block(&self, nodes: &[Node], context: Context) -> TokenStream {
        let mut generator = self.nested();
        generator.nodes(nodes, context);
        generator.finish()
    }

    /// Whether the markup in front of a splice of `expr` can be pushed by
    /// the call that renders it.
    ///
    /// That call is made after `expr` is evaluated. If `expr` leaves the
    /// function, as `(text.parse::<u32>()?)` can in an `html_to!`, the
    /// markup has to be in the buffer by then like the rest before it.
    fn fuses(&self, expr: &syn::Expr) -> bool {
        !self.can_leave || !leaves(expr)
    }

    fn html(&mut self, html: &str) {
        self.tail.push_str(html);
    }

    fn text(&mut self, text: &str) {
        let mut html = String::new();
        for c in text.chars() {
            match c {
                '&' => html.push_str("&amp;"),
                '<' => html.push_str("&lt;"),
                '>' => html.push_str("&gt;"),
                '"' => html.push_str("&quot;"),
                c => html.push(c),
            }
        }
        self.tail.push_str(&html);
    }

    fn constant(&mut self, path: &syn::ExprPath) {
        self.tail.0.push(Piece::Const(path.clone()));
    }

    fn code(&mut self, code: TokenStream) {
        self.flush();
        self.code.extend(code);
    }

    fn flush(&mut self) {
        if !self.tail.is_empty() {
            let html = std::mem::take(&mut self.tail).expr();
            self.code.extend(quote!(__gaud_buf.push_unescaped(#html);));
        }
    }

    fn finish(mut self) -> TokenStream {
        self.flush();
        self.code
    }

    fn nodes(&mut self, nodes: &[Node], context: Context) {
        for node in nodes {
            self.node(node, context);
        }
    }

    fn node(&mut self, node: &Node, context: Context) {
        match node {
            Node::Text(text) => self.text(text),
            Node::Const(path) => self.constant(path),
            Node::Splice(syn::Expr::Path(path))
                if self.split_at.is_some() && path.path.get_ident() == self.split_at =>
            {
                self.flush();
                self.before = Some(std::mem::take(&mut self.code));
            }
            Node::Splice(expr) => {
                let fuse = self.fuses(expr);
                self.splice(expr, expr.span(), context, Pass::of(expr), fuse);
            }
            Node::Block(block) => self.scoped(block, context),
            Node::Element(element) => self.element(element),
            Node::Call(call) => self.call(call),
            Node::If(conditional) => {
                let code = self.if_(conditional, context);
                self.code(code);
            }
            Node::For(For { pat, iter, body }) => {
                let body = self.block(&body.0, context);
                self.code(quote!(for #pat in #iter { #body }));
            }
            Node::While(While { cond, body }) => {
                let body = self.block(&body.0, context);
                self.code(quote!(while #cond { #body }));
            }
            Node::Match(Match { scrutinee, arms }) => {
                let arms = arms.iter().map(|Arm { pat, guard, body }| {
                    let guard = guard.as_ref().map(|guard| quote!(if #guard));
                    let body = self.block(&body.0, context);
                    quote!(#pat #guard => { #body })
                });
                self.code(quote!(match #scrutinee { #(#arms)* }));
            }
            Node::Let(local) => self.code(local.to_token_stream()),
        }
    }

    /// Generates the nodes of a `{ }`, in a scope of their own if there's an
    /// `@let` among them that would otherwise leak into what comes after.
    fn scoped(&mut self, nodes: &Block, context: Context) {
        if nodes.0.iter().any(|node| matches!(node, Node::Let(_))) {
            let body = self.block(&nodes.0, context);
            self.code(quote!({ #body }));
        } else {
            self.nodes(&nodes.0, context);
        }
    }

    /// Generates code that renders the value of `expr`.
    ///
    /// The code gets `span`, so that a type that can't be rendered is
    /// reported there and not on the whole macro. With `fuse`, the markup
    /// in front of the splice is pushed by the call that renders it, which
    /// saves the call to push it.
    fn splice(
        &mut self,
        expr: &dyn ToTokens,
        span: Span,
        context: Context,
        pass: Pass,
        fuse: bool,
    ) {
        if !fuse {
            self.flush();
        }
        let value = match pass {
            Pass::Borrowed => quote_spanned!(span=> &(#expr)),
            Pass::Owned => quote_spanned!(span=> #expr),
        };
        let html = std::mem::take(&mut self.tail);
        let (html, no_html) = (html.expr(), html.is_empty());
        self.code.extend(match (context, no_html) {
            (Context::Node, true) => quote_spanned! {span=>
                ::gaud::__private::Node(#value).__gaud_node(__gaud_buf);
            },
            (Context::Node, false) => quote_spanned! {span=>
                ::gaud::__private::Node(#value).__gaud_node_after(__gaud_buf, #html);
            },
            (Context::Attribute, true) => quote_spanned! {span=>
                ::gaud::__private::Attr(#value).__gaud_attr(__gaud_buf);
            },
            (Context::Attribute, false) => quote_spanned! {span=>
                ::gaud::__private::Attr(#value).__gaud_attr_after(__gaud_buf, #html);
            },
        });
    }

    fn value(&mut self, value: &Value) {
        match value {
            Value::Static(text) => self.text(text),
            Value::Const(path) => self.constant(path),
            Value::Dynamic(expr) => {
                let fuse = self.fuses(expr);
                self.splice(expr, expr.span(), Context::Attribute, Pass::Borrowed, fuse);
            }
        }
    }

    /// Generates code that renders a `#[component]` in place, which is a call
    /// to the function that does so.
    ///
    /// A block goes to a function that renders the component around it. If
    /// there's nothing dynamic in it, it's passed as an `Html` like any other
    /// argument, since that's only a pointer to a constant.
    fn call(&mut self, call: &Call) {
        let (receiver, args) = (call.receiver.iter(), call.args.iter());
        let (mut what, mut last) = ("component", None);
        if let Some(children) = &call.children {
            let mut block = Generator::default();
            block.nodes(&children.0, Context::Node);
            last = Some(if block.code.is_empty() {
                let html = static_expr(block.tail.expr());
                quote_spanned!(call.span=> ::gaud::__private::FromBlock::from_block(&#html),)
            } else {
                what = "takes_a_block";
                let block = block.finish();
                quote!(|__gaud_buf: &mut ::gaud::Buffer| { #block },)
            });
        }
        let function = hidden(what, &call.component);
        self.code(quote_spanned! {call.span=>
            #(#receiver .)* #function(
                ::gaud::__private::Hand::hand(__gaud_cx),
                #(#args,)*
                #last
                __gaud_buf,
            );
        });
    }

    fn element(&mut self, element: &Element) {
        let name = &element.name;
        self.html("<");
        self.html(name);

        if !element.classes.is_empty() {
            self.html(" class=\"");
            for (i, class) in element.classes.iter().enumerate() {
                self.conditional(class.toggle.as_ref(), |g| {
                    if i > 0 {
                        g.html(" ");
                    }
                    g.value(&class.value);
                });
            }
            self.html("\"");
        }

        if let Some(id) = &element.id {
            self.html(" id=\"");
            self.value(id);
            self.html("\"");
        }

        for attribute in &element.attributes {
            self.attribute(attribute);
        }

        self.html(">");
        if let Some(children) = &element.children {
            self.scoped(children, Context::Node);
            self.html(&format!("</{name}>"));
        }
    }

    fn attribute(&mut self, attribute: &Attribute) {
        let name = &attribute.name;
        let open = format!(" {name}=\"");

        match &attribute.kind {
            AttributeKind::Empty => self.html(&format!(" {name}")),
            AttributeKind::Toggle(condition) => {
                self.conditional(Some(condition), |g| g.html(&format!(" {name}")));
            }
            AttributeKind::Value(value) => {
                self.html(&open);
                self.value(value);
                self.html("\"");
            }
            AttributeKind::Concat(parts) => {
                self.html(&open);
                self.scoped(parts, Context::Attribute);
                self.html("\"");
            }
            AttributeKind::Optional(option) => {
                let mut inner = self.nested();
                inner.html(&open);
                let value = quote!(__gaud_value);
                inner.splice(
                    &value,
                    option.span(),
                    Context::Attribute,
                    Pass::Borrowed,
                    true,
                );
                inner.html("\"");
                let inner = inner.finish();
                self.code(quote! {
                    if let ::core::option::Option::Some(__gaud_value) = #option { #inner }
                });
            }
        }
    }

    /// Runs `f` to generate code that only runs if `condition` holds, or
    /// always when there's none.
    fn conditional(&mut self, condition: Option<&syn::Expr>, f: impl FnOnce(&mut Generator<'a>)) {
        let Some(condition) = condition else {
            return f(self);
        };
        let mut inner = self.nested();
        f(&mut inner);
        let inner = inner.finish();
        self.code(quote!(if #condition { #inner }));
    }

    fn if_(&self, conditional: &If, context: Context) -> TokenStream {
        let If {
            cond,
            then,
            otherwise,
        } = conditional;
        let then = self.block(&then.0, context);
        let otherwise = match otherwise {
            None => None,
            Some(Else::If(next)) => {
                let next = self.if_(next, context);
                Some(quote!(else #next))
            }
            Some(Else::Block(body)) => {
                let body = self.block(&body.0, context);
                Some(quote!(else { #body }))
            }
        };
        quote!(if #cond { #then } #otherwise)
    }
}

/// Whether evaluating `expr` can leave the function it's in. A macro counts
/// as we can't see what it expands to.
fn leaves(expr: &syn::Expr) -> bool {
    struct Leaves(bool);

    impl<'ast> Visit<'ast> for Leaves {
        fn visit_expr(&mut self, expr: &'ast syn::Expr) {
            use syn::Expr::*;
            match expr {
                Try(_) | Return(_) | Break(_) | Continue(_) | Await(_) | Yield(_) | Macro(_) => {
                    self.0 = true;
                }
                _ => visit::visit_expr(self, expr),
            }
        }

        fn visit_macro(&mut self, _: &'ast syn::Macro) {
            self.0 = true;
        }
    }

    let mut leaves = Leaves(false);
    leaves.visit_expr(expr);
    leaves.0
}
