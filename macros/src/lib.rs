//! The macros behind `gaud`. A template is parsed into the types in `ast`
//! and then turned into code by `generate`.

mod ast;
mod component;
mod elements;
mod generate;
mod tokens;

use crate::tokens::{Error, Input, Result};
use proc_macro::{Span, TokenStream};

#[proc_macro]
pub fn html(input: TokenStream) -> TokenStream {
    let html = ast::Fragment::parse(Input::new(input)).and_then(|html| generate::html(&html));
    // The macro still has to evaluate to an `Html`, as the caller would
    // otherwise get type errors on top of the real one.
    or_error(html, generate::empty_html)
}

#[proc_macro]
pub fn html_to(input: TokenStream) -> TokenStream {
    let code = ast::Write::parse(Input::new(input)).and_then(|write| generate::html_to(&write));
    or_error(code, |_| {})
}

#[proc_macro]
pub fn text(input: TokenStream) -> TokenStream {
    let text = ast::TextTemplate::parse(Input::new(input)).map(|text| generate::text(&text));
    or_error(text, |_| {})
}

#[proc_macro]
pub fn attrs(input: TokenStream) -> TokenStream {
    let attrs = ast::Attributes::parse_all(Input::new(input)).map(|attrs| generate::attrs(&attrs));
    or_error(attrs, |code| {
        code.src(Span::call_site(), "::gaud::Attrs::NONE")
    })
}

#[proc_macro]
pub fn escaped(input: TokenStream) -> TokenStream {
    let text = ast::TextTemplate::parse(Input::new(input));
    or_error(text.and_then(|text| generate::escaped(&text)), |code| {
        code.src(Span::call_site(), "::gaud::__private::escaped");
        code.parens(Span::call_site(), |code| code.str(""));
    })
}

#[proc_macro_attribute]
pub fn component(args: TokenStream, input: TokenStream) -> TokenStream {
    let functions = if args.is_empty() {
        component::expand(Input::new(input))
    } else {
        Err(Error::new(Span::call_site(), "`component` takes nothing"))
    };
    match functions {
        Ok(functions) => functions.stream(),
        Err(err) => err.code().stream(),
    }
}

/// Returns the code of an expression. If there's an error it's reported, with
/// what `instead` adds as the value.
fn or_error(code: Result<tokens::Code>, instead: impl FnOnce(&mut tokens::Code)) -> TokenStream {
    let err = match code {
        Ok(code) => return code.stream(),
        Err(err) => err,
    };
    let mut code = tokens::Code::default();
    code.braces(Span::call_site(), |code| {
        code.extend(err.code());
        instead(code);
    });
    code.stream()
}
