use crate::elements::{self, Kind};
use crate::tokens::{self, Error, Input, Result, Tokens};
use proc_macro::{Delimiter, Group, Ident, Punct, Spacing, Span, TokenTree};

/// Where a node is, which decides what's allowed there and how splices are
/// rendered.
#[derive(Clone, Copy, PartialEq)]
pub enum Context {
    Node,
    Attribute,
}

/// The input of `html!`, a template with the scope that keeps its captures
/// in front. A template without dynamic parts doesn't need one.
pub struct Fragment {
    pub scope: Option<Tokens>,
    pub nodes: Vec<Node>,
}

/// The input of `html_to!`, a buffer followed by a template.
pub struct Write {
    pub buffer: Tokens,
    pub nodes: Vec<Node>,
}

pub enum Node {
    /// `"text"`
    Text(String),
    /// `(expr)`
    Splice(Group),
    /// `<CONSTANT>`
    Const(Tokens),
    /// `{ .. }`
    Block(Block),
    Element(Element),
    Call(Call),
    If(If),
    For(For),
    While(While),
    Match(Match),
    /// `@let pat = expr;`
    Let(Tokens),
}

pub struct Block(pub Vec<Node>);

/// `name.class#id attr="value" { .. }` or `name;`
pub struct Element {
    pub name: String,
    pub attributes: Attributes,
    /// `None` for a void element.
    pub children: Option<Block>,
}

/// `.class#id attr="value" ..attrs`, which is what an element has after its
/// name, and what an `attrs!` or the `[ ]` of a component call is made of.
pub struct Attributes {
    pub classes: Vec<Class>,
    pub id: Option<Value>,
    pub list: Vec<Item>,
}

/// `.name`, `.(expr)`, `.<CONSTANT>` or `.@if ..`, with a `[toggle]` after it
/// or not
pub struct Class {
    pub value: Value,
    pub toggle: Option<Group>,
}

pub enum Value {
    Static(String),
    /// `(expr)`
    Dynamic(Group),
    /// `<CONSTANT>`
    Const(Tokens),
    /// `@if cond { "a" } @else { "b" }` or `@match`, which picks the text.
    Choice(Box<Node>),
}

/// What's in the list of an element's attributes.
pub enum Item {
    Attribute(Attribute),
    /// `..attrs`, which puts in the attributes of an `Attrs`.
    Spread(Tokens),
}

pub struct Attribute {
    pub name: String,
    pub kind: AttributeKind,
}

pub enum AttributeKind {
    /// `name`
    Empty,
    /// `name[condition]`
    Toggle(Group),
    /// `name="value"`, `name=(expr)`, `name=<CONSTANT>` or `name=@if ..`,
    /// with a `[condition]` after it or not
    Value(Value, Option<Group>),
    /// `name={ "a" (b) }`, with a `[condition]` after it or not
    Concat(Block, Option<Group>),
    /// `name=[option]`
    Optional(Group),
}

impl Attributes {
    pub fn named(&self) -> impl Iterator<Item = &Attribute> {
        self.list.iter().filter_map(|item| match item {
            Item::Attribute(attribute) => Some(attribute),
            Item::Spread(_) => None,
        })
    }

    pub fn spreads(&self) -> impl Iterator<Item = &Tokens> {
        self.list.iter().filter_map(|item| match item {
            Item::Attribute(_) => None,
            Item::Spread(expr) => Some(expr),
        })
    }
}

impl Attribute {
    /// Returns the condition of `name="value"[condition]`.
    pub fn toggle(&self) -> Option<&Group> {
        match &self.kind {
            AttributeKind::Value(_, toggle) | AttributeKind::Concat(_, toggle) => toggle.as_ref(),
            _ => None,
        }
    }
}

