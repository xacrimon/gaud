//! The macros behind `gaud`. A template is parsed into the types in [`ast`]
//! and then turned into code by [`generate`].

mod ast;
mod elements;
mod generate;

use proc_macro::TokenStream;
use quote::quote;

#[proc_macro]
pub fn html(input: TokenStream) -> TokenStream {
    match syn::parse::<ast::Template>(input) {
        Ok(template) => generate::html(&template),
        Err(err) => {
            // The macro still has to evaluate to an `Html`, as the caller
            // would otherwise get type errors on top of the real one.
            let err = err.to_compile_error();
            quote!({ #err ::gaud::Html::from_static("") })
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
