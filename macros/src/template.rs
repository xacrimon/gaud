use crate::cursor::Cursor;
use crate::elements::{self, Kind};
use crate::generate::{Context, Generator, group, tokens};
use crate::{Error, Result, literal};
use proc_macro::{Delimiter, Group, Punct, Spacing, Span, TokenStream, TokenTree};

pub fn expand(input: TokenStream) -> Result<TokenStream> {
    let end = input.clone().into_iter().last();
    let end = end.map_or(Span::call_site(), |token| token.span());
    let mut cursor = Cursor::new(input, end);
    let mut generator = Generator::default();
    nodes(&mut cursor, &mut generator, Context::Node)?;
    Ok(generator.into_owned())
}

fn nodes(c: &mut Cursor, g: &mut Generator, context: Context) -> Result<()> {
    while !c.is_empty() {
        node(c, g, context)?;
    }
    Ok(())
}

fn node(c: &mut Cursor, g: &mut Generator, context: Context) -> Result<()> {
    let span = c.span();
    let in_node = context == Context::Node;

    match c.peek().cloned() {
        Some(TokenTree::Literal(text)) => {
            g.text(&literal::string(&text)?);
            c.next();
        }
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis => {
            g.splice(TokenTree::Group(group), context);
            c.next();
        }
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
            body(&group, g, context)?;
            c.next();
        }
        Some(TokenTree::Punct(p)) if p.as_char() == '@' => {
            c.next();
            control(c, g, context)?;
        }
        Some(TokenTree::Punct(p)) if p.as_char() == '!' && in_node => {
            c.next();
            if !c.at_ident(0, "DOCTYPE") {
                return Err(Error::new(c.span(), "expected `DOCTYPE` after `!`"));
            }
            c.next();
            g.html("<!DOCTYPE html>");
        }
        Some(TokenTree::Ident(_)) if in_node => element(c, g)?,
        Some(TokenTree::Punct(p)) if matches!(p.as_char(), '.' | '#') && in_node => element(c, g)?,
        _ if in_node => {
            let message = "expected an element, a string literal, `(..)`, `{..}` or `@`";
            return Err(Error::new(span, message));
        }
        _ => {
            let message = "expected a string literal, `(..)`, `{..}` or `@` in an attribute value";
            return Err(Error::new(span, message));
        }
    }

    Ok(())
}

/// Generates the contents of a `{ }` group, in its own scope if it has an
/// `@let` that would otherwise leak into what comes after the group.
fn body(group: &Group, g: &mut Generator, context: Context) -> Result<()> {
    let mut inner = Cursor::of(group);
    if inner.declares_let() {
        g.block(|g| nodes(&mut inner, g, context))
    } else {
        nodes(&mut inner, g, context)
    }
}

fn braces(c: &mut Cursor, g: &mut Generator, context: Context) -> Result<()> {
    let Some(group) = c.group(Delimiter::Brace) else {
        return Err(Error::new(c.span(), "expected `{`"));
    };
    g.block(|g| nodes(&mut Cursor::of(&group), g, context))
}

/// Passes tokens through as code up to the next `{ }`, which is how far the
/// condition of an `if` or the like reaches.
fn head(c: &mut Cursor, g: &mut Generator) -> Result<()> {
    let mut code = Vec::new();
    while !c.at_group(Delimiter::Brace) {
        match c.next() {
            Some(token) => code.push(token),
            None => return Err(Error::new(c.span(), "expected `{`")),
        }
    }
    g.code(code);
    Ok(())
}