/// `@component[attributes](args) { children }`, which renders a `#[component]`
/// in place. The children are optional, and are passed as one more argument.
pub struct Call {
    /// What's in front of the name, which is the module that the component is
    /// in or what it's called on, as in `@self.row(..)`.
    pub path: Tokens,
    pub name: Ident,
    /// What's in the `[ ]`, which the component is handed as an `Attrs`.
    pub attributes: Option<Attributes>,
    /// The arguments with a `,` after each.
    pub args: Tokens,
    pub children: Option<Block>,
    pub span: Span,
}

/// `@if cond { .. } @else if cond { .. } @else { .. }`
pub struct If {
    pub cond: Tokens,
    pub then: Block,
    pub otherwise: Option<Else>,
}

pub enum Else {
    If(Box<If>),
    Block(Block),
}

/// `@for pat in iter { .. }`
pub struct For {
    pub pat: Tokens,
    pub iter: Tokens,
    pub body: Block,
}

/// `@while cond { .. }`
pub struct While {
    pub cond: Tokens,
    pub body: Block,
}

/// `@match scrutinee { pat => .., pat if guard => { .. } }`
pub struct Match {
    pub scrutinee: Tokens,
    pub arms: Vec<Arm>,
}

pub struct Arm {
    /// The pattern with the guard after it, if there's one.
    pub pat: Tokens,
    pub body: Block,
}

/// The input of `text!`, which is what an attribute value can be made of.
pub struct TextTemplate {
    /// Whether it starts with `move`, which makes it own what it uses.
    pub owned: bool,
    pub nodes: Vec<Node>,
}

impl TextTemplate {
    pub fn parse(mut input: Input) -> Result<Self> {
        let owned = input.eat_ident("move");
        let nodes = nodes(&mut input, Context::Attribute)?;
        Ok(TextTemplate { owned, nodes })
    }
}

impl Fragment {
    pub fn parse(mut input: Input) -> Result<Self> {
        // A template never has a `,` at this level, so what's in front of one
        // can only be the scope.
        let scope = before_comma(&mut input);
        let nodes = nodes(&mut input, Context::Node)?;
        Ok(Fragment { scope, nodes })
    }
}

impl Write {
    pub fn parse(mut input: Input) -> Result<Self> {
        let Some(buffer) = before_comma(&mut input) else {
            return Err(input.error("expected a buffer and a `,` in front of the template"));
        };
        let nodes = nodes(&mut input, Context::Node)?;
        Ok(Write { buffer, nodes })
    }
}

/// Takes the expression that `input` starts with if there's a `,` after it.
fn before_comma(input: &mut Input) -> Option<Tokens> {
    let is_comma = |token: &TokenTree| tokens::is_punct(token, ',');
    let mut len = input.rest().iter().position(is_comma)?;
    if len == 0 {
        return None;
    }
    // The `,` may be one in the `::<A, B>` of a call.
    if input.rest()[..len]
        .iter()
        .any(|token| tokens::is_punct(token, '<'))
    {
        len = tokens::len_until(input.rest(), is_comma);
        input.rest().get(len)?;
    }
    let tokens = input.take(len);
    input.next();
    Some(tokens)
}

fn nodes(input: &mut Input, context: Context) -> Result<Vec<Node>> {
    let mut nodes = Vec::new();
    while !input.is_empty() {
        nodes.push(node(input, context)?);
    }
    Ok(nodes)
}

fn node(input: &mut Input, context: Context) -> Result<Node> {
    let in_node = context == Context::Node;

    match input.peek() {
        Some(TokenTree::Group(group)) => match group.delimiter() {
            Delimiter::Parenthesis => return expr(input).map(Node::Splice),
            Delimiter::Brace => return block(input, context).map(Node::Block),
            _ => {}
        },
        Some(TokenTree::Literal(literal)) => {
            if let Some(text) = tokens::string(literal) {
                input.next();
                return Ok(Node::Text(text));
            }
            if in_node && tokens::is_number(literal) {
                return Element::parse(input).map(Node::Element);
            }
        }
        Some(TokenTree::Ident(_)) if in_node => return Element::parse(input).map(Node::Element),
        Some(TokenTree::Punct(punct)) => match punct.as_char() {
            '<' => return constant(input).map(Node::Const),
            '@' => {
                input.next();
                return control(input, context);
            }
            '.' | '#' if in_node => return Element::parse(input).map(Node::Element),
            _ => {}
        },
        _ => {}
    }

    Err(input.error(if in_node {
        "expected an element, a string literal, `(..)`, `<..>`, `{..}` or `@`"
    } else {
        "expected a string literal, `(..)`, `<..>`, `{..}` or `@` in an attribute value"
    }))
}

