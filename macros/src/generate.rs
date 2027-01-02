use crate::ast::*;
use crate::tokens::{self, Code, Error, Input, Result, Tokens};
use proc_macro::{Delimiter, Group, Ident, Literal, Span, TokenTree};

pub fn html(fragment: &Fragment) -> Result<Code> {
    let at = Span::call_site();
    let mut code = Code::default();
    let scope = fragment.scope.as_deref();
    let mut generator = Generator::default();
    generator.nodes(&fragment.nodes, Context::Node);

    if generator.code.is_empty() {
        let Some(scope) = scope else {
            static_expr(&mut code, &generator.tail);
            return Ok(code);
        };
        // The scope is still used, so that it isn't an unused variable in a
        // function that happens to have nothing dynamic in it, and so that
        // it's checked to be one before the template gets something dynamic.
        code.braces(at, |code| {
            code.src(at, "let _ = ::gaud::__private::scope");
            code.parens(at, |code| code.copy(scope));
            code.src(at, ";");
            static_expr(code, &generator.tail);
        });
        return Ok(code);
    }
    let Some(scope) = scope else {
        return Err(no_scope());
    };

    let has_call = first_call(&fragment.nodes).is_some();
    let html = |code: &mut Code, scope: &[TokenTree], inner: Code| {
        code.src(at, "::gaud::Scope::html");
        code.parens(at, |code| {
            code.src(at, "::gaud::__private::scope");
            code.parens(at, |code| code.copy(scope));
            code.src(at, ", move |__gaud_buf|");
            code.braces(at, |code| {
                imports(code, &[]);
                code.extend(inner);
            });
        });
    };
    if !has_call {
        html(&mut code, scope, generator.finish());
    } else if let [TokenTree::Ident(_)] = scope {
        let mut inner = Code::default();
        with_context(&mut inner, scope, generator.finish());
        html(&mut code, scope, inner);
    } else {
        let mut inner = Code::default();
        let context = Ident::new("__gaud_cx", at);
        html(&mut inner, &[context.into()], generator.finish());
        with_context(&mut code, scope, inner);
    }
    Ok(code)
}

/// Adds `inner` with the value of `scope` as `__gaud_cx` in it, which is what
/// components are handed.
fn with_context(code: &mut Code, scope: &[TokenTree], inner: Code) {
    let at = Span::call_site();
    if let [TokenTree::Ident(_)] = scope {
        code.src(at, "let __gaud_cx =");
        code.copy(scope);
        code.src(at, ";");
        code.extend(inner);
        return;
    }
    // A `let` would end the life of a scope that was made right in the macro's
    // arguments.
    code.src(at, "match");
    code.copy(scope);
    code.braces(at, |code| {
        code.src(at, "__gaud_cx =>");
        code.braces(at, |code| code.extend(inner));
    });
}

/// Returns an expression for an `Html` of an empty string.
pub fn empty_html(code: &mut Code) {
    static_expr(code, &Markup::default());
}

/// Adds an expression for an `Html` of `markup`.
fn static_expr(code: &mut Code, markup: &Markup) {
    let at = Span::call_site();
    code.src(at, "::gaud::Html::from_static");
    code.parens(at, |code| {
        code.src(at, "const");
        code.braces(at, |code| {
            code.src(at, "&::gaud::__private::Static::new");
            code.parens(at, |code| markup.expr(code));
        });
    });
}

pub fn html_to(write: &Write) -> Result<Code> {
    if let Some(span) = first_call(&write.nodes) {
        let message = "a component can't be used in `html_to!`, which has no context to hand it";
        return Err(Error::new(span, message));
    }
    // What's spliced in is run right in the caller's function here, so it
    // can leave it with a `?`.
    let mut generator = Generator {
        can_leave: true,
        ..Generator::default()
    };
    generator.nodes(&write.nodes, Context::Node);

    let at = Span::call_site();
    let mut code = Code::default();
    code.braces(at, |code| {
        code.src(at, "let __gaud_buf: &mut ::gaud::Buffer =");
        code.copy(&write.buffer);
        code.src(at, ";");
        imports(code, &[]);
        code.extend(generator.finish());
    });
    Ok(code)
}

