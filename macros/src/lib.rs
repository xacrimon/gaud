//! The macros behind `gaud`. A template is parsed into the types in [`ast`]
//! and then turned into code by [`generate`].

mod ast;
mod elements;
mod generate;

use proc_macro::TokenStream;
use quote::quote;

#[proc_macro]
pub fn html(input: TokenStream) -> TokenStream {
    let fragment =
        syn::parse::<ast::Fragment>(input).and_then(|fragment| generate::html(&fragment));
    match fragment {
        Ok(html) => html,
        Err(err) => {
            // The macro still has to evaluate to an `Html`, as the caller
            // would otherwise get type errors on top of the real one.
            let err = err.to_compile_error();
            let empty = generate::static_html("");
            quote!({ #err #empty })
        }
    }
    .into()
}

#[proc_macro]
pub fn html_to(input: TokenStream) -> TokenStream {
    match syn::parse::<ast::Write>(input) {
        Ok(write) => generate::html_to(&write),
        Err(err) => err.to_compile_error(),
    }
    .into()
}