fn block(input: &mut Input, context: Context) -> Result<Block> {
    match input.eat_group(Delimiter::Brace) {
        Some(group) => nodes(&mut Input::of(&group), context).map(Block),
        None => Err(input.error("expected curly braces")),
    }
}

/// Takes the group that comes next, which has to have an expression in it.
fn expr(input: &mut Input) -> Result<Group> {
    match input.next() {
        Some(TokenTree::Group(group)) if !group.stream().is_empty() => Ok(group),
        Some(TokenTree::Group(group)) => Err(Input::of(&group).error("expected an expression")),
        _ => Err(input.error("expected an expression")),
    }
}

fn bracketed_expr(input: &mut Input) -> Result<Option<Group>> {
    match input.peek() {
        Some(token) if tokens::is_group(token, Delimiter::Bracket) => expr(input).map(Some),
        _ => Ok(None),
    }
}

/// Parses a `<CONSTANT>`. Only a path can be in it, as the `>` after any
/// other expression would be read as a comparison.
fn constant(input: &mut Input) -> Result<Tokens> {
    input.next();
    let is_part = |token: &TokenTree| {
        matches!(token, TokenTree::Ident(_))
            || tokens::is_punct(token, ':')
            || tokens::is_punct(token, '<')
    };
    let len = tokens::len_until(input.rest(), |token| !is_part(token));
    let path = input.take(len);
    if path.is_empty() {
        return Err(input.error("expected the path of a constant"));
    }
    if !input.eat('>') {
        return Err(input.error("expected `>` after the path of a constant"));
    }
    Ok(path)
}

/// Takes the expression that a block comes after, which is everything up to a
/// `{` that isn't a part of it.
fn expr_before_block(input: &mut Input) -> Result<Tokens> {
    let mut expr = Tokens::new();
    // How many blocks are still to come that belong to a keyword.
    let mut blocks = 0;
    let mut after_operator = true;
    while let Some(token) = input.rest().first() {
        let mut is_operator = false;
        match token {
            // This would be what the block was meant to have in it.
            TokenTree::Literal(literal)
                if tokens::string(literal).is_some()
                    && matches!(
                        expr.last(),
                        Some(TokenTree::Group(_) | TokenTree::Literal(_))
                    ) =>
            {
                break;
            }
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                if blocks > 0 {
                    blocks -= 1;
                } else if expr.is_empty() || !after_operator {
                    break;
                }
            }
            TokenTree::Ident(ident) => match &*ident.to_string() {
                "if" | "match" | "while" | "for" | "loop" | "unsafe" | "async" | "const" => {
                    // The `else` in front of an `if` was counted already.
                    let after_else = expr.last().is_some_and(|t| tokens::is_ident(t, "else"));
                    blocks += usize::from(!after_else);
                }
                "else" => blocks += 1,
                _ => {}
            },
            // An expression can end in a `..`, a `?` or the `>` of a type.
            TokenTree::Punct(punct) => is_operator = !matches!(punct.as_char(), '.' | '?' | '>'),
            _ => {}
        }
        after_operator = is_operator;
        expr.extend(input.next());
    }
    if expr.is_empty() {
        return Err(input.error("expected an expression"));
    }
    Ok(expr)
}

/// Takes the tokens up to one that `stop` holds for, which is an error if
/// there are none.
fn until(input: &mut Input, stop: impl Fn(&[TokenTree]) -> bool, expected: &str) -> Result<Tokens> {
    let mut tokens = Tokens::new();
    while !input.rest().is_empty() && !stop(input.rest()) {
        tokens.extend(input.next());
    }
    if tokens.is_empty() {
        return Err(input.error(expected));
    }
    Ok(tokens)
}

