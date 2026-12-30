use proc_macro::{Delimiter, Group, Span, TokenStream, TokenTree};

pub struct Cursor {
    tokens: Vec<TokenTree>,
    pos: usize,
    end: Span,
}

impl Cursor {
    /// `end` is where errors about running out of tokens point.
    pub fn new(stream: TokenStream, end: Span) -> Self {
        Cursor {
            tokens: stream.into_iter().collect(),
            pos: 0,
            end,
        }
    }

    pub fn of(group: &Group) -> Self {
        Self::new(group.stream(), group.span_close())
    }

    pub fn peek(&self) -> Option<&TokenTree> {
        self.peek_at(0)
    }

    pub fn peek_at(&self, n: usize) -> Option<&TokenTree> {
        self.tokens.get(self.pos + n)
    }

    pub fn next(&mut self) -> Option<TokenTree> {
        let token = self.tokens.get(self.pos).cloned()?;
        self.pos += 1;
        Some(token)
    }

    /// Puts `token` in place of the one that `peek` returns.
    pub fn replace(&mut self, token: TokenTree) {
        self.tokens[self.pos] = token;
    }

    pub fn span(&self) -> Span {
        self.peek().map_or(self.end, TokenTree::span)
    }

    pub fn is_empty(&self) -> bool {
        self.pos == self.tokens.len()
    }

    pub fn at_punct(&self, n: usize, ch: char) -> bool {
        matches!(self.peek_at(n), Some(TokenTree::Punct(p)) if p.as_char() == ch)
    }

    pub fn at_ident(&self, n: usize, name: &str) -> bool {
        matches!(self.peek_at(n), Some(TokenTree::Ident(i)) if i.to_string() == name)
    }

    pub fn at_group(&self, delimiter: Delimiter) -> bool {
        matches!(self.peek(), Some(TokenTree::Group(g)) if g.delimiter() == delimiter)
    }

    /// Returns whether an `@let` comes up before the end, nested groups aside.
    pub fn declares_let(&self) -> bool {
        (0..self.tokens.len() - self.pos)
            .any(|n| self.at_punct(n, '@') && self.at_ident(n + 1, "let"))
    }

    pub fn group(&mut self, delimiter: Delimiter) -> Option<Group> {
        if !self.at_group(delimiter) {
            return None;
        }
        match self.next() {
            Some(TokenTree::Group(group)) => Some(group),
            _ => unreachable!(),
        }
    }
}
