//! What the macros read and write tokens with.
//!
//! A macro runs again on every build, and usually without optimizations. So
//! this works right on the tokens of `proc_macro`, and the expressions in a
//! template are passed on as they are for the compiler to parse.

use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span};
use proc_macro::{TokenStream, TokenTree};
use std::vec;

pub type Tokens = Vec<TokenTree>;

pub type Result<T> = std::result::Result<T, Error>;

pub struct Error {
    span: Span,
    message: String,
}

impl Error {
    pub fn new(span: Span, message: impl Into<String>) -> Error {
        Error {
            span,
            message: message.into(),
        }
    }

    /// Returns the code that makes the compiler report this.
    pub fn code(&self) -> Code {
        let mut code = Code::default();
        code.src(self.span, "::core::compile_error!");
        code.group(Delimiter::Brace, self.span, |code| {
            let mut message = Literal::string(&self.message);
            message.set_span(self.span);
            code.push(message);
        });
        code
    }
}

/// Tokens that are left to parse.
pub struct Input {
    tokens: vec::IntoIter<TokenTree>,
    /// Where it's reported that something is missing at the end.
    end: Span,
}

impl Input {
    pub fn new(stream: TokenStream) -> Input {
        Input::from_tokens(stream.into_iter().collect(), Span::call_site())
    }

    /// Returns what's inside of `group`.
    pub fn of(group: &Group) -> Input {
        Input::from_tokens(group.stream().into_iter().collect(), group.span_close())
    }

    pub fn from_tokens(tokens: Tokens, end: Span) -> Input {
        Input {
            tokens: tokens.into_iter(),
            end,
        }
    }

    /// Returns the next token as it is, even if it's a group without
    /// delimiters.
    pub fn next(&mut self) -> Option<TokenTree> {
        self.tokens.next()
    }

    /// Takes the next `len` tokens as they are.
    pub fn take(&mut self, len: usize) -> Tokens {
        self.tokens.by_ref().take(len).collect()
    }

    /// Returns what's left without looking into groups without delimiters.
    pub fn rest(&self) -> &[TokenTree] {
        self.tokens.as_slice()
    }

    pub fn peek(&mut self) -> Option<&TokenTree> {
        self.peek_at(0)
    }

    /// Returns the token that's `n` after the next one.
    ///
    /// What a `macro_rules!` was given can be in a group without delimiters,
    /// as a `$text:literal` is. Such a group is replaced with what's in it.
    pub fn peek_at(&mut self, n: usize) -> Option<&TokenTree> {
        while let Some(TokenTree::Group(group)) = self.rest().get(n)
            && group.delimiter() == Delimiter::None
        {
            let inner = group.stream();
            let mut tokens = self.take(n);
            self.tokens.next();
            tokens.extend(inner);
            tokens.extend(self.tokens.by_ref());
            self.tokens = tokens.into_iter();
        }
        self.rest().get(n)
    }

    pub fn is_empty(&mut self) -> bool {
        self.peek().is_none()
    }

    /// Whether the next token is the punctuation `c`.
    pub fn is(&mut self, c: char) -> bool {
        self.peek().is_some_and(|token| is_punct(token, c))
    }

    /// Whether the next token is the identifier `name`.
    pub fn is_ident(&mut self, name: &str) -> bool {
        self.peek().is_some_and(|token| is_ident(token, name))
    }

    /// Takes the next token if it's the punctuation `c`.
    pub fn eat(&mut self, c: char) -> bool {
        let is = self.is(c);
        if is {
            self.next();
        }
        is
    }

    /// Takes the next token if it's the identifier `name`.
    pub fn eat_ident(&mut self, name: &str) -> bool {
        let is = self.is_ident(name);
        if is {
            self.next();
        }
        is
    }

    /// Takes the next token if it's a group with `delimiter`.
    pub fn eat_group(&mut self, delimiter: Delimiter) -> Option<Group> {
        match self.peek() {
            Some(TokenTree::Group(group)) if group.delimiter() == delimiter => {}
            _ => return None,
        }
        match self.next() {
            Some(TokenTree::Group(group)) => Some(group),
            _ => None,
        }
    }

    pub fn span(&mut self) -> Span {
        let end = self.end;
        self.peek().map_or(end, TokenTree::span)
    }