/// Parses what comes after an `@`.
fn control(input: &mut Input, context: Context) -> Result<Node> {
    let Some(TokenTree::Ident(name)) = input.peek() else {
        return Err(
            input.error("expected `if`, `for`, `while`, `match`, `let` or a call after `@`")
        );
    };
    match &*name.to_string() {
        "if" => if_(input, context).map(Node::If),
        "for" => {
            input.next();
            let is_in = |rest: &[TokenTree]| tokens::is_ident(&rest[0], "in");
            let pat = until(input, is_in, "expected a pattern")?;
            if !input.eat_ident("in") {
                return Err(input.error("expected `in`"));
            }
            let iter = expr_before_block(input)?;
            let body = block(input, context)?;
            Ok(Node::For(For { pat, iter, body }))
        }
        "while" => {
            input.next();
            let cond = expr_before_block(input)?;
            let body = block(input, context)?;
            Ok(Node::While(While { cond, body }))
        }
        "match" => {
            input.next();
            let scrutinee = expr_before_block(input)?;
            let Some(content) = input.eat_group(Delimiter::Brace) else {
                return Err(input.error("expected curly braces"));
            };
            let mut content = Input::of(&content);
            let mut arms = Vec::new();
            while !content.is_empty() {
                arms.push(arm(&mut content, context)?);
            }
            Ok(Node::Match(Match { scrutinee, arms }))
        }
        "let" => {
            let is_end = |rest: &[TokenTree]| tokens::is_punct(&rest[0], ';');
            let mut binding = until(input, is_end, "expected a `let` binding")?;
            match input.next() {
                Some(end) => binding.push(end),
                None => return Err(input.error("expected `;`")),
            }
            Ok(Node::Let(binding))
        }
        "else" => Err(input.error("`@else` has to come right after an `@if` block")),
        _ if context == Context::Attribute => {
            Err(input.error("an attribute value can't contain a component"))
        }
        _ => Call::parse(input).map(Node::Call),
    }
}

fn if_(input: &mut Input, context: Context) -> Result<If> {
    input.next();
    let cond = expr_before_block(input)?;
    let then = block(input, context)?;

    let is_else = input.is('@')
        && input
            .peek_at(1)
            .is_some_and(|token| tokens::is_ident(token, "else"));
    let otherwise = if is_else {
        input.next();
        input.next();
        Some(if input.is_ident("if") {
            Else::If(Box::new(if_(input, context)?))
        } else {
            Else::Block(block(input, context)?)
        })
    } else {
        None
    };

    Ok(If {
        cond,
        then,
        otherwise,
    })
}

fn arm(input: &mut Input, context: Context) -> Result<Arm> {
    let is_arrow = |rest: &[TokenTree]| match rest {
        [a, b, ..] => tokens::is_punct(a, '=') && tokens::is_punct(b, '>'),
        _ => false,
    };
    let pat = until(input, is_arrow, "expected a pattern")?;
    if !(input.eat('=') && input.eat('>')) {
        return Err(input.error("expected `=>`"));
    }

    let body = match input.peek() {
        Some(token) if tokens::is_group(token, Delimiter::Brace) => block(input, context)?,
        _ => Block(vec![node(input, context)?]),
    };
    input.eat(',');

    Ok(Arm { pat, body })
}

