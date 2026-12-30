//! The `html!` macro behind `gaud`. This parses token trees by hand and has
//! no dependencies, since `syn` would cost more build time than everything
//! else in here.

extern crate proc_macro;

mod cursor;
mod elements;
mod generate;
mod literal;
mod template;

use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

#[proc_macro]
pub fn html(input: TokenStream) -> TokenStream {
    match template::expand(input) {
        Ok(tokens) => tokens,
        Err(err) => err.into_tokens(),
    }
}

struct Error {
    span: Span,
    message: String,
}

type Result<T> = std::result::Result<T, Error>;

impl Error {
    fn new(span: Span, message: impl Into<String>) -> Self {
        Error {
            span,
            message: message.into(),
        }
    }

    fn into_tokens(self) -> TokenStream {
        let message = TokenTree::Literal(Literal::string(&self.message));
        let error: [TokenTree; 3] = [
            Ident::new("compile_error", self.span).into(),
            Punct::new('!', Spacing::Alone).into(),
            Group::new(Delimiter::Brace, message.into()).into(),
        ];
        let mut block: TokenStream = error
            .into_iter()
            .map(|mut token| {
                token.set_span(self.span);
                token
            })
            .collect();

        // The template still has to evaluate to an `Html`, as the caller would
        // otherwise get type errors on top of the real one.
        block.extend(generate::tokens("::gaud::Html::from_static(\"\")"));
        TokenTree::Group(Group::new(Delimiter::Brace, block)).into()
    }
}
