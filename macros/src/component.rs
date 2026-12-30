//! `#[component]`, which turns one function into the two that a component is
//! made of.
//!
//! The first keeps the name and returns an `Html`, for when the component is
//! needed as a value. The second is what templates call for `@name(..)`. It
//! runs the statements of the body and returns the template as a closure,
//! which the template that called it renders right away. The first puts
//! that same closure into the scope, so the template is only compiled once.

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
    if matches!(sig.output, ReturnType::Default) {
        return cant(&sig, "a component has to return an `Html`");
    }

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
    let html = quote!(::gaud::Html<#cx_lifetime>);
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
                let __gaud_cx = #context_name;
                #(#statements)*
                move |__gaud_buf: &mut ::gaud::Buffer| #code
            }
        });
    }

    // Otherwise the body picks between several templates, or it's `async`.
    // Each template in it is made into an `Html`, and that's what's rendered
    // where the component is used in place.
    let mut returns = Returns::default();
    returns.visit_block_mut(&mut body);
    if let Some(err) = returns.error {
        return Err(err);
    }
    value_of_tail(&mut body)?;
    let statements = &body.stmts;
    let value = quote! {
        #(#docs)*
        #(#attrs)*
        #[allow(unused_braces)]
        #vis #asyncness fn #name #generics(
            #receiver
            #context_name: #context_type,
            #(#patterns: #types,)*
        ) -> #html #where_clause {
            let __gaud_cx = #context_name;
            #(#statements)*
        }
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
/// does the same for an `Html` that was written without one.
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
            && last.ident == "Html"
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
/// off its end and returns the code that renders it.
fn only_template(body: &mut Block) -> Result<Option<TokenStream>> {
    let mac = match body.stmts.last() {
        Some(Stmt::Expr(Expr::Macro(tail), None)) if is_html(&tail.mac) => &tail.mac,
        // A macro with braces at the end of a block is a statement.
        Some(Stmt::Macro(tail)) if tail.semi_token.is_none() && is_html(&tail.mac) => &tail.mac,
        _ => return Ok(None),
    };
    let fragment: Fragment = mac.parse_body()?;
    let code = named(mac, generate::component_body(&fragment.template));

    let mut returns = Returns {
        rewrite: false,
        ..Returns::default()
    };
    returns.visit_block_mut(body);
    if returns.found {
        return Ok(None);
    }
    body.stmts.pop();
    Ok(Some(code))
}

/// Finds every `return html` in a body, and turns the template of each into
/// an `Html` unless it's told not to.
struct Returns {
    rewrite: bool,
    found: bool,
    /// The first error that rewriting one of them ran into.
    error: Option<Error>,
}

impl Default for Returns {
    fn default() -> Self {
        Returns {
            rewrite: true,
            found: false,
            error: None,
        }
    }
}

impl VisitMut for Returns {
    fn visit_expr_return_mut(&mut self, ret: &mut syn::ExprReturn) {
        let Some(value) = &mut ret.expr else { return };
        self.found = true;
        if self.rewrite
            && let Err(err) = value_of(value)
        {
            self.error.get_or_insert(err);
        }
    }

    // A `return` in any of these doesn't return from the component.
    fn visit_expr_closure_mut(&mut self, _: &mut syn::ExprClosure) {}
    fn visit_expr_async_mut(&mut self, _: &mut syn::ExprAsync) {}
    fn visit_item_mut(&mut self, _: &mut syn::Item) {}
}

/// Rewrites the templates that `block` can end with into the `Html` of each.
fn value_of_tail(block: &mut Block) -> Result<()> {
    match block.stmts.last_mut() {
        Some(Stmt::Expr(tail, None)) => value_of(tail),
        // A macro with braces at the end of a block is a statement.
        Some(Stmt::Macro(statement))
            if statement.semi_token.is_none() && is_html(&statement.mac) =>
        {
            let html = html(&statement.mac)?;
            *block.stmts.last_mut().unwrap() = Stmt::Expr(Expr::Verbatim(html), None);
            Ok(())
        }
        // This is a block that ends in something like a `return`.
        Some(Stmt::Expr(_, Some(_))) => Ok(()),
        _ => Err(Error::new(
            block.span(),
            "this has to end with the `Html` that the component returns",
        )),
    }
}

/// Rewrites the templates that the value of an expression can be into the
/// `Html` of each. Anything else is taken to be an `Html` already.
fn value_of(value: &mut Expr) -> Result<()> {
    match value {
        Expr::Macro(mac) if is_html(&mac.mac) => *value = Expr::Verbatim(html(&mac.mac)?),
        Expr::Paren(paren) => value_of(&mut paren.expr)?,
        Expr::Group(group) => value_of(&mut group.expr)?,
        Expr::Block(block) if block.label.is_none() => value_of_tail(&mut block.block)?,
        Expr::If(conditional) => {
            value_of_tail(&mut conditional.then_branch)?;
            match &mut conditional.else_branch {
                Some((_, otherwise)) => value_of(otherwise)?,
                None => return Err(Error::new(conditional.span(), "this needs an `else`")),
            }
        }
        Expr::Match(matching) => {
            for arm in &mut matching.arms {
                value_of(&mut arm.body)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn is_html(mac: &Macro) -> bool {
    mac.path
        .segments
        .last()
        .is_some_and(|last| last.ident == "html")
}

/// Returns an expression for the `Html` of the template of an `html!`.
fn html(mac: &Macro) -> Result<TokenStream> {
    // A scope is allowed here but not needed, as the component has its own.
    let fragment: Fragment = mac.parse_body()?;
    Ok(named(mac, generate::html_in_context(&fragment.template)))
}

/// Wraps what an `html!` was turned into so that the macro is still named,
/// which makes it count as used where it was imported.
fn named(mac: &Macro, code: TokenStream) -> TokenStream {
    let path = &mac.path;
    quote!({
        #[allow(unused_imports)]
        use #path as _;
        #code
    })
}