impl Call {
    fn parse(input: &mut Input) -> Result<Self> {
        let span = input.span();
        let mut path = Tokens::new();
        // The last name is the component. What's before it is a module if
        // there's a `::` in between, and with a `.` it's a method that's called
        // on something.
        let name = loop {
            let name = match input.next() {
                Some(TokenTree::Ident(name)) => name,
                _ => return Err(input.error("expected the name of a component")),
            };
            let separators = match input.rest() {
                [a, ..] if tokens::is_punct(a, '.') => 1,
                [a, b, ..] if tokens::is_punct(a, ':') && tokens::is_punct(b, ':') => 2,
                _ => break name,
            };
            path.push(name.into());
            path.extend(input.take(separators));
            if !matches!(input.peek(), Some(TokenTree::Ident(_))) {
                return Err(input.error("expected the name of a component"));
            }
        };

        let attributes = match input.eat_group(Delimiter::Bracket) {
            Some(group) => Some(Attributes::parse_all(Input::of(&group))?),
            None => None,
        };

        // A component that only takes a block or attributes can leave the
        // `()` out.
        let has_block = |token: &TokenTree| tokens::is_group(token, Delimiter::Brace);
        let args = match input.eat_group(Delimiter::Parenthesis) {
            Some(group) => {
                let mut args: Tokens = group.stream().into_iter().collect();
                if args.last().is_some_and(|last| !tokens::is_punct(last, ',')) {
                    args.push(Punct::new(',', Spacing::Alone).into());
                }
                args
            }
            None if attributes.is_some() || input.peek().is_some_and(has_block) => Tokens::new(),
            None => {
                let message = "expected the arguments of a component, like `card(..)`. \
                               Anything else that returns an `Html` is written `(f(..))`";
                return Err(input.error(message));
            }
        };
        let children = match input.peek() {
            Some(token) if has_block(token) => Some(block(input, Context::Node)?),
            _ => None,
        };

        Ok(Call {
            path,
            name,
            attributes,
            args,
            children,
            span,
        })
    }
}

impl Element {
    fn parse(input: &mut Input) -> Result<Self> {
        let span = input.span();
        let name = if input.peek().is_some_and(is_name) {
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

        let attributes = Attributes::parse(input, false)?;
        let children = match input.peek() {
            Some(TokenTree::Group(_)) => Some(block(input, Context::Node)?),
            Some(_) => {
                input.next();
                None
            }
            None => return Err(input.error("expected `{` or `;` to end the element")),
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
                attributes,
                children,
            }),
        }
    }
}

impl Attributes {
    /// Parses the input of an `attrs!` or the `[ ]` of a component call.
    pub fn parse_all(mut input: Input) -> Result<Self> {
        let attributes = Attributes::parse(&mut input, true)?;
        if input.is_empty() {
            Ok(attributes)
        } else {
            Err(input.error("expected an attribute"))
        }
    }

    /// Parses attributes up to the `{` or `;` that ends an element, or to the
    /// end of the input. `alone` is whether they're not those of an element.
    fn parse(input: &mut Input, alone: bool) -> Result<Self> {
        let mut classes = Vec::new();
        let mut id = None;
        let mut list: Vec<Item> = Vec::new();
        // In `.w-4.-mt-2` the lexer reads `4.` as a float, which leaves the
        // next class without a `.` in front of it.
        let mut dot_taken = false;
        let mut class_at = input.span();

        let is_set = |list: &[Item], name: &str| {
            let is_it = |item: &Item| matches!(item, Item::Attribute(a) if a.name == name);
            list.iter().any(is_it)
        };
        loop {
            let span = input.span();
            let is_dot = |token: &TokenTree| tokens::is_punct(token, '.');
            let dots = input
                .rest()
                .iter()
                .take_while(|token| is_dot(token))
                .count();
            if dots == 2 && !dot_taken {
                input.take(dots);
                dot_taken = false;
                list.push(Item::Spread(spread(input)?));
                continue;
            }
            if dot_taken || input.eat('.') {
                if is_set(&list, "class") {
                    return Err(Error::new(span, "`class` is already set as an attribute"));
                }
                let value;
                (value, dot_taken) = shorthand(input)?;
                let toggle = bracketed_expr(input)?;
                classes.push(Class { value, toggle });
                continue;
            }
            match input.peek() {
                Some(TokenTree::Punct(punct)) if punct.as_char() == '#' => {
                    input.next();
                    if is_set(&list, "id") {
                        return Err(Error::new(span, "`id` is already set as an attribute"));
                    }
                    let value;
                    (value, dot_taken) = shorthand(input)?;
                    if id.replace(value).is_some() {
                        return Err(Error::new(span, "an element can only have one id"));
                    }
                }
                Some(TokenTree::Punct(punct)) if punct.as_char() == ';' => break,
                Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Brace => break,
                None => break,
                Some(_) => {
                    let attribute = Attribute::parse(input, alone)?;
                    let name = &attribute.name;
                    let by_shorthand = match name.as_str() {
                        "class" => !classes.is_empty(),
                        "id" => id.is_some(),
                        _ => false,
                    };
                    if by_shorthand {
                        let message = format!("`{name}` is already set by the shorthand");
                        return Err(Error::new(span, message));
                    }
                    // A browser would drop all but the first of them.
                    if is_set(&list, name) {
                        return Err(Error::new(span, format!("`{name}` is set twice")));
                    }
                    if name == "class" {
                        class_at = span;
                    }
                    list.push(Item::Attribute(attribute));
                }
            }
        }

        // The classes of a `..attrs` are written into the `class` that's
        // here, so that has to be one with a value to add them to.
        let attributes = Attributes { classes, id, list };
        let joined = alone || attributes.spreads().next().is_some();
        if let Some(class) = attributes
            .named()
            .find(|attribute| attribute.name == "class")
            && joined
            && matches!(class.kind, AttributeKind::Empty | AttributeKind::Toggle(_))
        {
            let message = "a `class` needs a value here, as other classes are added to it";
            return Err(Error::new(class_at, message));
        }
        Ok(attributes)
    }
}

