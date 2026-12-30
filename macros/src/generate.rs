use crate::ast::*;
use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::spanned::Spanned;

pub fn html(fragment: &Fragment) -> syn::Result<TokenStream> {
    let mut generator = Generator::default();
    generator.nodes(&fragment.template.0, Context::Node);

    let scope = fragment.scope.as_ref();
    if generator.code.is_empty() {
        let html = static_html(&generator.tail);
        // The scope is still used, so that it isn't an unused variable in a
        // component that happens to have nothing dynamic in it.
        let scope = scope.into_iter();
        return Ok(quote!({ #(let _ = &#scope;)* #html }));
    }
    let Some(scope) = scope else {
        let message = "a template with dynamic parts needs a scope to keep \
                       what it captures, as in `html!(cx, ..)`";
        return Err(syn::Error::new(Span::call_site(), message));
    };

    let imports = imports();
    let code = generator.finish();
    Ok(quote! {
        ::gaud::Scope::html(#scope, move |__gaud_buf: &mut ::gaud::Buffer| { #imports #code })
    })
}

/// Returns an expression for an `Html` of a constant string.
pub fn static_html(html: &str) -> TokenStream {
    quote!(::gaud::Html::from_static(const { &::gaud::__private::Static::new(#html) }))
}

/// Returns an expression for an `Html` that renders `nodes`. It borrows what
/// it uses and only lives until the end of the statement it's in.
fn borrowed_html(nodes: &[Node]) -> TokenStream {
    let mut generator = Generator::default();
    generator.nodes(nodes, Context::Node);
    if generator.code.is_empty() {
        return static_html(&generator.tail);
    }

    let code = generator.finish();
    quote!(::gaud::__private::Record::new(|__gaud_buf: &mut ::gaud::Buffer| { #code }).html())
}

pub fn html_to(write: &Write) -> TokenStream {
    let buffer = &write.buffer;
    let imports = imports();
    let code = block(&write.template.0, Context::Node);
    quote!({
        let __gaud_buf: &mut ::gaud::Buffer = #buffer;
        #imports
        #code
    })
}

/// Returns the statements that render `nodes`.
fn block(nodes: &[Node], context: Context) -> TokenStream {
    let mut generator = Generator::default();
    generator.nodes(nodes, context);
    generator.finish()
}

/// The traits that the code for a splice calls its methods through.
fn imports() -> TokenStream {
    quote! {
        #[allow(unused_imports)]
        use ::gaud::__private::{
            ViaDisplay as _, ViaRender as _, ViaText as _, ViaTextDisplay as _, ViaValue as _,
        };
    }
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

/// Collects the statements that render a list of nodes.
///
/// Static HTML piles up in `tail` and is only turned into a push when code
/// has to go after it, so that neighbouring pieces end up in one literal.
#[derive(Default)]
struct Generator {
    code: TokenStream,
    tail: String,
}

impl Generator {
    fn html(&mut self, html: &str) {
        self.tail.push_str(html);
    }

    fn text(&mut self, text: &str) {
        for c in text.chars() {
            match c {
                '&' => self.tail.push_str("&amp;"),
                '<' => self.tail.push_str("&lt;"),
                '>' => self.tail.push_str("&gt;"),
                '"' => self.tail.push_str("&quot;"),
                c => self.tail.push(c),
            }
        }
    }

    fn code(&mut self, code: TokenStream) {
        self.flush();
        self.code.extend(code);
    }

    fn flush(&mut self) {
        if !self.tail.is_empty() {
            let html = std::mem::take(&mut self.tail);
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
            Node::Doctype => self.html("<!DOCTYPE html>"),
            Node::Text(text) => self.text(text),
            Node::Splice(expr) => self.splice(expr, expr.span(), context, Pass::of(expr)),
            Node::Block(block) => self.scoped(block, context),
            Node::Element(element) => self.element(element),
            Node::Call(call) => self.call(call),
            Node::If(conditional) => self.code(if_(conditional, context)),
            Node::For(For { pat, iter, body }) => {
                let body = block(&body.0, context);
                self.code(quote!(for #pat in #iter { #body }));
            }
            Node::While(While { cond, body }) => {
                let body = block(&body.0, context);
                self.code(quote!(while #cond { #body }));
            }
            Node::Match(Match { scrutinee, arms }) => {
                let arms = arms.iter().map(|Arm { pat, guard, body }| {
                    let guard = guard.as_ref().map(|guard| quote!(if #guard));
                    let body = block(&body.0, context);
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
            let body = block(&nodes.0, context);
            self.code(quote!({ #body }));
        } else {
            self.nodes(&nodes.0, context);
        }
    }

    /// Generates code that renders the value of `expr`.
    ///
    /// The code gets `span`, so that a type that can't be rendered is
    /// reported there and not on the whole macro.
    fn splice(&mut self, expr: &dyn ToTokens, span: Span, context: Context, pass: Pass) {
        let value = match pass {
            Pass::Borrowed => quote_spanned!(span=> &(#expr)),
            Pass::Owned => quote_spanned!(span=> #expr),
        };
        self.code(match context {
            Context::Node => quote_spanned! {span=>
                ::gaud::__private::Node(#value).__gaud_node(__gaud_buf);
            },
            Context::Attribute => quote_spanned! {span=>
                ::gaud::__private::Attr(#value).__gaud_attr(__gaud_buf);
            },
        });
    }

    fn value(&mut self, value: &Value) {
        match value {
            Value::Static(text) => self.text(text),
            Value::Dynamic(expr) => {
                self.splice(expr, expr.span(), Context::Attribute, Pass::Borrowed);
            }
        }
    }

    fn call(&mut self, call: &Call) {
        let Call {
            callee,
            args,
            children,
            span,
        } = call;
        let args = args.iter();
        let children = borrowed_html(&children.0);
        let call = quote!(#callee(#(#args,)* #children));
        self.splice(&call, *span, Context::Node, Pass::Owned);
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
                let mut inner = Generator::default();
                inner.html(&open);
                let value = quote!(__gaud_value);
                inner.splice(&value, option.span(), Context::Attribute, Pass::Borrowed);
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
    fn conditional(&mut self, condition: Option<&syn::Expr>, f: impl FnOnce(&mut Generator)) {
        let Some(condition) = condition else {
            return f(self);
        };
        let mut inner = Generator::default();
        f(&mut inner);
        let inner = inner.finish();
        self.code(quote!(if #condition { #inner }));
    }
}

fn if_(conditional: &If, context: Context) -> TokenStream {
    let If {
        cond,
        then,
        otherwise,
    } = conditional;
    let then = block(&then.0, context);
    let otherwise = match otherwise {
        None => None,
        Some(Else::If(next)) => {
            let next = if_(next, context);
            Some(quote!(else #next))
        }
        Some(Else::Block(body)) => {
            let body = block(&body.0, context);
            Some(quote!(else { #body }))
        }
    };
    quote!(if #cond { #then } #otherwise)
}
