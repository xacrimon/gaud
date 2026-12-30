use crate::Result;
use proc_macro::{Delimiter, Group, Literal, TokenStream, TokenTree};

#[derive(Clone, Copy, PartialEq)]
pub enum Context {
    Node,
    Attribute,
}

pub fn tokens(source: &str) -> TokenStream {
    source.parse().expect("generated code should lex")
}

pub fn group(delimiter: Delimiter, stream: TokenStream) -> TokenTree {
    TokenTree::Group(Group::new(delimiter, stream))
}

const CLOSURE: &str = "|__gaud_buf: &mut ::gaud::Buffer|";

const IMPORTS: &str = "#[allow(unused_imports)] use ::gaud::__private::{\
    ViaRender as _, ViaDisplay as _, ViaText as _, ViaTextDisplay as _};";

/// Collects the statements of a template body.
///
/// Static HTML piles up in `tail` and is only turned into a push when code
/// has to go after it, so that neighbouring pieces end up in one literal.
#[derive(Default)]
pub struct Generator {
    code: TokenStream,
    tail: String,
}

impl Generator {
    pub fn html(&mut self, html: &str) {
        self.tail.push_str(html);
    }

    pub fn text(&mut self, text: &str) {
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

    fn flush(&mut self) {
        if self.tail.is_empty() {
            return;
        }
        let literal = TokenTree::Literal(Literal::string(&self.tail));
        self.code.extend(tokens("__gaud_buf.push_unescaped"));
        self.code
            .extend([group(Delimiter::Parenthesis, literal.into())]);
        self.code.extend(tokens(";"));
        self.tail.clear();
    }

    pub fn code(&mut self, code: impl IntoIterator<Item = TokenTree>) {
        self.flush();
        self.code.extend(code);
    }

    /// Runs `f` on a new generator and adds what it produced as a `{ }` block.
    pub fn block(&mut self, f: impl FnOnce(&mut Generator) -> Result<()>) -> Result<()> {
        let mut inner = Generator::default();
        f(&mut inner)?;
        inner.flush();
        self.code([group(Delimiter::Brace, inner.code)]);
        Ok(())
    }

    /// Adds code that renders `expr`, which has to be a single token tree.
    pub fn splice(&mut self, expr: TokenTree, context: Context) {
        let (wrapper, call) = match context {
            Context::Node => ("&&::gaud::__private::Node", ".__gaud_node(__gaud_buf);"),
            Context::Attribute => ("&&::gaud::__private::Attr", ".__gaud_attr(__gaud_buf);"),
        };

        // The generated tokens get the span of `expr`, so that a type that
        // can't be rendered is reported there and not on the whole macro.
        let span = expr.span();
        let at = |stream: TokenStream| {
            stream.into_iter().map(move |mut token| {
                token.set_span(span);
                token
            })
        };

        let mut borrowed: TokenStream = at(tokens("&")).collect();
        borrowed.extend([expr]);
        let mut wrapped: TokenStream = at(tokens(wrapper)).collect();
        wrapped.extend(at(group(Delimiter::Parenthesis, borrowed).into()));

        self.code(at(group(Delimiter::Parenthesis, wrapped).into()));
        self.code.extend(at(tokens(call)));
    }

    /// Returns an expression for an `Html` that owns what it captures.
    pub fn into_owned(self) -> TokenStream {
        self.into_html("move", true)
    }

    /// Returns an expression for an `Html` that borrows what it captures and
    /// only lives until the end of the statement it's in.
    pub fn into_borrowed(self) -> TokenStream {
        self.into_html("&", false)
    }

    fn into_html(mut self, prefix: &str, imports: bool) -> TokenStream {
        if self.code.is_empty() {
            let literal = TokenTree::Literal(Literal::string(&self.tail));
            let mut html = tokens("::gaud::Html::from_static");
            html.extend([group(Delimiter::Parenthesis, literal.into())]);
            return html;
        }

        self.flush();
        let mut body = if imports {
            tokens(IMPORTS)
        } else {
            TokenStream::new()
        };
        body.extend(self.code);

        let mut closure = tokens(prefix);
        closure.extend(tokens(CLOSURE));
        closure.extend([group(Delimiter::Brace, body)]);

        let mut html = tokens("::gaud::Html::new");
        html.extend([group(Delimiter::Parenthesis, closure)]);
        html
    }
}