/// Returns an expression for the text of a `text!`. Without `move` it's a
/// reference to a temporary, which lives as long as the `let` that the text
/// is bound with.
pub fn text(template: &TextTemplate) -> Code {
    let at = Span::call_site();
    let mut code = Code::default();
    if !template.owned
        && let Some(pieces) = pieces(&template.nodes)
    {
        code.src(at, "&::gaud::__private::Pieces");
        code.braces(at, |code| {
            code.src(at, "pieces: &");
            code.group(Delimiter::Bracket, at, |code| code.extend(pieces));
        });
        return code;
    }

    let mut generator = Generator::default();
    generator.nodes(&template.nodes, Context::Attribute);
    let (start, closure) = if template.owned {
        ("::gaud::TextFn", "move |__gaud_buf: &mut ::gaud::Buffer|")
    } else {
        ("&::gaud::TextFn", "|__gaud_buf: &mut ::gaud::Buffer|")
    };
    code.src(at, start);
    code.parens(at, |code| {
        code.src(at, closure);
        code.braces(at, |code| {
            imports(code, &[]);
            code.extend(generator.finish());
        });
    });
    code
}

/// Returns an expression for the `Attrs` of an `attrs!`.
pub fn attrs(attributes: &Attributes) -> Code {
    let mut code = Code::default();
    attrs_expr(&mut code, attributes);
    code
}

/// Adds an expression for an `Attrs` of `attributes`.
///
/// It's a reference to a closure, which lives as long as the `let` it's
/// bound with or the call it's an argument of. The closure writes the classes
/// or everything else, as an element puts those in two places.
///
/// What's spread into it is evaluated once, when it's made, and kept next to
/// the closure. The closure would otherwise evaluate it for each of the two.
fn attrs_expr(code: &mut Code, attributes: &Attributes) {
    let at = Span::call_site();
    let is_empty = attributes.classes.is_empty() && attributes.id.is_none();
    if let ([Item::Spread(expr)], true) = (&*attributes.list, is_empty) {
        // This is the set that's spread, which is still `NONE` if it was.
        return code.parens(at, |code| code.copy(expr));
    }

    let mut spreads = Vec::new();
    let (mut classes, mut rest) = (Generator::default(), Generator::default());
    for class in &attributes.classes {
        classes.conditional(class.toggle.as_ref(), |g| {
            g.html(" ");
            g.value(&class.value);
        });
    }
    if let Some(id) = &attributes.id {
        rest.html(" id=\"");
        rest.value(id);
        rest.html("\"");
    }
    for item in &attributes.list {
        match item {
            Item::Spread(expr) => {
                for (generator, part) in [(&mut classes, "classes"), (&mut rest, "rest")] {
                    generator.flush();
                    let spread = spreads.len();
                    generator.src("__gaud_spreads");
                    generator.code.group(Delimiter::Bracket, at, |code| {
                        code.push(Literal::usize_unsuffixed(spread));
                    });
                    generator.src(&format!(".__gaud_{part}(__gaud_buf);"));
                }
                spreads.push(expr);
            }
            Item::Attribute(attribute) if attribute.name == "class" => classes.class(attribute),
            Item::Attribute(attribute) => rest.attribute(attribute, 0),
        }
    }

    let (classes, rest) = (classes.finish(), rest.finish());
    if classes.is_empty() && rest.is_empty() {
        return code.src(at, "::gaud::Attrs::NONE");
    }
    code.src(at, "::gaud::Attrs");
    code.braces(at, |code| {
        code.src(at, "__gaud_write: ::core::option::Option::Some");
        code.parens(at, |code| {
            code.src(at, "&::gaud::__private::Set");
            code.parens(at, |code| {
                code.group(Delimiter::Bracket, at, |code| {
                    for expr in spreads {
                        code.parens(at, |code| code.copy(expr));
                        code.src(at, ",");
                    }
                });
                code.src(
                    at,
                    ", |__gaud_buf: &mut ::gaud::Buffer, __gaud_classes: bool, \
                     __gaud_spreads: &[::gaud::Attrs]|",
                );
                code.braces(at, |code| {
                    imports(code, &[]);
                    code.src(at, "if __gaud_classes");
                    code.braces(at, |code| code.extend(classes));
                    code.src(at, "else");
                    code.braces(at, |code| code.extend(rest));
                });
            });
        });
    });
}