/// Parses what comes after the `..` of a spread, which is a name like `attrs`
/// or `self.attrs`, or any expression in parentheses.
fn spread(input: &mut Input) -> Result<Tokens> {
    if let Some(token) = input.peek()
        && tokens::is_group(token, Delimiter::Parenthesis)
    {
        return Ok(expr(input)?.stream().into_iter().collect());
    }
    if !matches!(input.peek(), Some(TokenTree::Ident(_))) {
        return Err(input.error("expected what to put in, like `..attrs` or `..(expr)`"));
    }
    let mut path = input.take(1);
    loop {
        let separators = match input.rest() {
            [a, ..] if tokens::is_punct(a, '.') => 1,
            [a, b, ..] if tokens::is_punct(a, ':') && tokens::is_punct(b, ':') => 2,
            _ => break,
        };
        match input.peek_at(separators) {
            Some(TokenTree::Ident(_)) => {}
            Some(TokenTree::Literal(literal)) if tokens::integer(literal).is_some() => {}
            _ => break,
        }
        path.extend(input.take(separators + 1));
    }
    Ok(path)
}

/// Parses a value that's written like it would be in a template, if one comes
/// next.
fn value(input: &mut Input) -> Result<Option<Value>> {
    let text = match input.peek() {
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis => {
            return expr(input).map(|expr| Some(Value::Dynamic(expr)));
        }
        Some(TokenTree::Punct(punct)) if punct.as_char() == '<' => {
            return constant(input).map(|path| Some(Value::Const(path)));
        }
        Some(TokenTree::Punct(punct)) if punct.as_char() == '@' => {
            input.next();
            if !(input.is_ident("if") || input.is_ident("match")) {
                return Err(input.error("expected `if` or `match` after the `@` of a value"));
            }
            let choice = control(input, Context::Attribute)?;
            return Ok(Some(Value::Choice(Box::new(choice))));
        }
        Some(TokenTree::Literal(literal)) => tokens::string(literal),
        _ => None,
    };
    if text.is_some() {
        input.next();
    }
    Ok(text.map(Value::Static))
}

/// Parses what comes after the `.` or `#` of a class or id shorthand. Also
/// returns whether the `.` of a class that follows was taken, see [`Name`].
fn shorthand(input: &mut Input) -> Result<(Value, bool)> {
    if let Some(value) = value(input)? {
        return Ok((value, false));
    }
    let name = name(
        input,
        NameKind::Class,
        "expected a name, a string literal, `(..)`, `<..>` or `@if`",
    )?;
    Ok((Value::Static(name.text), name.dot_taken))
}

