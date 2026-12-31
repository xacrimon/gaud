//! `#[component]`, which adds a second function next to the one it's on.
//!
//! The function itself returns an `Html`, for when the component is needed
//! as a value. The one that's added is what templates call for `@name(..)`.
//! It runs the statements of the body and returns the template as a
//! closure, which the template that called it renders right away. The first
//! function becomes one that puts that same closure into the scope, so the
//! template is only compiled once.

use crate::ast::Fragment;
use crate::generate;
use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote};
use syn::parse_quote;
use syn::spanned::Spanned;
use syn::visit_mut::{self, VisitMut};
use syn::{Attribute, Block, Error, Expr, FnArg, GenericParam, ItemFn, Lifetime, Macro, Pat};
use syn::{PathArguments, ReceiverKind, Result, ReturnType, Safety, Stmt, Type};

pub fn expand(function: ItemFn) -> Result<TokenStream> {
    let ItemFn {
        attrs,
        vis,
        sig,
        block,
        ..
    } = function;
    let cant = |what: &dyn Spanned, why: &str| Err(Error::new(what.span(), why));

    if let Safety::Unsafe(unsafety) = &sig.safety {
        return cant(unsafety, "a component can't be `unsafe`");
    }
    let ReturnType::Type(_, output) = &sig.output else {
        return cant(&sig, "a component has to return an `Html`");
    };

    let cx_lifetime = Lifetime::new("'cx", Span::call_site());
    let mut generics = sig.generics.clone();
    // What a component is given ends up in an `Html<'cx>`, so all of it has
    // to live that long.
    for param in &mut generics.params {
        match param {
            GenericParam::Lifetime(param) if param.lifetime == cx_lifetime => {
                return cant(
                    param,
                    "`'cx` is what a component names the scope's lifetime",
                );
            }
            GenericParam::Lifetime(param) => param.bounds.push(cx_lifetime.clone()),
            GenericParam::Type(param) => param.bounds.push(parse_quote!(#cx_lifetime)),
            GenericParam::Const(_) => {}
        }
    }
    generics.params.insert(0, parse_quote!(#cx_lifetime));
    let (_, _, where_clause) = generics.split_for_impl();
    let generics = &generics;

    let mut inputs = sig.inputs.iter().peekable();
    // A method is called on `self`, and a function by its name.
    let (receiver, on_self) = match inputs.peek() {
        Some(FnArg::Receiver(receiver)) => {
            let taken = match &receiver.kind {
                ReceiverKind::Value if receiver.mutability.is_none() => quote!(self,),
                ReceiverKind::Reference(_, _, None) => quote!(&#cx_lifetime self,),
                _ => return cant(receiver, "a component can only take `self` or `&self`"),
            };
            let receiver = taken;
            inputs.next();
            (Some(receiver), Some(quote!(self.)))
        }
        _ => (None, None),
    };

    let context_message = "the first parameter of a component is its context, like `cx: &Scope`";
    let Some(FnArg::Typed(context)) = inputs.next() else {
        return cant(&sig.inputs, context_message);
    };
    let (Pat::Ident(context_name), Type::Reference(_)) = (&*context.pat, &*context.ty) else {
        return cant(context, context_message);
    };
    let context_name = &context_name.ident;
    let mut context_type = (*context.ty).clone();
    Elided(&cx_lifetime).visit_type_mut(&mut context_type);

    let (mut patterns, mut types, mut names) = (Vec::new(), Vec::new(), Vec::new());
    for (i, input) in inputs.enumerate() {
        let FnArg::Typed(input) = input else {
            return cant(input, "`self` has to come first");
        };
        let mut ty = (*input.ty).clone();
        Elided(&cx_lifetime).visit_type_mut(&mut ty);
        patterns.push(&input.pat);
        types.push(ty);
        names.push(format_ident!("__gaud_arg{i}"));
    }

    let name = &sig.ident;
    let (docs, attrs): (Vec<&Attribute>, Vec<&Attribute>) =
        attrs.iter().partition(|attr| attr.path().is_ident("doc"));
    // The type is kept as it was written, so that it counts as a use of
    // what the `Html` in it was imported as.
    let mut html = (**output).clone();
    Elided(&cx_lifetime).visit_type_mut(&mut html);
    let asyncness = &sig.asyncness;
    let template = format_ident!("__gaud_component_{name}");
    let returns_template = quote! {
        impl ::core::ops::Fn(&mut ::gaud::Buffer)
            + ::core::marker::Send
            + ::core::marker::Sync
            + #cx_lifetime
    };
    let mut body = *block;

    if asyncness.is_none()
        && let Some(code) = only_template(&mut body)?
    {
        // The usual case, where the body ends in the one template it has.
        // The statements before it are run by the function that gives the
        // template, which the other one calls.
        let statements = &body.stmts;
        return Ok(quote! {
            #(#docs)*
            #(#attrs)*
            #[inline]
            #vis fn #name #generics(
                #receiver
                #context_name: #context_type,
                #(#names: #types,)*
            ) -> #html #where_clause {
                ::gaud::Scope::template(
                    <_ as ::gaud::__private::Hand<::gaud::Scope>>::hand(#context_name),
                    #on_self #template(#context_name, #(#names,)*),
                )
            }

            #(#attrs)*
            #[doc(hidden)]
            #[allow(non_snake_case, unused_braces, unused_variables)]
            #vis fn #template #generics(
                #receiver
                #context_name: #context_type,
                #(#patterns: #types,)*
            ) -> #returns_template #where_clause {
                #(#statements)*
                #code
            }
        });
    }

    // Otherwise the body picks between several templates, gets its `Html`
    // from somewhere else, or it's `async`. The function is left as it is,
    // and what it returns is rendered where the component is used in place.
    let value = quote! {
        #(#docs)*
        #(#attrs)*
        #vis #asyncness fn #name #generics(
            #receiver
            #context_name: #context_type,
            #(#patterns: #types,)*
        ) -> #html #where_clause #body
    };
    if asyncness.is_some() {
        // A template can't wait for anything, so there's nothing for one to
        // call. The `Html` is awaited outside of a template and then put in.
        return Ok(value);
    }
    Ok(quote! {
        #value

        #(#attrs)*
        #[doc(hidden)]
        #[allow(non_snake_case)]
        #vis fn #template #generics(
            #receiver
            #context_name: #context_type,
            #(#names: #types,)*
        ) -> #returns_template #where_clause {
            let __gaud_html = #on_self #name(#context_name, #(#names,)*);
            move |__gaud_buf: &mut ::gaud::Buffer| {
                ::gaud::Render::render_to(&__gaud_html, __gaud_buf)
            }
        }
    })
}