fn control(c: &mut Cursor, g: &mut Generator, context: Context) -> Result<()> {
    let span = c.span();
    let keyword = match c.peek() {
        Some(TokenTree::Ident(ident)) => ident.to_string(),
        _ => String::new(),
    };

    match keyword.as_str() {
        "if" => loop {
            head(c, g)?;
            braces(c, g, context)?;
            if !(c.at_punct(0, '@') && c.at_ident(1, "else")) {
                return Ok(());
            }
            c.next();
            g.code(c.next());
            if !c.at_ident(0, "if") {
                return braces(c, g, context);
            }
        },
        "for" | "while" => {
            head(c, g)?;
            braces(c, g, context)
        }
        "match" => {
            head(c, g)?;
            let Some(arms) = c.group(Delimiter::Brace) else {
                unreachable!("`head` stops at a brace group")
            };
            let mut arms = Cursor::of(&arms);
            g.block(|g| {
                while !arms.is_empty() {
                    match_arm(&mut arms, g, context)?;
                }
                Ok(())
            })
        }
        "let" => {
            let mut code = Vec::new();
            loop {
                let end = c.at_punct(0, ';');
                match c.next() {
                    Some(token) => code.push(token),
                    None => return Err(Error::new(c.span(), "expected `;` after `@let`")),
                }
                if end {
                    g.code(code);
                    return Ok(());
                }
            }
        }
        "else" => Err(Error::new(
            span,
            "`@else` has to come right after an `@if` block",
        )),
        "" => {
            let message = "expected `if`, `for`, `while`, `match`, `let` or a call after `@`";
            Err(Error::new(span, message))
        }
        _ if context == Context::Node => call(c, g),
        _ => Err(Error::new(
            span,
            "an attribute value can't contain a component",
        )),
    }
}

fn match_arm(arms: &mut Cursor, g: &mut Generator, context: Context) -> Result<()> {
    let mut pattern = Vec::new();
    loop {
        let arrow = matches!(
            arms.peek(),
            Some(TokenTree::Punct(p)) if p.as_char() == '=' && p.spacing() == Spacing::Joint
        ) && arms.at_punct(1, '>');

        match arms.next() {
            Some(token) => pattern.push(token),
            None => return Err(Error::new(arms.span(), "expected `=>`")),
        }
        if arrow {
            pattern.extend(arms.next());
            break;
        }
    }
    g.code(pattern);

    if arms.at_group(Delimiter::Brace) {
        braces(arms, g, context)?;
    } else {
        g.block(|g| node(arms, g, context))?;
    }
    if arms.at_punct(0, ',') {
        arms.next();
    }
    Ok(())
}

/// Generates `@callee(args) { children }`, which calls `callee` with the
/// children as one more argument after `args`.
fn call(c: &mut Cursor, g: &mut Generator) -> Result<()> {
    let mut callee = TokenStream::new();
    let arguments = loop {
        if let Some(arguments) = c.group(Delimiter::Parenthesis) {
            break arguments;
        }
        let span = c.span();
        match c.next() {
            Some(token @ (TokenTree::Ident(_) | TokenTree::Punct(_))) => callee.extend([token]),
            _ => {
                return Err(Error::new(
                    span,
                    "expected `(` with the arguments of the call",
                ));
            }
        }
    };

    let Some(children) = c.group(Delimiter::Brace) else {
        let message = "expected `{` with the children, a call without any is written `(f(..))`";
        return Err(Error::new(c.span(), message));
    };
    let mut inner = Generator::default();
    nodes(&mut Cursor::of(&children), &mut inner, Context::Node)?;

    let mut stream = arguments.stream();
    let last = arguments.stream().into_iter().last();
    if last.is_some_and(|t| !matches!(t, TokenTree::Punct(p) if p.as_char() == ',')) {
        stream.extend(tokens(","));
    }
    stream.extend(inner.into_borrowed());

    let mut with_children = Group::new(Delimiter::Parenthesis, stream);
    with_children.set_span(arguments.span());
    callee.extend([TokenTree::Group(with_children)]);
    g.splice(group(Delimiter::Parenthesis, callee), Context::Node);
    Ok(())
}

enum Value {
    Static(String),
    Dynamic(TokenTree),
}

impl Value {
    fn generate(self, g: &mut Generator) {
        match self {
            Value::Static(text) => g.text(&text),
            Value::Dynamic(expr) => g.splice(expr, Context::Attribute),
        }
    }
}

struct Attribute {
    name: String,
    kind: AttributeKind,
}

