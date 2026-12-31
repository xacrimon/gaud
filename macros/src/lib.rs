//! The macros behind `gaud`. A template is parsed into the types in [`ast`]
//! and then turned into code by [`generate`].

mod ast;
mod component;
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
    match syn::parse::<ast::Write>(input).and_then(|write| generate::html_to(&write)) {
        Ok(code) => code,
        Err(err) => err.to_compile_error(),
    }
    .into()
}

#[proc_macro]
pub fn text(input: TokenStream) -> TokenStream {
    match syn::parse::<ast::TextTemplate>(input) {
        Ok(template) => generate::text(&template),
        Err(err) => err.to_compile_error(),
    }
    .into()
}

#[proc_macro]
pub fn escaped(input: TokenStream) -> TokenStream {
    match syn::parse::<ast::TextTemplate>(input).and_then(|text| generate::escaped(&text)) {
        Ok(constant) => constant,
        Err(err) => {
            // As above, so that there's only the one error.
            let err = err.to_compile_error();
            quote!({ #err ::gaud::__private::escaped("") })
        }
    }
    .into()
}

#[proc_macro_attribute]
pub fn component(args: TokenStream, input: TokenStream) -> TokenStream {
    if !args.is_empty() {
        let err = syn::Error::new(proc_macro2::Span::call_site(), "`component` takes nothing");
        return err.to_compile_error().into();
    }
    match syn::parse::<component::Component>(input).and_then(component::expand) {
        Ok(code) => code,
        Err(err) => err.to_compile_error(),
    }
    .into()
}