/// Gives every lifetime that was left out the lifetime of the scope, and
/// does the same for an `Html`, `LazyText` or `Node` that was written
/// without one.
struct Elided<'a>(&'a Lifetime);

impl VisitMut for Elided<'_> {
    fn visit_type_reference_mut(&mut self, reference: &mut syn::TypeReference) {
        reference.lifetime.get_or_insert_with(|| self.0.clone());
        visit_mut::visit_type_reference_mut(self, reference);
    }

    fn visit_lifetime_mut(&mut self, lifetime: &mut Lifetime) {
        if lifetime.ident == "_" {
            *lifetime = self.0.clone();
        }
    }

    fn visit_type_path_mut(&mut self, path: &mut syn::TypePath) {
        if path.qself.is_none()
            && let Some(last) = path.path.segments.last_mut()
            && ["Html", "LazyText", "Node"]
                .iter()
                .any(|name| last.ident == name)
            && last.arguments.is_none()
        {
            let lifetime = self.0;
            last.arguments = PathArguments::AngleBracketed(parse_quote!(<#lifetime>));
        }
        visit_mut::visit_type_path_mut(self, path);
    }

    // The lifetimes left out in the arguments of a function type are its
    // own, so they're left alone.
    fn visit_type_fn_ptr_mut(&mut self, _: &mut syn::TypeFnPtr) {}
    fn visit_parenthesized_generic_arguments_mut(
        &mut self,
        _: &mut syn::ParenthesizedGenericArguments,
    ) {
    }
}

/// If `body` ends in a template and returns nowhere else, takes the template
/// off its end and returns an expression for the closure that renders it.
fn only_template(body: &mut Block) -> Result<Option<TokenStream>> {
    let mac = match body.stmts.last() {
        Some(Stmt::Expr(Expr::Macro(tail), None)) if is_html(&tail.mac) => &tail.mac,
        // A macro with braces at the end of a block is a statement.
        Some(Stmt::Macro(tail)) if tail.semi_token.is_none() && is_html(&tail.mac) => &tail.mac,
        _ => return Ok(None),
    };
    let fragment: Fragment = mac.parse_body()?;
    let closure = generate::template(&fragment)?;
    // The macro is still named, so that it counts as used where it was
    // imported.
    let path = &mac.path;
    let code = quote!({
        #[allow(unused_imports)]
        use #path as _;
        #closure
    });

    let mut returns = Returns(false);
    returns.visit_block_mut(body);
    if returns.0 {
        return Ok(None);
    }
    body.stmts.pop();
    Ok(Some(code))
}

/// Finds out whether a body has a `return` with a value in it.
struct Returns(bool);

impl VisitMut for Returns {
    fn visit_expr_return_mut(&mut self, ret: &mut syn::ExprReturn) {
        self.0 |= ret.expr.is_some();
    }

    // A `return` in any of these doesn't return from the component.
    fn visit_expr_closure_mut(&mut self, _: &mut syn::ExprClosure) {}
    fn visit_expr_async_mut(&mut self, _: &mut syn::ExprAsync) {}
    fn visit_item_mut(&mut self, _: &mut syn::Item) {}
}

fn is_html(mac: &Macro) -> bool {
    mac.path
        .segments
        .last()
        .is_some_and(|last| last.ident == "html")
}