enum AttributeKind {
    Empty,
    Toggle(Group),
    Value(Value),
    Concat(Group),
    Optional(Group),
}

fn element(c: &mut Cursor, g: &mut Generator) -> Result<()> {
    let span = c.span();
    let name = match c.peek() {
        Some(TokenTree::Ident(_)) => name(c, &[], &['-'], "expected an element name")?,
        _ => "div".to_owned(),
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
    let children = loop {
        let span = c.span();
        match c.peek() {
            Some(TokenTree::Punct(p)) if p.as_char() == '.' => {
                c.next();
                classes.push((shorthand(c)?, c.group(Delimiter::Bracket)));
            }
            Some(TokenTree::Punct(p)) if p.as_char() == '#' => {
                c.next();
                if id.replace(shorthand(c)?).is_some() {
                    return Err(Error::new(span, "an element can only have one id"));
                }
            }
            Some(TokenTree::Punct(p)) if p.as_char() == ';' => {
                c.next();
                break None;
            }
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
                break c.group(Delimiter::Brace);
            }
            Some(_) => {
                let attribute = attribute(c)?;
                let shorthand = match attribute.name.as_str() {
                    "class" => !classes.is_empty(),
                    "id" => id.is_some(),
                    _ => false,
                };
                if shorthand {
                    let message = format!("`{}` is already set by the shorthand", attribute.name);
                    return Err(Error::new(span, message));
                }
                attributes.push(attribute);
            }
            None => return Err(Error::new(span, "expected `{` or `;` to end the element")),
        }
    };

    match (&children, void) {
        (Some(_), true) => {
            let message =
                format!("`{name}` is a void element and can't have children, write `{name};`");
            return Err(Error::new(span, message));
        }
        (None, false) => {
            let message =
                format!("`{name}` isn't a void element, write `{name} {{}}` if it's empty");
            return Err(Error::new(span, message));
        }
        _ => {}
    }

    g.html("<");
    g.html(&name);

    if !classes.is_empty() {
        g.html(" class=\"");
        for (i, (value, toggle)) in classes.into_iter().enumerate() {
            let class = |g: &mut Generator| {
                if i > 0 {
                    g.html(" ");
                }
                value.generate(g);
                Ok(())
            };
            match toggle {
                Some(toggle) => {
                    condition(g, "if", &toggle);
                    g.block(class)?;
                }
                None => class(g)?,
            }
        }
        g.html("\"");
    }

    if let Some(id) = id {
        g.html(" id=\"");
        id.generate(g);
        g.html("\"");
    }

    for attribute in attributes {
        let open = format!(" {}=\"", attribute.name);
        match attribute.kind {
            AttributeKind::Empty => {
                g.html(" ");
                g.html(&attribute.name);
            }
            AttributeKind::Toggle(toggle) => {
                condition(g, "if", &toggle);
                g.block(|g| {
                    g.html(" ");
                    g.html(&attribute.name);
                    Ok(())
                })?;
            }
            AttributeKind::Value(value) => {
                g.html(&open);
                value.generate(g);
                g.html("\"");
            }
            AttributeKind::Concat(parts) => {
                g.html(&open);
                body(&parts, g, Context::Attribute)?;
                g.html("\"");
            }
            AttributeKind::Optional(option) => {
                condition(
                    g,
                    "if let ::core::option::Option::Some(__gaud_value) =",
                    &option,
                );
                g.block(|g| {
                    g.html(&open);
                    g.splice(
                        tokens("__gaud_value").into_iter().next().unwrap(),
                        Context::Attribute,
                    );
                    g.html("\"");
                    Ok(())
                })?;
            }
        }
    }

    g.html(">");
    if let Some(children) = children {
        body(&children, g, Context::Node)?;
        g.html("</");
        g.html(&name);
        g.html(">");
    }
    Ok(())
}

/// Generates `keyword` followed by the expression in a `[..]` group.
fn condition(g: &mut Generator, keyword: &str, expr: &Group) {
    g.code(tokens(keyword));
    g.code([group(Delimiter::None, expr.stream())]);
}

