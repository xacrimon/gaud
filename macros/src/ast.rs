use crate::elements::{self, Kind};
use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::ext::IdentExt;
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{
    Error, Expr, ExprPath, Ident, LitFloat, LitInt, LitStr, Local, Pat, Path, Result, Stmt, Token,
};
use syn::{braced, bracketed, parenthesized, token};

/// Where a node is, which decides what's allowed there and how splices are
/// rendered.
#[derive(Clone, Copy, PartialEq)]
pub enum Context {
    Node,
    Attribute,
}

pub struct Template(pub Vec<Node>);

/// The input of `html!`, a template with the scope that keeps its captures
/// in front. A template without dynamic parts doesn't need one.
pub struct Fragment {
    pub scope: Option<Expr>,
    pub template: Template,
}

/// The input of `html_to!`, a buffer followed by a template.
pub struct Write {
    pub buffer: Expr,
    pub template: Template,
}

pub enum Node {
    /// `!DOCTYPE`
    Doctype,
    /// `"text"`
    Text(String),
    /// `(expr)`
    Splice(Expr),
    /// `<CONSTANT>`
    Const(ExprPath),
    /// `{ .. }`
    Block(Block),
    Element(Element),
    Call(Call),
    If(If),
    For(For),
    While(While),
    Match(Match),
    /// `@let pat = expr;`
    Let(Local),
}

pub struct Block(pub Vec<Node>);

/// `name.class#id attr="value" { .. }` or `name;`
pub struct Element {
    pub name: String,
    pub classes: Vec<Class>,
    pub id: Option<Value>,
    pub attributes: Vec<Attribute>,
    /// `None` for a void element.
    pub children: Option<Block>,
}

/// `.name`, `.(expr)` or `.<CONSTANT>`, with a `[toggle]` after it or not
pub struct Class {
    pub value: Value,
    pub toggle: Option<Expr>,
}

pub enum Value {
    Static(String),
    Dynamic(Expr),
    /// `<CONSTANT>`
    Const(ExprPath),
}

pub struct Attribute {
    pub name: String,
    pub kind: AttributeKind,
}

pub enum AttributeKind {
    /// `name`
    Empty,
    /// `name[condition]`
    Toggle(Expr),
    /// `name="value"`, `name=(expr)` or `name=<CONSTANT>`
    Value(Value),
    /// `name={ "a" (b) }`
    Concat(Block),
    /// `name=[option]`
    Optional(Expr),
}

/// `@component(args) { children }`, which renders a `#[component]` in place.
/// The children are optional, and are passed as one more argument.
pub struct Call {
    /// What the component is called on if it's a method, as in
    /// `@self.row(..)`.
    pub receiver: Option<TokenStream>,
    /// The path of a function, or the name of a method.
    pub component: Path,
    pub args: Punctuated<Expr, Token![,]>,
    pub children: Option<Block>,
    pub span: Span,
}

/// `@if cond { .. } @else if cond { .. } @else { .. }`
pub struct If {
    pub cond: Expr,
    pub then: Block,
    pub otherwise: Option<Else>,
}

pub enum Else {
    If(Box<If>),
    Block(Block),
}

/// `@for pat in iter { .. }`
pub struct For {
    pub pat: Pat,
    pub iter: Expr,
    pub body: Block,
}

/// `@while cond { .. }`
pub struct While {
    pub cond: Expr,
    pub body: Block,
}

/// `@match scrutinee { pat => .., pat if guard => { .. } }`
pub struct Match {
    pub scrutinee: Expr,
    pub arms: Vec<Arm>,
}

pub struct Arm {
    pub pat: Pat,
    pub guard: Option<Expr>,
    pub body: Block,
}

/// The input of `text!`, which is what an attribute value can be made of.
pub struct TextTemplate {
    /// Whether it starts with `move`, which makes it own what it uses.
    pub owned: bool,
    pub nodes: Vec<Node>,
}