/// Returns the elements of a list that has the same text as `nodes`, which is
/// a lot less code than a closure.
///
/// The list is made before it's rendered, so this only works if that can't be
/// told apart, as nothing is run to get at the values.
fn pieces(nodes: &[Node]) -> Option<Code> {
    let at = Span::call_site();
    let mut pieces = Code::default();
    let mut markup = Generator::default();
    let push_markup = |markup: &mut Generator, pieces: &mut Code| {
        if !markup.tail.is_empty() {
            let html = std::mem::take(&mut markup.tail);
            pieces.src(at, "::gaud::__private::Piece::Html");
            pieces.parens(at, |code| html.expr(code));
            pieces.src(at, ",");
        }
    };
    for node in nodes {
        match node {
            Node::Text(text) => markup.text(text),
            Node::Const(path) => markup.constant(path),
            Node::Splice(expr) => {
                let place = place(expr)?;
                push_markup(&mut markup, &mut pieces);
                let span = expr.span();
                pieces.braces(span, |code| {
                    imports(code, &[]);
                    code.src(span, "__GaudAttr");
                    code.parens(span, |code| {
                        code.src(span, "&");
                        code.parens(span, |code| code.extend(place));
                    });
                    code.src(span, ".__gaud_piece()");
                });
                pieces.src(at, ",");
            }
            _ => return None,
        }
    }
    push_markup(&mut markup, &mut pieces);
    Some(pieces)
}

/// Returns the value that the expression in `group` names, if it does nothing
/// else and so isn't anything that has to be run.
///
/// A reference to a value is taken off, as it would be a temporary that the
/// text can't hold on to.
fn place(group: &Group) -> Option<Tokens> {
    let tokens: Tokens = group.stream().into_iter().collect();
    let mut rest = &tokens[..];
    while let [first, after @ ..] = rest
        && tokens::is_punct(first, '&')
    {
        rest = after;
    }
    let is_plain =
        |group: &Group| matches!(group.delimiter(), Delimiter::Parenthesis | Delimiter::None);
    if let [TokenTree::Group(inner)] = rest
        && is_plain(inner)
    {
        return place(inner);
    }
    // What's left has to be names or numbers with a `.` or `::` in between.
    let mut after_name = false;
    for (i, token) in rest.iter().enumerate() {
        after_name = match token {
            TokenTree::Punct(punct) => match punct.as_char() {
                '.' if after_name => false,
                ':' => false,
                _ => return None,
            },
            TokenTree::Ident(name) if !after_name => {
                let runs = ["return", "break", "continue", "await"];
                if runs.contains(&&*name.to_string()) {
                    return None;
                }
                true
            }
            TokenTree::Literal(_) if !after_name => true,
            TokenTree::Group(inner) if i == 0 && is_plain(inner) => place(inner).is_some(),
            _ => return None,
        }
    }
    after_name.then(|| rest.to_vec())
}

/// Returns an expression for the constant that an `escaped!` makes.
pub fn escaped(template: &TextTemplate) -> Result<Code> {
    let at = Span::call_site();
    let mut markup = Generator::default();
    for node in &template.nodes {
        match node {
            Node::Text(text) => markup.text(text),
            Node::Const(path) => markup.constant(path),
            _ => {
                let message = "an `escaped!` is put together when it's compiled, so it can only \
                               have text and `<CONSTANT>`s in it";
                return Err(Error::new(at, message));
            }
        }
    }
    let mut code = Code::default();
    code.src(at, "::gaud::__private::escaped");
    code.parens(at, |code| markup.tail.expr(code));
    Ok(code)
}

/// The template of a component, as statements that render it into
/// `__gaud_buf`.
pub struct Rendered {
    /// What renders it, or only what's in front of its block if it's split.
    pub code: Code,
    /// What pushes the markup after the block.
    pub after: Option<Code>,
    /// Whether the code uses the scope that the template was given.
    pub uses_scope: bool,
}

/// Returns the code of a component's template.
///
/// It's split at the splice of `block` if there is one, unless that's inside
/// of any control flow, or there's anything dynamic after it.
pub fn render(fragment: &Fragment, block: Option<&str>) -> Result<Rendered> {
    let mut generator = Generator {
        split_at: block,
        ..Generator::default()
    };
    generator.nodes(&fragment.nodes, Context::Node);
    let mut after = None;
    let mut code = match generator.before.take() {
        Some(before) if generator.code.is_empty() => {
            after = Some(generator.finish());
            before
        }
        Some(_) => return render(fragment, None),
        None if !generator.code.is_empty() && fragment.scope.is_none() => {
            return Err(no_scope());
        }
        None => generator.finish(),
    };
    let uses_scope = first_call(&fragment.nodes).is_some();
    if let Some(scope) = &fragment.scope
        && uses_scope
    {
        let inner = std::mem::take(&mut code);
        with_context(&mut code, scope, inner);
    }
    Ok(Rendered {
        code,
        after,
        uses_scope,
    })
}