/// Parses what comes after the `.` or `#` of a class or id shorthand.
fn shorthand(c: &mut Cursor) -> Result<Value> {
    match c.peek() {
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis => {
            Ok(Value::Dynamic(c.next().unwrap()))
        }
        Some(TokenTree::Literal(text)) if text.to_string().starts_with(['"', 'r']) => {
            let text = literal::string(text)?;
            c.next();
            Ok(Value::Static(text))
        }
        _ => {
            let expected = "expected a name, a string literal or `(..)`";
            name(c, &['-'], &['-'], expected).map(Value::Static)
        }
    }
}

fn attribute(c: &mut Cursor) -> Result<Attribute> {
    let span = c.span();
    let name = match c.peek() {
        Some(TokenTree::Literal(text)) if text.to_string().starts_with(['"', 'r']) => {
            let name = literal::string(text)?;
            let invalid = |c: char| c.is_whitespace() || c.is_control() || "\"'>/=".contains(c);
            if name.is_empty() || name.contains(invalid) {
                return Err(Error::new(span, "this isn't a valid attribute name"));
            }
            c.next();
            name
        }
        _ => name(
            c,
            &['@', ':'],
            &['-', ':'],
            "expected an attribute, `{` or `;`",
        )?,
    };

    let kind = if c.at_punct(0, '=') {
        c.next();
        let span = c.span();
        match c.next() {
            Some(TokenTree::Literal(text)) => {
                AttributeKind::Value(Value::Static(literal::text(&text)?))
            }
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis => {
                AttributeKind::Value(Value::Dynamic(TokenTree::Group(group)))
            }
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => {
                AttributeKind::Concat(group)
            }
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Bracket => {
                AttributeKind::Optional(group)
            }
            _ => {
                let message = "expected a string literal, `(..)`, `{..}` or `[..]` as the value";
                return Err(Error::new(span, message));
            }
        }
    } else if let Some(toggle) = c.group(Delimiter::Bracket) {
        AttributeKind::Toggle(toggle)
    } else {
        AttributeKind::Empty
    };

    Ok(Attribute { name, kind })
}

/// Parses a name made of identifiers and numbers with `joiners` in between,
/// such as `data-id` or `hx-on:click`. It may start with any of `lead`.
///
/// Whitespace isn't visible to us, so `a - b` is the same name as `a-b`.
fn name(c: &mut Cursor, lead: &[char], joiners: &[char], expected: &str) -> Result<String> {
    let span = c.span();
    let mut name = String::new();

    while let Some(TokenTree::Punct(p)) = c.peek()
        && lead.contains(&p.as_char())
    {
        name.push(p.as_char());
        c.next();
    }

    loop {
        let Some(part) = c.peek().and_then(atom) else {
            return Err(Error::new(span, expected));
        };
        // In `.w-4.-mt-2` the lexer reads `4.` as a float, so we have to give
        // the dot back for the next class to be seen.
        if let Some(number) = part.strip_suffix('.') {
            name.push_str(number);
            let mut dot = Punct::new('.', Spacing::Alone);
            dot.set_span(c.span());
            c.replace(dot.into());
            return Ok(name);
        }
        name.push_str(&part);
        c.next();

        let mut n = 0;
        while matches!(c.peek_at(n), Some(TokenTree::Punct(p)) if joiners.contains(&p.as_char())) {
            n += 1;
        }
        if n == 0 || c.peek_at(n).and_then(atom).is_none() {
            return Ok(name);
        }
        for _ in 0..n {
            if let Some(TokenTree::Punct(p)) = c.next() {
                name.push(p.as_char());
            }
        }
    }
}

fn atom(token: &TokenTree) -> Option<String> {
    match token {
        TokenTree::Ident(ident) => {
            let ident = ident.to_string();
            Some(ident.strip_prefix("r#").map(str::to_owned).unwrap_or(ident))
        }
        TokenTree::Literal(number) => {
            let number = number.to_string();
            number
                .starts_with(|c: char| c.is_ascii_digit())
                .then_some(number)
        }
        _ => None,
    }
}