    /// Returns an error about the next token.
    pub fn error(&mut self, message: &str) -> Error {
        if self.is_empty() {
            let message = format!("unexpected end of input, {message}");
            return Error::new(self.end, message);
        }
        Error::new(self.span(), message)
    }
}

pub fn is_punct(token: &TokenTree, c: char) -> bool {
    matches!(token, TokenTree::Punct(punct) if punct.as_char() == c)
}

pub fn is_ident(token: &TokenTree, name: &str) -> bool {
    matches!(token, TokenTree::Ident(ident) if ident.to_string() == name)
}

/// Whether `token` is a group with `delimiter`.
pub fn is_group(token: &TokenTree, delimiter: Delimiter) -> bool {
    matches!(token, TokenTree::Group(group) if group.delimiter() == delimiter)
}

/// Returns the length of what's in front of the first token that `stop` holds
/// for, not counting those between a `<` and a `>`.
///
/// This is for types and paths, where these always come in pairs.
pub fn len_until(tokens: &[TokenTree], stop: impl Fn(&TokenTree) -> bool) -> usize {
    let mut depth = 0;
    let mut after_dash = false;
    for (i, token) in tokens.iter().enumerate() {
        if depth == 0 && stop(token) {
            return i;
        }
        match token {
            TokenTree::Punct(punct) => {
                let c = punct.as_char();
                match c {
                    '<' => depth += 1,
                    // The `>` of a `->` doesn't close anything.
                    '>' if !after_dash => depth -= 1,
                    _ => {}
                }
                after_dash = c == '-';
            }
            _ => after_dash = false,
        }
    }
    tokens.len()
}

/// Code that's being put together.
#[derive(Default)]
pub struct Code(Tokens);

impl Code {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn push(&mut self, token: impl Into<TokenTree>) {
        self.0.push(token.into());
    }

    pub fn extend(&mut self, tokens: impl IntoIterator<Item = TokenTree>) {
        self.0.extend(tokens);
    }

    pub fn tokens(&self) -> &[TokenTree] {
        &self.0
    }

    /// Appends tokens that are needed again somewhere else.
    pub fn copy(&mut self, tokens: &[TokenTree]) {
        self.0.extend_from_slice(tokens);
    }

    /// Appends the tokens written in `src`, which can be names, punctuation
    /// and groups of those.
    pub fn src(&mut self, span: Span, src: &str) {
        self.read(span, src.as_bytes(), src, 0);
    }

    /// Reads `src` from `at` up to the end of the group that's in, and returns
    /// where that is.
    fn read(&mut self, span: Span, bytes: &[u8], src: &str, mut at: usize) -> usize {
        while at < bytes.len() {
            let start = at;
            at += 1;
            match bytes[start] {
                b' ' => {}
                b')' | b']' | b'}' => return at,
                b'(' => at = self.read_group(Delimiter::Parenthesis, span, bytes, src, at),
                b'[' => at = self.read_group(Delimiter::Bracket, span, bytes, src, at),
                b'{' => at = self.read_group(Delimiter::Brace, span, bytes, src, at),
                b if is_name(b) => {
                    while at < bytes.len() && is_name(bytes[at]) {
                        at += 1;
                    }
                    self.ident(span, &src[start..at]);
                }
                b => {
                    let is_joint = at < bytes.len()
                        && (bytes[at].is_ascii_punctuation() && !b"()[]{}_".contains(&bytes[at])
                            || b == b'\'');
                    let spacing = if is_joint {
                        Spacing::Joint
                    } else {
                        Spacing::Alone
                    };
                    let mut punct = Punct::new(b as char, spacing);
                    punct.set_span(span);
                    self.push(punct);
                }
            }
        }
        at
    }

    fn read_group(
        &mut self,
        delimiter: Delimiter,
        span: Span,
        bytes: &[u8],
        src: &str,
        at: usize,
    ) -> usize {
        let mut end = at;
        self.group(delimiter, span, |code| {
            end = code.read(span, bytes, src, at);
        });
        end
    }

    pub fn ident(&mut self, span: Span, name: &str) {
        self.push(Ident::new(name, span));
    }

    pub fn str(&mut self, text: &str) {
        self.push(Literal::string(text));
    }