impl Parse for TextTemplate {
    fn parse(input: ParseStream) -> Result<Self> {
        let owned = input.parse::<Option<Token![move]>>()?.is_some();
        let nodes = nodes(input, Context::Attribute)?;
        Ok(TextTemplate { owned, nodes })
    }
}

impl Parse for Template {
    fn parse(input: ParseStream) -> Result<Self> {
        nodes(input, Context::Node).map(Template)
    }
}

impl Parse for Fragment {
    fn parse(input: ParseStream) -> Result<Self> {
        // A template never has a `,` at this level, so an expression with
        // one after it can only be the scope.
        let ahead = input.fork();
        let scope = match ahead.parse::<Expr>() {
            Ok(scope) if ahead.peek(Token![,]) => {
                input.parse::<Expr>()?;
                input.parse::<Token![,]>()?;
                Some(scope)
            }
            _ => None,
        };
        let template = input.parse()?;
        Ok(Fragment { scope, template })
    }
}

impl Parse for Write {
    fn parse(input: ParseStream) -> Result<Self> {
        let buffer = input.parse()?;
        input.parse::<Token![,]>()?;
        let template = input.parse()?;
        Ok(Write { buffer, template })
    }
}

fn nodes(input: ParseStream, context: Context) -> Result<Vec<Node>> {
    let mut nodes = Vec::new();
    while !input.is_empty() {
        nodes.push(node(input, context)?);
    }
    Ok(nodes)
}