impl Attribute {
    /// Parses an attribute. `alone` is whether it's not one of an element,
    /// which could end there instead.
    fn parse(input: &mut Input, alone: bool) -> Result<Self> {
        let literal = match input.peek() {
            Some(TokenTree::Literal(literal)) => tokens::string(literal),
            _ => None,
        };
        let name = if let Some(name) = literal {
            let invalid = |c: char| c.is_whitespace() || c.is_control() || "\"'>/=".contains(c);
            if name.is_empty() || name.contains(invalid) {
                return Err(input.error("this isn't a valid attribute name"));
            }
            input.next();
            name
        } else {
            let expected = if alone {
                "expected an attribute"
            } else {
                "expected an attribute, `{` or `;`"
            };
            name(input, NameKind::Attribute, expected)?.text
        };

        let kind = if input.eat('=') {
            if let Some(value) = value(input)? {
                AttributeKind::Value(value, bracketed_expr(input)?)
            } else if let Some(number) = number(input) {
                AttributeKind::Value(Value::Static(number), bracketed_expr(input)?)
            } else if let Some(option) = bracketed_expr(input)? {
                AttributeKind::Optional(option)
            } else if let Some(token) = input.peek()
                && tokens::is_group(token, Delimiter::Brace)
            {
                let parts = block(input, Context::Attribute)?;
                AttributeKind::Concat(parts, bracketed_expr(input)?)
            } else {
                let message = "expected a string literal, `(..)`, `<..>`, `{..}`, `[..]` or `@if` as the value";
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

/// Takes an integer, which may have a `-` in front of it.
fn number(input: &mut Input) -> Option<String> {
    let is_negative = input.is('-');
    let Some(TokenTree::Literal(literal)) = input.peek_at(usize::from(is_negative)) else {
        return None;
    };
    let mut number = tokens::integer(literal)?;
    if is_negative {
        input.next();
        number.insert(0, '-');
    }
    input.next();
    Some(number)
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

/// Whether a name can start with `token`.
fn is_name(token: &TokenTree) -> bool {
    match token {
        TokenTree::Ident(_) => true,
        TokenTree::Literal(literal) => tokens::is_number(literal),
        _ => false,
    }
}

fn name(input: &mut Input, kind: NameKind, expected: &str) -> Result<Name> {
    let span = input.span();
    let mut text = String::new();

    match kind {
        NameKind::Element => {}
        NameKind::Class => {
            while input.eat('-') {
                text.push('-');
            }
        }
        NameKind::Attribute => {
            if input.eat('@') {
                text.push('@');
            } else if input.eat(':') {
                text.push(':');
            }
        }
    }

    loop {
        let start = text.len();
        match input.peek() {
            Some(TokenTree::Ident(name)) => {
                let name = name.to_string();
                text.push_str(name.strip_prefix("r#").unwrap_or(&name));
            }
            Some(TokenTree::Literal(literal)) if tokens::is_number(literal) => {
                text.push_str(&literal.to_string());
            }
            _ => return Err(Error::new(span, expected)),
        }
        input.next();
        if text.len() > start && text.ends_with('.') {
            text.pop();
            return Ok(Name {
                text,
                dot_taken: true,
            });
        }

        // A `-` only belongs to the name if more of the name comes after it.
        let mut joiners = 0;
        while let Some(TokenTree::Punct(punct)) = input.peek_at(joiners)
            && let c = punct.as_char()
            && (c == '-' || c == ':' && kind == NameKind::Attribute)
        {
            text.push(c);
            joiners += 1;
        }
        if joiners == 0 || !input.peek_at(joiners).is_some_and(is_name) {
            text.truncate(text.len() - joiners);
            return Ok(Name {
                text,
                dot_taken: false,
            });
        }
        input.take(joiners);
    }
}