fn no_scope() -> Error {
    let message = "a template with dynamic parts needs a scope to keep \
                   what it captures, as in `html!(cx, ..)`";
    Error::new(Span::call_site(), message)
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

/// Adds the import of what the code for a template uses. Naming `used` next
/// to that makes it count as used where the user imported it.
pub fn imports(code: &mut Code, used: &[TokenTree]) {
    let at = Span::call_site();
    code.src(at, "#[allow(unused_imports)] use");
    if used.is_empty() {
        code.src(at, "::gaud::__private::via::*;");
        return;
    }
    code.braces(at, |code| {
        code.copy(used);
        code.src(at, "as _, ::gaud::__private::via::*");
    });
    code.src(at, ";");
}

/// How the value of a splice is handed to the code that renders it.
#[derive(Clone, Copy, PartialEq)]
enum Pass {
    /// By reference, so that a variable can still be used afterwards.
    Borrowed,
    /// By value, which lets an `Html` be rendered and dropped in one call.
    Owned,
}

impl Pass {
    /// A call is the one kind of expression that we know makes a new value,
    /// which nothing else can use after it's rendered.
    fn of(expr: &[TokenTree]) -> Pass {
        let [before @ .., last] = expr else {
            return Pass::Borrowed;
        };
        if !tokens::is_group(last, Delimiter::Parenthesis) || before.is_empty() {
            return Pass::Borrowed;
        }
        // Anything but names, `.`, `::`, `?` and what's in a `::<..>` may be
        // an operator, and then the call is only a part of the expression.
        let mut depth = 0;
        let mut previous = ' ';
        for token in before {
            let current = match token {
                TokenTree::Punct(punct) => punct.as_char(),
                TokenTree::Ident(_) if previous == 'a' && depth == 0 => return Pass::Borrowed,
                TokenTree::Ident(_) => 'a',
                TokenTree::Group(_) => '(',
                TokenTree::Literal(_) => '0',
            };
            match current {
                '<' if depth > 0 || previous == ':' || previous == ' ' => depth += 1,
                '>' if depth > 0 && previous != '-' => depth -= 1,
                '.' if previous == '.' => return Pass::Borrowed,
                'a' | '(' | '0' | '.' | ':' | '?' => {}
                // This is a macro, as in `format!(..).len()`.
                '!' if previous == 'a' => {}
                _ if depth > 0 => {}
                _ => return Pass::Borrowed,
            }
            previous = current;
        }
        if matches!(previous, 'a' | '(' | '>' | '?') {
            Pass::Owned
        } else {
            Pass::Borrowed
        }
    }
}

/// Markup that's known when the template is compiled.
#[derive(Default)]
struct Markup(Vec<Piece>);

enum Piece {
    Html(String),
    /// An `Escaped` constant.
    Const(Tokens),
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

    /// Adds an expression for the markup as a `&'static str`.
    fn expr(&self, code: &mut Code) {
        let at = Span::call_site();
        match &*self.0 {
            [] => return code.str(""),
            [Piece::Html(html)] => return code.str(html),
            _ => {}
        }
        // The constants are only known to the compiler, so the pieces are
        // joined by functions that it runs.
        let parts = |code: &mut Code| {
            code.src(at, "&");
            code.group(Delimiter::Bracket, at, |code| {
                for piece in &self.0 {
                    match piece {
                        Piece::Html(html) => code.str(html),
                        Piece::Const(path) => {
                            let span = path[0].span();
                            code.src(span, "::gaud::__private::escaped_str");
                            code.parens(span, |code| code.copy(path));
                        }
                    }
                    code.src(at, ",");
                }
            });
        };
        // Every constant item costs the compiler some time, so this makes
        // do with one and the length of its type.
        code.braces(at, |code| {
            code.src(at, "const __GAUD_JOINED:");
            code.group(Delimiter::Bracket, at, |code| {
                code.src(at, "u8; ::gaud::__private::joined_len");
                code.parens(at, parts);
            });
            code.src(at, "= ::gaud::__private::join");
            code.parens(at, parts);
            code.src(at, "; ::gaud::__private::joined_str(&__GAUD_JOINED)");
        });
    }
}

/// Collects the statements that render a list of nodes.
///
/// Static HTML piles up in `tail` and is only turned into a push when code
/// has to go after it, so that neighbouring pieces end up in one literal.
#[derive(Default)]
struct Generator<'a> {
    code: Code,
    tail: Markup,
    /// The parameter for the block of a component, whose splice is where the
    /// template is split.
    split_at: Option<&'a str>,
    /// The code from before that splice, once it was reached.
    before: Option<Code>,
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

    /// Adds a `{ }` with the statements that render `nodes`.
    fn block(&mut self, nodes: &Block, context: Context) {
        let mut generator = self.nested();
        generator.nodes(&nodes.0, context);
        self.braces(generator);
    }

    /// Adds a `{ }` with what `generator` made.
    fn braces(&mut self, generator: Generator) {
        let inner = generator.finish();
        self.code
            .braces(Span::call_site(), |code| code.extend(inner));
    }

    fn src(&mut self, src: &str) {
        self.code.src(Span::call_site(), src);
    }

    /// Whether the markup in front of a splice of `expr` can be pushed by
    /// the call that renders it.
    ///
    /// That call is made after `expr` is evaluated. If `expr` leaves the
    /// function, as `(text.parse::<u32>()?)` can in an `html_to!`, the
    /// markup has to be in the buffer by then like the rest before it.
    fn fuses(&self, expr: &Group) -> bool {
        !self.can_leave || !leaves(expr)
    }

    fn html(&mut self, html: &str) {
        self.tail.push_str(html);
    }

    fn text(&mut self, text: &str) {
        let bytes = text.as_bytes();
        let (mut start, mut at) = (0, 0);
        while at < bytes.len() {
            let escape = match bytes[at] {
                b'&' => "&amp;",
                b'<' => "&lt;",
                b'>' => "&gt;",
                b'"' => "&quot;",
                _ => "",
            };
            if !escape.is_empty() {
                self.html(&text[start..at]);
                self.html(escape);
                start = at + 1;
            }
            at += 1;
        }
        self.html(&text[start..]);
    }

    fn constant(&mut self, path: &[TokenTree]) {
        self.tail.0.push(Piece::Const(path.to_vec()));
    }

    fn flush(&mut self) {
        if self.tail.is_empty() {
            return;
        }
        let at = Span::call_site();
        let html = std::mem::take(&mut self.tail);
        // The buffer has a function for each range of lengths, which is
        // faster than the one that takes any. Up to four bytes are passed
        // as a number, which is the least code.
        let len = match &*html.0 {
            [Piece::Html(html)] => html.len(),
            _ => 0,
        };
        if let (1..=4, [Piece::Html(html)]) = (len, &*html.0) {
            let mut word = [0; 4];
            word[..len].copy_from_slice(html.as_bytes());
            self.src(&format!("__gaud_buf.__gaud_push_{len}"));
            self.code.parens(at, |code| {
                code.push(Literal::u32_unsuffixed(u32::from_le_bytes(word)));
            });
        } else {
            self.src(match len {
                5..=8 => "__gaud_buf.__gaud_push_8",
                9..=16 => "__gaud_buf.__gaud_push_16",
                17..=32 => "__gaud_buf.__gaud_push_32",
                33..=64 => "__gaud_buf.__gaud_push_64",
                65..=128 => "__gaud_buf.__gaud_push_128",
                _ => "__gaud_buf.push_unescaped",
            });
            self.code.parens(at, |code| html.expr(code));
        }
        self.src(";");
    }

    fn finish(mut self) -> Code {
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
            Node::Splice(expr) => {
                let tokens: Tokens = expr.stream().into_iter().collect();
                if let Some(name) = self.split_at
                    && let [token] = &*tokens
                    && tokens::is_ident(token, name)
                {
                    self.flush();
                    self.before = Some(std::mem::take(&mut self.code));
                    return;
                }
                self.splice(expr, context, Pass::of(&tokens));
            }
            Node::Block(block) => self.scoped(block, context),
            Node::Element(element) => self.element(element),
            Node::Call(call) => self.call(call),
            Node::If(conditional) => {
                self.flush();
                self.if_(conditional, context);
            }
            Node::For(For { pat, iter, body }) => {
                self.flush();
                self.src("for");
                self.code.copy(pat);
                self.src("in");
                self.code.copy(iter);
                self.block(body, context);
            }
            Node::While(While { cond, body }) => {
                self.flush();
                self.src("while");
                self.code.copy(cond);
                self.block(body, context);
            }
            Node::Match(Match { scrutinee, arms }) => {
                self.flush();
                self.src("match");
                self.code.copy(scrutinee);
                let mut inner = self.nested();
                for Arm { pat, body } in arms {
                    inner.code.copy(pat);
                    inner.src("=>");
                    inner.block(body, context);
                }
                self.braces(inner);
            }
            Node::Let(binding) => {
                self.flush();
                self.code.copy(binding);
            }
        }
    }

    /// Generates the nodes of a `{ }`, in a scope of their own if there's an
    /// `@let` among them that would otherwise leak into what comes after.
    fn scoped(&mut self, nodes: &Block, context: Context) {
        if nodes.0.iter().any(|node| matches!(node, Node::Let(_))) {
            self.flush();
            self.block(nodes, context);
        } else {
            self.nodes(&nodes.0, context);
        }
    }

    /// Generates code that renders the value of `expr`, which is in
    /// parentheses.
    ///
    /// The code gets the span of that, so that a type that can't be rendered
    /// is reported there and not on the whole macro. The markup in front of
    /// the splice is pushed by the call that renders it if it can be, which
    /// saves the call to push it.
    fn splice(&mut self, expr: &Group, context: Context, pass: Pass) {
        if !self.fuses(expr) {
            self.flush();
        }
        let span = expr.span();
        let mut value = expr.clone();
        if pass == Pass::Borrowed {
            let mut code = Code::default();
            code.src(span, "&");
            code.push(value);
            value = Group::new(Delimiter::Parenthesis, code.stream());
            value.set_span(span);
        }
        self.render(span, context, value);
    }

    /// Generates code that renders `value`, which is in parentheses.
    fn render(&mut self, span: Span, context: Context, value: Group) {
        // Markup this short is a number to push, which is no more code
        // than passing it along with the value would be.
        if let [Piece::Html(html)] = &*self.tail.0
            && html.len() <= 4
        {
            self.flush();
        }
        let html = std::mem::take(&mut self.tail);
        let (wrapper, method) = match (context, html.is_empty()) {
            (Context::Node, true) => ("__GaudNode", ".__gaud_node"),
            (Context::Node, false) => ("__GaudNode", ".__gaud_node_after"),
            (Context::Attribute, true) => ("__GaudAttr", ".__gaud_attr"),
            (Context::Attribute, false) => ("__GaudAttr", ".__gaud_attr_after"),
        };
        self.code.src(span, wrapper);
        self.code.push(value);
        self.code.src(span, method);
        // The buffer is named where the macro was called. If the splice came
        // through a `macro_rules!`, there's no such variable at its own span.
        let at = Span::call_site();
        self.code.parens(at, |code| {
            code.src(at, "__gaud_buf");
            if !html.is_empty() {
                code.src(at, ",");
                html.expr(code);
            }
        });
        self.code.src(span, ";");
    }

    fn value(&mut self, value: &Value) {
        match value {
            Value::Static(text) => self.text(text),
            Value::Const(path) => self.constant(path),
            Value::Choice(choice) => self.node(choice, Context::Attribute),
            Value::Dynamic(expr) => {
                let tokens: Tokens = expr.stream().into_iter().collect();
                self.splice(expr, Context::Attribute, Pass::of(&tokens));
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
        self.flush();
        let (span, at) = (call.span, Span::call_site());
        // A call with attributes goes to functions of its own, which only a
        // component that takes an `Attrs` has.
        let (mut what, with_block) = match call.attributes {
            Some(_) => ("attrs_component", "attrs_takes_a_block"),
            None => ("component", "takes_a_block"),
        };
        let mut last = Code::default();
        if let Some(children) = &call.children {
            let mut block = self.nested();
            block.nodes(&children.0, Context::Node);
            if block.code.is_empty() {
                last.src(span, "::gaud::__private::FromBlock::from_block");
                last.parens(span, |code| {
                    code.src(span, "&");
                    static_expr(code, &block.tail);
                });
            } else {
                what = with_block;
                last.src(at, "|__gaud_buf|");
                last.braces(at, |code| code.extend(block.finish()));
            }
            last.src(at, ",");
        }
        self.code.copy(&call.path);
        self.code.push(hidden(what, &call.name));
        self.code.parens(span, |code| {
            code.src(at, "__gaud_hand(__gaud_cx),");
            if let Some(attributes) = &call.attributes {
                attrs_expr(code, attributes);
                code.src(at, ",");
            }
            code.copy(&call.args);
            code.extend(last);
            code.src(at, "__gaud_buf");
        });
        self.src(";");
    }

    fn element(&mut self, element: &Element) {
        let (name, attributes) = (&element.name, &element.attributes);

        // Each `..attrs` is looked at twice, for its classes and for the
        // rest, so its expression is evaluated up front.
        let mut spreads = 0;
        for expr in attributes.spreads() {
            self.flush();
            self.src(&format!("let __gaud_spread{spreads}: ::gaud::Attrs ="));
            // These parentheses are ours, so that the compiler doesn't call
            // the ones the user wrote unnecessary.
            self.code.parens(Span::call_site(), |code| code.copy(expr));
            self.src(";");
            spreads += 1;
        }

        // Most calls of a component hand it no attributes. A tag with
        // nothing else dynamic in it is then written in one piece, the way
        // it would be without the `..attrs`. One with splices of its own
        // would have those compiled twice, which isn't worth it.
        let plain = (spreads > 0).then(|| {
            let mut plain = self.nested();
            plain.open(element, 0);
            plain
        });
        match plain {
            Some(plain) if plain.code.is_empty() => {
                self.src("if");
                for i in 0..spreads {
                    let and = if i > 0 { "&&" } else { "" };
                    self.src(&format!("{and} __gaud_spread{i}.__gaud_is_none()"));
                }
                self.braces(plain);
                self.src("else");
                let mut spread = self.nested();
                spread.open(element, spreads);
                self.braces(spread);
            }
            _ => self.open(element, spreads),
        }

        if let Some(children) = &element.children {
            self.scoped(children, Context::Node);
            self.html("</");
            self.html(name);
            self.html(">");
        }
    }

    /// Generates the start tag of `element`, with the first
    /// `spreads` of its `..attrs` and as if it didn't have the others.
    fn open(&mut self, element: &Element, spreads: usize) {
        let (name, attributes) = (&element.name, &element.attributes);
        let at = Span::call_site();
        self.html("<");
        self.html(name);

        let has_class = attributes.named().any(|a| a.name == "class");
        if !attributes.classes.is_empty() {
            self.html(" class=\"");
            for (i, class) in attributes.classes.iter().enumerate() {
                self.conditional(class.toggle.as_ref(), |g| {
                    if i > 0 {
                        g.html(" ");
                    }
                    g.value(&class.value);
                });
            }
            self.spread_classes(spreads);
            self.html("\"");
        } else if spreads > 0 && !has_class {
            // Whether there's a `class` at all is up to what's spread.
            self.flush();
            self.src("::gaud::__private::spread_class");
            self.code.parens(at, |code| {
                code.src(at, "__gaud_buf, &");
                code.group(Delimiter::Bracket, at, |code| {
                    for i in 0..spreads {
                        code.src(at, &format!("__gaud_spread{i},"));
                    }
                });
            });
            self.src(";");
        }

        if let Some(id) = &attributes.id {
            self.html(" id=\"");
            self.value(id);
            self.html("\"");
        }

        let mut spread = 0;
        for item in &attributes.list {
            match item {
                Item::Spread(_) if spread < spreads => {
                    self.flush();
                    self.src(&format!("__gaud_spread{spread}.__gaud_rest(__gaud_buf);"));
                    spread += 1;
                }
                Item::Spread(_) => {}
                Item::Attribute(attribute) if attribute.name == "class" => {
                    self.attribute(attribute, spreads);
                }
                Item::Attribute(attribute) => self.attribute(attribute, 0),
            }
        }
        self.html(">");
    }

    /// Adds the classes of the first `spreads` of the `..attrs` of an element,
    /// to the ones it has itself.
    fn spread_classes(&mut self, spreads: usize) {
        for i in 0..spreads {
            self.flush();
            self.src(&format!("__gaud_spread{i}.__gaud_classes(__gaud_buf);"));
        }
    }

    /// Generates the value of a `class` attribute as one more class of an
    /// `Attrs`, which has a space in front of it like all of them do.
    fn class(&mut self, attribute: &Attribute) {
        if let AttributeKind::Optional(option) = &attribute.kind {
            return self.optional(option, " ", "");
        }
        self.conditional(attribute.toggle(), |g| {
            g.html(" ");
            g.content(attribute);
        });
    }

    /// Generates what's between the quotes of an attribute with a value.
    fn content(&mut self, attribute: &Attribute) {
        match &attribute.kind {
            AttributeKind::Value(value, _) => self.value(value),
            AttributeKind::Concat(parts, _) => self.scoped(parts, Context::Attribute),
            AttributeKind::Empty | AttributeKind::Toggle(_) | AttributeKind::Optional(_) => {}
        }
    }

    /// Generates the value of an `Option` with `open` and `close` around it,
    /// or nothing for a `None`.
    fn optional(&mut self, option: &Group, open: &str, close: &str) {
        let mut inner = self.nested();
        inner.html(open);
        let mut value = Code::default();
        value.src(Span::call_site(), "&__gaud_value");
        let value = Group::new(Delimiter::Parenthesis, value.stream());
        inner.render(option.span(), Context::Attribute, value);
        inner.html(close);
        self.flush();
        self.src("if let ::core::option::Option::Some(__gaud_value) =");
        self.parenthesized(option);
        self.braces(inner);
    }

    /// Generates an attribute. A `class` gets the classes of the first
    /// `spreads` of the element's `..attrs` added to it.
    fn attribute(&mut self, attribute: &Attribute, spreads: usize) {
        let mut open = String::from(" ");
        open.push_str(&attribute.name);

        match &attribute.kind {
            AttributeKind::Empty => return self.html(&open),
            AttributeKind::Toggle(condition) => {
                return self.conditional(Some(condition), |g| g.html(&open));
            }
            _ => open.push_str("=\""),
        }
        let is_optional = matches!(attribute.kind, AttributeKind::Optional(_));
        if spreads > 0 && (is_optional || attribute.toggle().is_some()) {
            // Whether there's a `class` is up to both this one and what's
            // spread, so it's taken back if neither had a class.
            self.flush();
            self.src("let __gaud_class = ::gaud::__private::open_class(__gaud_buf);");
            self.class(attribute);
            self.spread_classes(spreads);
            self.flush();
            self.src("::gaud::__private::close_class(__gaud_buf, __gaud_class);");
            return;
        }
        if let AttributeKind::Optional(option) = &attribute.kind {
            return self.optional(option, &open, "\"");
        }
        self.conditional(attribute.toggle(), |g| {
            g.html(&open);
            g.content(attribute);
            g.spread_classes(spreads);
            g.html("\"");
        });
    }

    /// Runs `f` to generate code that only runs if `condition` holds, or
    /// always when there's none.
    fn conditional(&mut self, condition: Option<&Group>, f: impl FnOnce(&mut Generator<'a>)) {
        let Some(condition) = condition else {
            return f(self);
        };
        let mut inner = self.nested();
        f(&mut inner);
        self.flush();
        self.src("if");
        self.parenthesized(condition);
        self.braces(inner);
    }

    /// Adds the expression in `group` in parentheses, so that all of it stays
    /// together.
    fn parenthesized(&mut self, group: &Group) {
        self.code
            .push(Group::new(Delimiter::Parenthesis, group.stream()));
    }

    fn if_(&mut self, conditional: &If, context: Context) {
        self.src("if");
        self.code.copy(&conditional.cond);
        self.block(&conditional.then, context);
        match &conditional.otherwise {
            None => {}
            Some(Else::If(next)) => {
                self.src("else");
                self.if_(next, context);
            }
            Some(Else::Block(body)) => {
                self.src("else");
                self.block(body, context);
            }
        }
    }
}

/// Returns the name of one of the functions that `#[component]` adds next to
/// `component`.
pub fn hidden(what: &str, component: &Ident) -> Ident {
    let name = component.to_string();
    let name = name.strip_prefix("r#").unwrap_or(&name);
    Ident::new(&format!("__gaud_{what}_{name}"), component.span())
}

/// Whether evaluating what's in `group` can leave the function it's in. A
/// macro counts as we can't see what it expands to.
fn leaves(group: &Group) -> bool {
    let mut input = Input::of(group);
    let mut after_name = false;
    while let Some(token) = input.next() {
        let mut is_name = false;
        match &token {
            TokenTree::Group(group) if leaves(group) => return true,
            TokenTree::Punct(punct) => match punct.as_char() {
                '?' => return true,
                '!' if after_name && matches!(input.rest().first(), Some(TokenTree::Group(_))) => {
                    return true;
                }
                _ => {}
            },
            TokenTree::Ident(name) => {
                is_name = true;
                let leaves = ["return", "break", "continue", "await", "yield"];
                if leaves.contains(&&*name.to_string()) {
                    return true;
                }
            }
            _ => {}
        }
        after_name = is_name;
    }
    false
}