    /// Appends a group with the code that `f` adds.
    pub fn group(&mut self, delimiter: Delimiter, span: Span, f: impl FnOnce(&mut Code)) {
        let mut code = Code::default();
        f(&mut code);
        let mut group = Group::new(delimiter, code.stream());
        group.set_span(span);
        self.push(group);
    }

    pub fn parens(&mut self, span: Span, f: impl FnOnce(&mut Code)) {
        self.group(Delimiter::Parenthesis, span, f);
    }

    pub fn braces(&mut self, span: Span, f: impl FnOnce(&mut Code)) {
        self.group(Delimiter::Brace, span, f);
    }

    pub fn stream(self) -> TokenStream {
        self.0.into_iter().collect()
    }
}

impl FromIterator<TokenTree> for Code {
    fn from_iter<I: IntoIterator<Item = TokenTree>>(tokens: I) -> Code {
        Code(tokens.into_iter().collect())
    }
}

impl IntoIterator for Code {
    type Item = TokenTree;
    type IntoIter = vec::IntoIter<TokenTree>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

fn is_name(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// Returns the text of a string literal, or `None` if it's another literal.
pub fn string(literal: &Literal) -> Option<String> {
    let src = literal.to_string();
    if let Some(src) = src.strip_prefix('"') {
        return unescape(src.strip_suffix('"')?);
    }
    let src = src.strip_prefix('r')?;
    let hashes = src.find('"')?;
    let end = src.len().checked_sub(hashes + 1)?;
    Some(src.get(hashes + 1..end)?.to_owned())
}

/// Replaces the escapes in the source of a string literal.
fn unescape(src: &str) -> Option<String> {
    let mut text = String::new();
    let mut rest = src;
    while let Some(at) = rest.find('\\') {
        text.push_str(&rest[..at]);
        let mut chars = rest[at + 1..].chars();
        match chars.next()? {
            'n' => text.push('\n'),
            'r' => text.push('\r'),
            't' => text.push('\t'),
            '0' => text.push('\0'),
            c @ ('\\' | '\'' | '"') => text.push(c),
            'x' => {
                let digits = chars.as_str().get(..2)?;
                text.push(u8::from_str_radix(digits, 16).ok()? as char);
                chars = chars.as_str()[2..].chars();
            }
            'u' => {
                let (digits, after) = chars.as_str().strip_prefix('{')?.split_once('}')?;
                let code = u32::from_str_radix(&digits.replace('_', ""), 16).ok()?;
                text.push(char::from_u32(code)?);
                chars = after.chars();
            }
            // A line that ends in a `\` goes on where the next one has text.
            '\n' => {
                let is_space = [' ', '\t', '\n', '\r'];
                chars = chars.as_str().trim_start_matches(is_space).chars();
            }
            _ => return None,
        }
        rest = chars.as_str();
    }
    text.push_str(rest);
    Some(text)
}

/// Whether `literal` is a number.
pub fn is_number(literal: &Literal) -> bool {
    literal
        .to_string()
        .starts_with(|c: char| c.is_ascii_digit())
}

/// Returns the value of an integer literal in decimal, or `None` if it's
/// another literal.
pub fn integer(literal: &Literal) -> Option<String> {
    let src = literal.to_string().replace('_', "");
    let (radix, digits) = match src.get(..2) {
        Some("0x") => (16, &src[2..]),
        Some("0o") => (8, &src[2..]),
        Some("0b") => (2, &src[2..]),
        _ => (10, &*src),
    };
    // What's left after the digits is a suffix, like the `u8` of a `1u8`.
    let len = digits
        .find(|c: char| !c.is_digit(radix))
        .unwrap_or(digits.len());
    let (digits, suffix) = digits.split_at(len);
    let is_exponent =
        suffix.starts_with(['e', 'E']) && suffix[1..].starts_with(|c: char| c.is_ascii_digit());
    if digits.is_empty() || radix == 10 && (suffix.starts_with('.') || is_exponent) {
        return None;
    }
    let value = match radix {
        10 => digits.trim_start_matches('0').to_owned(),
        _ => u128::from_str_radix(digits, radix).ok()?.to_string(),
    };
    Some(if value.is_empty() {
        "0".to_owned()
    } else {
        value
    })
}