fn node(input: ParseStream, context: Context) -> Result<Node> {
    let in_node = context == Context::Node;

    if input.peek(LitStr) {
        Ok(Node::Text(input.parse::<LitStr>()?.value()))
    } else if input.peek(token::Paren) {
        parenthesized_expr(input).map(Node::Splice)
    } else if input.peek(Token![<]) {
        constant(input).map(Node::Const)
    } else if input.peek(token::Brace) {
        block(input, context).map(Node::Block)
    } else if input.peek(Token![@]) {
        input.parse::<Token![@]>()?;
        control(input, context)
    } else if in_node && input.peek(Token![!]) {
        input.parse::<Token![!]>()?;
        let doctype = input.call(Ident::parse_any)?;
        if doctype != "DOCTYPE" {
            return Err(Error::new(doctype.span(), "expected `DOCTYPE` after `!`"));
        }
        Ok(Node::Doctype)
    } else if in_node && (peek_name(input) || input.peek(Token![.]) || input.peek(Token![#])) {
        input.parse().map(Node::Element)
    } else if in_node {
        Err(input.error("expected an element, a string literal, `(..)`, `<..>`, `{..}` or `@`"))
    } else {
        Err(input.error(
            "expected a string literal, `(..)`, `<..>`, `{..}` or `@` in an attribute value",
        ))
    }
}

fn block(input: ParseStream, context: Context) -> Result<Block> {
    let content;
    braced!(content in input);
    nodes(&content, context).map(Block)
}

fn parenthesized_expr(input: ParseStream) -> Result<Expr> {
    let content;
    parenthesized!(content in input);
    content.parse()
}

/// Parses a `<CONSTANT>`. Only a path can be in it, as the `>` after any
/// other expression would be read as a comparison.
fn constant(input: ParseStream) -> Result<ExprPath> {
    input.parse::<Token![<]>()?;
    let path = input.parse()?;
    if !input.peek(Token![>]) {
        return Err(input.error("expected `>` after the path of a constant"));
    }
    input.parse::<Token![>]>()?;
    Ok(path)
}

fn bracketed_expr(input: ParseStream) -> Result<Option<Expr>> {
    if !input.peek(token::Bracket) {
        return Ok(None);
    }
    let content;
    bracketed!(content in input);
    content.parse().map(Some)
}

/// Parses what comes after an `@`.
fn control(input: ParseStream, context: Context) -> Result<Node> {
    if input.peek(Token![if]) {
        if_(input, context).map(Node::If)
    } else if input.peek(Token![for]) {
        input.parse::<Token![for]>()?;
        let pat = Pat::parse_multi_with_leading_vert(input)?;
        input.parse::<Token![in]>()?;
        let iter = Expr::parse_without_eager_brace(input)?;
        let body = block(input, context)?;
        Ok(Node::For(For { pat, iter, body }))
    } else if input.peek(Token![while]) {
        input.parse::<Token![while]>()?;
        let cond = Expr::parse_without_eager_brace(input)?;
        let body = block(input, context)?;
        Ok(Node::While(While { cond, body }))
    } else if input.peek(Token![match]) {
        input.parse::<Token![match]>()?;
        let scrutinee = Expr::parse_without_eager_brace(input)?;
        let content;
        braced!(content in input);
        let mut arms = Vec::new();
        while !content.is_empty() {
            arms.push(arm(&content, context)?);
        }
        Ok(Node::Match(Match { scrutinee, arms }))
    } else if input.peek(Token![let]) {
        match input.parse()? {
            Stmt::Local(local) => Ok(Node::Let(local)),
            other => Err(Error::new_spanned(other, "expected a `let` binding")),
        }
    } else if input.peek(Token![else]) {
        Err(input.error("`@else` has to come right after an `@if` block"))
    } else if !peek_name(input) {
        Err(input.error("expected `if`, `for`, `while`, `match`, `let` or a call after `@`"))
    } else if context == Context::Attribute {
        Err(input.error("an attribute value can't contain a component"))
    } else {
        input.parse().map(Node::Call)
    }
}

fn if_(input: ParseStream, context: Context) -> Result<If> {
    input.parse::<Token![if]>()?;
    let cond = Expr::parse_without_eager_brace(input)?;
    let then = block(input, context)?;

    let otherwise = if input.peek(Token![@]) && input.peek2(Token![else]) {
        input.parse::<Token![@]>()?;
        input.parse::<Token![else]>()?;
        if input.peek(Token![if]) {
            Some(Else::If(Box::new(if_(input, context)?)))
        } else {
            Some(Else::Block(block(input, context)?))
        }
    } else {
        None
    };

    Ok(If {
        cond,
        then,
        otherwise,
    })
}

fn arm(input: ParseStream, context: Context) -> Result<Arm> {
    let pat = Pat::parse_multi_with_leading_vert(input)?;
    let guard = if input.peek(Token![if]) {
        input.parse::<Token![if]>()?;
        Some(input.parse()?)
    } else {
        None
    };
    input.parse::<Token![=>]>()?;

    let body = if input.peek(token::Brace) {
        block(input, context)?
    } else {
        Block(vec![node(input, context)?])
    };
    input.parse::<Option<Token![,]>>()?;

    Ok(Arm { pat, guard, body })
}

impl Parse for Call {
    fn parse(input: ParseStream) -> Result<Self> {
        // This isn't parsed as an expression, as a splice after the call
        // would then be taken for a second list of arguments.
        let first: Path = input.call(Path::parse_mod_style)?;
        let start = first.span();
        // With dots in it, the last name is a method and what's before it is
        // what the method is called on.
        let mut names = Vec::new();
        while input.peek(Token![.]) {
            input.parse::<Token![.]>()?;
            names.push(input.call(Ident::parse_any)?);
        }
        let (receiver, component) = match names.pop() {
            Some(method) => (Some(quote!(#first #(. #names)*)), Path::from(method)),
            None => (None, first),
        };
        // A component that only takes a block can leave the `()` out.
        let (args, span) = if input.peek(token::Paren) {
            let content;
            let paren = parenthesized!(content in input);
            let args = content.parse_terminated(Expr::parse, Token![,])?;
            (args, start.join(paren.span.close()).unwrap_or(start))
        } else if input.peek(token::Brace) {
            (Punctuated::new(), start)
        } else {
            let message = "expected the arguments of a component, like `card(..)`. \
                           Anything else that returns an `Html` is written `(f(..))`";
            return Err(input.error(message));
        };

        let children = if input.peek(token::Brace) {
            Some(block(input, Context::Node)?)
        } else {
            None
        };

        Ok(Call {
            receiver,
            component,
            args,
            children,
            span,
        })
    }
}

impl Parse for Element {
    fn parse(input: ParseStream) -> Result<Self> {
        let span = input.span();
        let name = if peek_name(input) {
            name(input, NameKind::Element, "expected an element name")?.text
        } else {
            "div".to_owned()
        };
        let void = match elements::kind(&name) {
            Kind::Void => true,
            Kind::Normal => false,
            Kind::Unknown => {
                let message =
                    format!("unknown element `{name}`, a custom element needs a `-` in its name");
                return Err(Error::new(span, message));
            }
        };

        let mut classes = Vec::new();
        let mut id = None;
        let mut attributes = Vec::new();
        // In `.w-4.-mt-2` the lexer reads `4.` as a float, which leaves the
        // next class without a `.` in front of it.
        let mut dot_taken = false;

        let children = loop {
            if dot_taken || input.peek(Token![.]) {
                if !dot_taken {
                    input.parse::<Token![.]>()?;
                }
                let value;
                (value, dot_taken) = shorthand(input)?;
                let toggle = bracketed_expr(input)?;
                classes.push(Class { value, toggle });
            } else if input.peek(Token![#]) {
                let hash = input.parse::<Token![#]>()?;
                let value;
                (value, dot_taken) = shorthand(input)?;
                if id.replace(value).is_some() {
                    return Err(Error::new(hash.span, "an element can only have one id"));
                }
            } else if input.peek(Token![;]) {
                input.parse::<Token![;]>()?;
                break None;
            } else if input.peek(token::Brace) {
                break Some(block(input, Context::Node)?);
            } else if input.is_empty() {
                return Err(input.error("expected `{` or `;` to end the element"));
            } else {
                let span = input.span();
                let attribute: Attribute = input.parse()?;
                let taken = match attribute.name.as_str() {
                    "class" => !classes.is_empty(),
                    "id" => id.is_some(),
                    _ => false,
                };
                if taken {
                    let message = format!("`{}` is already set by the shorthand", attribute.name);
                    return Err(Error::new(span, message));
                }
                attributes.push(attribute);
            }
        };

        match (&children, void) {
            (Some(_), true) => {
                let message =
                    format!("`{name}` is a void element and can't have children, write `{name};`");
                Err(Error::new(span, message))
            }
            (None, false) => {
                let message =
                    format!("`{name}` isn't a void element, write `{name} {{}}` if it's empty");
                Err(Error::new(span, message))
            }
            _ => Ok(Element {
                name,
                classes,
                id,
                attributes,
                children,
            }),
        }
    }
}

/// Parses what comes after the `.` or `#` of a class or id shorthand. Also
/// returns whether the `.` of a class that follows was taken, see [`Name`].
fn shorthand(input: ParseStream) -> Result<(Value, bool)> {
    if input.peek(token::Paren) {
        Ok((Value::Dynamic(parenthesized_expr(input)?), false))
    } else if input.peek(Token![<]) {
        Ok((Value::Const(constant(input)?), false))
    } else if input.peek(LitStr) {
        Ok((Value::Static(input.parse::<LitStr>()?.value()), false))
    } else {
        let name = name(
            input,
            NameKind::Class,
            "expected a name, a string literal, `(..)` or `<..>`",
        )?;
        Ok((Value::Static(name.text), name.dot_taken))
    }
}

impl Parse for Attribute {
    fn parse(input: ParseStream) -> Result<Self> {
        let name = if input.peek(LitStr) {
            let literal = input.parse::<LitStr>()?;
            let name = literal.value();
            let invalid = |c: char| c.is_whitespace() || c.is_control() || "\"'>/=".contains(c);
            if name.is_empty() || name.contains(invalid) {
                return Err(Error::new(
                    literal.span(),
                    "this isn't a valid attribute name",
                ));
            }
            name
        } else {
            name(
                input,
                NameKind::Attribute,
                "expected an attribute, `{` or `;`",
            )?
            .text
        };

        let kind = if input.peek(Token![=]) {
            input.parse::<Token![=]>()?;
            if input.peek(LitStr) {
                AttributeKind::Value(Value::Static(input.parse::<LitStr>()?.value()))
            } else if input.peek(LitInt) {
                let number = input.parse::<LitInt>()?;
                AttributeKind::Value(Value::Static(number.base10_digits().to_owned()))
            } else if input.peek(token::Paren) {
                AttributeKind::Value(Value::Dynamic(parenthesized_expr(input)?))
            } else if input.peek(Token![<]) {
                AttributeKind::Value(Value::Const(constant(input)?))
            } else if input.peek(token::Brace) {
                AttributeKind::Concat(block(input, Context::Attribute)?)
            } else if let Some(option) = bracketed_expr(input)? {
                AttributeKind::Optional(option)
            } else {
                let message =
                    "expected a string literal, `(..)`, `<..>`, `{..}` or `[..]` as the value";
                return Err(input.error(message));
            }
        } else if let Some(condition) = bracketed_expr(input)? {
            AttributeKind::Toggle(condition)
        } else {
            AttributeKind::Empty
        };

        Ok(Attribute { name, kind })
    }
}

/// A name made of identifiers and numbers with `-` in between, like
/// `my-element` or `mt-4`.
///
/// Whitespace isn't visible to us, so `a - b` is the same name as `a-b`.
struct Name {
    text: String,
    /// Set if the name ended in a number and a `.` came after it. The lexer
    /// reads those two as one float, so the `.` is gone from the input.
    dot_taken: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum NameKind {
    Element,
    /// May also start with `-`, as in `-mt-2`.
    Class,
    /// May also start with `@` or `:` and have `:` in between, as in
    /// `hx-on:click`.
    Attribute,
}

fn peek_name(input: ParseStream) -> bool {
    input.peek(Ident::peek_any) || input.peek(LitInt) || input.peek(LitFloat)
}

fn name(input: ParseStream, kind: NameKind, expected: &str) -> Result<Name> {
    let span = input.span();
    let mut text = String::new();

    match kind {
        NameKind::Element => {}
        NameKind::Class => text.push_str(&joiners(input, kind)),
        NameKind::Attribute => {
            if input.parse::<Option<Token![@]>>()?.is_some() {
                text.push('@');
            } else if input.parse::<Option<Token![:]>>()?.is_some() {
                text.push(':');
            }
        }
    }

    loop {
        let part = if input.peek(Ident::peek_any) {
            input.call(Ident::parse_any)?.unraw().to_string()
        } else if input.peek(LitInt) {
            input.parse::<LitInt>()?.to_string()
        } else if input.peek(LitFloat) {
            input.parse::<LitFloat>()?.to_string()
        } else {
            return Err(Error::new(span, expected));
        };
        if let Some(number) = part.strip_suffix('.') {
            text.push_str(number);
            return Ok(Name {
                text,
                dot_taken: true,
            });
        }
        text.push_str(&part);

        // A `-` only belongs to the name if more of the name comes after it.
        let ahead = input.fork();
        if joiners(&ahead, kind).is_empty() || !peek_name(&ahead) {
            return Ok(Name {
                text,
                dot_taken: false,
            });
        }
        text.push_str(&joiners(input, kind));
    }
}

fn joiners(input: ParseStream, kind: NameKind) -> String {
    let mut joiners = String::new();
    loop {
        if input
            .parse::<Option<Token![-]>>()
            .is_ok_and(|dash| dash.is_some())
        {
            joiners.push('-');
        } else if kind == NameKind::Attribute
            && input
                .parse::<Option<Token![:]>>()
                .is_ok_and(|colon| colon.is_some())
        {
            joiners.push(':');
        } else {
            return joiners;
        }
    }
}
