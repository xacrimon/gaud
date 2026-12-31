//! `#[component]`, which adds hidden functions next to the one it's on.
//!
//! Templates call `__gaud_component_name` for `@name(..)`. It takes a buffer
//! after the arguments and renders into it. The function itself returns an
//! `Html`, for when the component is needed as a value.
//!
//! The statements of a body have to run when the component is called, and not
//! when the `Html` it gave is rendered. So what's generated depends on what
//! there is to run:
//!
//! - A body that's only a template, with arguments that are `Copy`, has
//!   nothing that could be seen to run late. The hidden function is the
//!   template, and the `Html` is a closure that calls it.
//! - With statements or owned arguments, one more function runs the
//!   statements and returns the template as a closure. The other two share it,
//!   so the template is still compiled once.
//! - A body that picks between several templates is left as it is, and the
//!   hidden function renders the `Html` it returns.
//!
//! A component that can be given a block also gets `__gaud_takes_a_block_name`,
//! which renders it around a closure that the block is passed as.

use crate::ast::Fragment;
use crate::generate::{self, Halves};
use proc_macro2::{Ident, Span, TokenStream, TokenTree};
use quote::{format_ident, quote, quote_spanned};
use syn::parse::{Parse, ParseStream};
use syn::spanned::Spanned;
use syn::visit_mut::{self, VisitMut};
use syn::{Attribute, Error, FnArg, GenericArgument, GenericParam, Lifetime, Macro, Pat};
use syn::{PathArguments, ReceiverKind, Result, ReturnType, Safety, Signature, Type, Visibility};
use syn::{braced, parse_quote};

/// The function that `#[component]` is on.
///
/// The body is left as tokens. Parsing it takes longer than everything else
/// that's done here, and all we need from it is the template at its end.
pub struct Component {
    attrs: Vec<Attribute>,
    vis: Visibility,
    sig: Signature,
    body: TokenStream,
}

impl Parse for Component {
    fn parse(input: ParseStream) -> Result<Self> {
        let attrs = input.call(Attribute::parse_outer)?;
        let (vis, sig) = (input.parse()?, input.parse()?);
        let body;
        braced!(body in input);
        Ok(Component {
            attrs,
            vis,
            sig,
            body: body.parse()?,
        })
    }
}

/// A parameter after the context.
struct Param {
    /// What it's called or taken apart as by the body.
    pattern: Pat,
    /// What the functions that only pass it along call it.
    name: Ident,
    ty: Type,
}

/// What the generated functions have in common.
struct Parts {
    docs: Vec<Attribute>,
    attrs: Vec<Attribute>,
    vis: Visibility,
    name: Ident,
    generics: syn::Generics,
    /// `self,` or `&'cx self,` for a method.
    receiver: Option<TokenStream>,
    context: Ident,
    context_type: Type,
    params: Vec<Param>,
    /// The return type, which is an `Html`.
    html: Type,
    body: TokenStream,
}

pub fn expand(component: Component) -> Result<TokenStream> {
    let is_async = component.sig.asyncness.is_some();
    let is_owned = component.sig.receiver().is_some_and(by_value);
    let parts = Parts::new(component)?;
    if is_async {
        // A template can't wait for anything, so there's nothing for one to
        // call. The `Html` is awaited outside of a template and then put in.
        let asyncness = Some(quote!(async));
        return Ok(parts.as_written(asyncness));
    }

    let Some(tail) = Tail::of(&parts.body)? else {
        return Ok(parts.expand_value());
    };
    let can_be_lent = |param: &Param| is_html(&param.ty) || is_copy(&param.ty);
    if tail.statements.is_empty() && !is_owned && parts.params.iter().all(can_be_lent) {
        parts.expand_function(&tail)
    } else {
        parts.expand_closure(&tail)
    }
}

impl Parts {
    fn new(component: Component) -> Result<Parts> {
        let Component {
            attrs,
            vis,
            sig,
            body,
        } = component;
        let cant = |what: &dyn Spanned, why: &str| Err(Error::new(what.span(), why));

        if let Safety::Unsafe(unsafety) = &sig.safety {
            return cant(unsafety, "a component can't be `unsafe`");
        }
        let ReturnType::Type(_, output) = &sig.output else {
            return cant(&sig, "a component has to return an `Html`");
        };

        // Signatures are made of tokens that are where the user's function
        // is. The macro's own spans change whenever a line is added above it,
        // and then everything that calls the component is checked again.
        let at = sig.ident.span();
        let cx_lifetime = Lifetime::new("'cx", at);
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

        let mut inputs = sig.inputs.iter().peekable();
        let mut receiver = None;
        if let Some(FnArg::Receiver(this)) = inputs.peek() {
            receiver = Some(match &this.kind {
                ReceiverKind::Value if this.mutability.is_none() => quote_spanned!(at=> self,),
                ReceiverKind::Reference(_, _, None) => quote_spanned!(at=> &#cx_lifetime self,),
                _ => return cant(this, "a component can only take `self` or `&self`"),
            });
            inputs.next();
        }

        let context_message =
            "the first parameter of a component is its context, like `cx: &Scope`";
        let Some(FnArg::Typed(context)) = inputs.next() else {
            return cant(&sig.inputs, context_message);
        };
        let (Pat::Ident(name), Type::Reference(_)) = (&*context.pat, &*context.ty) else {
            return cant(context, context_message);
        };
        let context_name = name.ident.clone();
        let elided = |ty: &Type| {
            let mut ty = ty.clone();
            Elided(&cx_lifetime).visit_type_mut(&mut ty);
            ty
        };

        let mut params = Vec::new();
        for (i, input) in inputs.enumerate() {
            let FnArg::Typed(input) = input else {
                return cant(input, "`self` has to come first");
            };
            params.push(Param {
                pattern: (*input.pat).clone(),
                name: format_ident!("__gaud_arg{i}", span = at),
                ty: elided(&input.ty),
            });
        }

        let (docs, attrs) = attrs
            .into_iter()
            .partition(|attr| attr.path().is_ident("doc"));
        Ok(Parts {
            docs,
            attrs,
            vis,
            generics,
            receiver,
            context: context_name,
            context_type: elided(&context.ty),
            params,
            // The type is kept as it was written, so that it counts as a use of
            // what the `Html` in it was imported as.
            html: elided(output),
            body,
            name: sig.ident,
        })
    }

    fn at(&self) -> Span {
        self.name.span()
    }

    /// Returns the name of one of the hidden functions.
    fn hidden(&self, what: &str) -> Ident {
        format_ident!("__gaud_{what}_{}", self.name)
    }

    /// Returns `self.` for a method, as that's what its functions are called on.
    fn on_self(&self) -> Option<TokenStream> {
        let at = self.at();
        self.receiver.as_ref().map(|_| quote_spanned!(at=> self.))
    }

    /// The parameters of a function that only passes them along.
    fn passed(params: &[Param]) -> TokenStream {
        let (names, types) = (params.iter().map(|p| &p.name), params.iter().map(|p| &p.ty));
        quote!(#(#names: #types,)*)
    }

    /// The parameters of the function that the body is in.
    fn taken(params: &[Param]) -> TokenStream {
        let (patterns, types) = (
            params.iter().map(|p| &p.pattern),
            params.iter().map(|p| &p.ty),
        );
        quote!(#(#patterns: #types,)*)
    }

    fn names(params: &[Param]) -> TokenStream {
        let names = params.iter().map(|param| &param.name);
        quote!(#(#names,)*)
    }

    /// Returns an `#[inline]`, unless the component has one of its own.
    fn inline(&self, how: TokenStream) -> Option<TokenStream> {
        let is_inline = |attr: &Attribute| attr.path().is_ident("inline");
        (!self.attrs.iter().any(is_inline)).then(|| quote!(#[inline #how]))
    }

    /// Returns a function that takes the receiver and the context, then `params`.
    fn function(
        &self,
        name: &Ident,
        params: TokenStream,
        output: Option<TokenStream>,
        body: TokenStream,
    ) -> TokenStream {
        let Parts {
            attrs,
            vis,
            generics,
            receiver,
            context,
            context_type,
            ..
        } = self;
        let where_clause = &generics.where_clause;
        quote_spanned! {self.at()=>
            #(#attrs)*
            #vis fn #name #generics(
                #receiver
                #context: #context_type,
                #params
            ) #output #where_clause { #body }
        }
    }

    /// Does what [`function`](Parts::function) does for one that renders
    /// into a buffer.
    fn renderer(&self, name: &Ident, params: TokenStream, body: TokenStream) -> TokenStream {
        let at = self.at();
        let params = quote_spanned!(at=> #params __gaud_buf: &mut ::gaud::Buffer,);
        let function = self.function(name, params, None, body);
        // Left to itself the compiler copies a template into some of what
        // calls it, which adds up to more than the calls do.
        let inline = self.inline(quote!((never)));
        let allow = allow();
        quote! {
            #inline
            #[doc(hidden)]
            #allow
            #function
        }
    }

    /// Returns the function that gives an `Html`, with `closure` as what
    /// renders it. `keep` is the function of the scope that takes that.
    fn value(&self, keep: &str, closure: TokenStream) -> TokenStream {
        let Parts {
            docs,
            context,
            html,
            ..
        } = self;
        let at = self.at();
        let keep = Ident::new(keep, at);
        let body = quote_spanned! {at=>
            ::gaud::Scope::#keep(
                <_ as ::gaud::__private::Hand<::gaud::Scope>>::hand(#context),
                #closure,
            )
        };
        let output = Some(quote_spanned!(at=> -> #html));
        let function = self.function(&self.name, Parts::passed(&self.params), output, body);
        let inline = self.inline(quote!());
        let allow = allow();
        quote! {
            #(#docs)*
            #inline
            #allow
            #function
        }
    }

    /// Returns the function the way the user wrote it, apart from lifetimes.
    fn as_written(&self, asyncness: Option<TokenStream>) -> TokenStream {
        let Parts {
            docs,
            attrs,
            vis,
            name,
            generics,
            receiver,
            context,
            context_type,
            html,
            body,
            ..
        } = self;
        let params = Parts::taken(&self.params);
        let where_clause = &generics.where_clause;
        quote_spanned! {self.at()=>
            #(#docs)*
            #[allow(clippy::elidable_lifetime_names, clippy::needless_lifetimes)]
            #(#attrs)*
            #vis #asyncness fn #name #generics(
                #receiver
                #context: #context_type,
                #params
            ) -> #html #where_clause { #body }
        }
    }

    /// Expands a component that's only a template.
    fn expand_function(&self, tail: &Tail) -> Result<TokenStream> {
        let at = self.at();
        let (component, context, on_self) =
            (self.hidden("component"), &self.context, self.on_self());

        // An `Html` can be rendered more than once, so what it was given is
        // lent out every time.
        let lent = self.params.iter().map(|Param { name, ty, .. }| match ty {
            Type::Reference(_) => quote!(#name),
            _ if is_option_of(ty, is_owned_html) => {
                quote_spanned!(at=> #name.as_ref().map(::gaud::Html::by_ref))
            }
            _ if is_owned_html(ty) => quote_spanned!(at=> #name.by_ref()),
            _ => quote!(#name),
        });
        let value = self.value(
            "html",
            quote_spanned! {at=>
                move |__gaud_buf: &mut ::gaud::Buffer| {
                    #on_self #component(#context, #(#lent,)* __gaud_buf)
                }
            },
        );

        let Some((block, given, Halves { before, after })) = self.halves(tail) else {
            let render = tail.render()?;
            let component = self.renderer(&component, Parts::taken(&self.params), render);
            let around = self.around_record();
            return Ok(quote!(#value #component #around));
        };

        // What comes before the block is a function that's shared by the two
        // ways to call this. The code of the block stays where it was written.
        let open = self.hidden("open");
        let names = Parts::names(given);
        let opened = quote_spanned!(at=> #on_self #open(#context, #names __gaud_buf););
        let before = self.renderer(&open, Parts::taken(given), before);
        let block_name = &block.name;
        let whole = self.renderer(
            &component,
            Parts::passed(&self.params),
            quote_spanned! {at=>
                #opened
                ::gaud::Render::render_to(&#block_name, __gaud_buf);
                #after
            },
        );
        let around = self.around(quote_spanned! {at=>
            #opened
            __gaud_block(__gaud_buf);
            #after
        });
        Ok(quote!(#value #before #whole #around))
    }

    /// Expands a component that has statements to run or arguments to own.
    fn expand_closure(&self, tail: &Tail) -> Result<TokenStream> {
        let at = self.at();
        let (template, context, on_self) = (self.hidden("template"), &self.context, self.on_self());
        let names = Parts::names(&self.params);
        let closure = quote_spanned!(at=> #on_self #template(#context, #names));

        let value = self.value("template", closure.clone());
        let component = self.renderer(
            &self.hidden("component"),
            Parts::passed(&self.params),
            quote_spanned!(at=> ::gaud::__private::call(&#closure, __gaud_buf)),
        );
        let around = self.around_record();

        let returned = quote_spanned! {at=>
            -> impl ::core::ops::Fn(&mut ::gaud::Buffer)
                + ::core::marker::Send
                + ::core::marker::Sync
                + 'cx
        };
        let (statements, code) = (&tail.statements, tail.closure()?);
        let allow = allow();
        let template = self.function(
            &template,
            Parts::taken(&self.params),
            Some(returned),
            quote!(#statements #code),
        );
        Ok(quote! {
            #value
            #component
            #around
            #[doc(hidden)]
            #allow
            #template
        })
    }

    /// Expands a component that gets its `Html` from more than one place.
    fn expand_value(&self) -> TokenStream {
        let (name, context, on_self) = (&self.name, &self.context, self.on_self());
        let names = Parts::names(&self.params);
        let value = self.as_written(None);
        let component = self.renderer(
            &self.hidden("component"),
            Parts::passed(&self.params),
            quote_spanned! {self.at()=>
                ::gaud::Render::render_to(&#on_self #name(#context, #names), __gaud_buf)
            },
        );
        let around = self.around_record();
        quote!(#value #component #around)
    }

    /// Splits the last parameter off if it's one that takes a block.
    fn block(&self) -> Option<(&Param, &[Param])> {
        let (block, given) = self.params.split_last()?;
        is_html(&block.ty).then_some((block, given))
    }

    /// Returns the parameter that the block goes in and those before it, with
    /// the code that goes around it if the template can be split there.
    fn halves(&self, tail: &Tail) -> Option<(&Param, &[Param], Halves)> {
        let (block, given) = self.block()?;
        let Pat::Ident(pattern) = &block.pattern else {
            return None;
        };
        // It's put in once, so nothing else looks at it.
        if count(self.body.clone(), &pattern.ident) != 1 {
            return None;
        }
        let mut halves = generate::halves(&tail.fragment, &pattern.ident)?;
        halves.before = tail.with_macro_used(halves.before);
        Some((block, given, halves))
    }

    /// Returns the function that renders this around a block, which it's
    /// given as `__gaud_block`.
    fn around(&self, body: TokenStream) -> Option<TokenStream> {
        let (_, given) = self.block()?;
        let given = Parts::passed(given);
        let at = self.at();
        let params = quote_spanned! {at=>
            #given
            __gaud_block: impl ::core::ops::Fn(&mut ::gaud::Buffer)
                + ::core::marker::Send
                + ::core::marker::Sync,
            __gaud_buf: &mut ::gaud::Buffer,
        };
        let function = self.function(&self.hidden("takes_a_block"), params, None, body);
        // This is compiled again for every block, so nothing of it should be
        // left as a function.
        let inline = self.inline(quote!((always)));
        let allow = allow();
        Some(quote! {
            #inline
            #[doc(hidden)]
            #allow
            #function
        })
    }

    /// Does what [`around`](Parts::around) does by passing the block as an
    /// `Html`, for a template that can't be split.
    fn around_record(&self) -> Option<TokenStream> {
        let (_, given) = self.block()?;
        let (component, context, on_self) =
            (self.hidden("component"), &self.context, self.on_self());
        let names = Parts::names(given);
        self.around(quote_spanned! {self.at()=>
            #on_self #component(
                #context,
                #names
                ::gaud::__private::FromBlock::from_block(
                    &::gaud::__private::Record::new(__gaud_block).html()
                ),
                __gaud_buf,
            )
        })
    }
}

/// Returns the attribute that turns off what lints would say about our side of
/// a function.
///
/// They take it for something the user wrote, because of where its tokens
/// are. The user's own code is in there as well, so it's only these.
fn allow() -> TokenStream {
    quote! {
        #[allow(
            non_snake_case, dead_code, unused_braces, unused_variables,
            clippy::elidable_lifetime_names, clippy::inline_always,
            clippy::needless_lifetimes, clippy::needless_pass_by_value,
            clippy::too_many_arguments
        )]
    }
}

/// A body that ends in a template and returns nowhere else.
struct Tail {
    statements: TokenStream,
    /// The macro as it was named, like `html` or `gaud::html`.
    macro_path: syn::Path,
    fragment: Fragment,
}

impl Tail {
    fn of(body: &TokenStream) -> Result<Option<Tail>> {
        let tokens: Vec<TokenTree> = body.clone().into_iter().collect();
        let Some(start) = last_html(&tokens) else {
            return Ok(None);
        };
        // This also finds a `return` in a closure, which wouldn't matter.
        if count(body.clone(), &Ident::new("return", Span::call_site())) > 0 {
            return Ok(None);
        }
        let stream = |tokens: &[TokenTree]| tokens.iter().cloned().collect::<TokenStream>();
        let template: Macro = syn::parse2(stream(&tokens[start..]))?;
        Ok(Some(Tail {
            statements: stream(&tokens[..start]),
            fragment: template.parse_body()?,
            macro_path: template.path,
        }))
    }

    /// Returns the code that renders the template into `__gaud_buf`.
    fn render(&self) -> Result<TokenStream> {
        Ok(self.with_macro_used(generate::render(&self.fragment)?))
    }

    /// Returns an expression for the template as a closure.
    fn closure(&self) -> Result<TokenStream> {
        Ok(self.with_macro_used(generate::template(&self.fragment)?))
    }

    /// Names the macro next to `code`, so that it counts as used where it
    /// was imported.
    fn with_macro_used(&self, code: TokenStream) -> TokenStream {
        let path = &self.macro_path;
        quote!({
            #[allow(unused_imports)]
            use #path as _;
            #code
        })
    }
}

/// Returns where the `html!` that `tokens` end in starts, if it's an
/// expression of its own.
fn last_html(tokens: &[TokenTree]) -> Option<usize> {
    let is = |token: &TokenTree, c| matches!(token, TokenTree::Punct(p) if p.as_char() == c);
    let [before @ .., bang, TokenTree::Group(_)] = tokens else {
        return None;
    };
    let [path @ .., TokenTree::Ident(name)] = before else {
        return None;
    };
    if !is(bang, '!') || name != "html" {
        return None;
    }
    let mut path = path;
    while let [rest @ .., a, b] = path
        && is(a, ':')
        && is(b, ':')
    {
        path = match rest {
            [rest @ .., TokenTree::Ident(_)] => rest,
            rest => rest,
        };
    }
    let ends_statement = match path.last() {
        None => true,
        Some(TokenTree::Group(group)) => group.delimiter() == proc_macro2::Delimiter::Brace,
        Some(token) => is(token, ';'),
    };
    ends_statement.then_some(path.len())
}

/// Counts how often `ident` is written in `tokens`.
fn count(tokens: TokenStream, ident: &Ident) -> usize {
    tokens
        .into_iter()
        .map(|token| match token {
            TokenTree::Group(group) => count(group.stream(), ident),
            TokenTree::Ident(found) => usize::from(found == *ident),
            _ => 0,
        })
        .sum()
}

fn by_value(receiver: &syn::Receiver) -> bool {
    matches!(receiver.kind, ReceiverKind::Value)
}

/// Whether `ty` is named `name`, and what its first type argument is.
fn named<'a>(ty: &'a Type, name: &str) -> Option<Option<&'a Type>> {
    let Type::Path(path) = ty else {
        return None;
    };
    let last = path.path.segments.last()?;
    if last.ident != name {
        return None;
    }
    let PathArguments::AngleBracketed(arguments) = &last.arguments else {
        return Some(None);
    };
    Some(arguments.args.iter().find_map(|argument| match argument {
        GenericArgument::Type(ty) => Some(ty),
        _ => None,
    }))
}

fn is_option_of(ty: &Type, is: fn(&Type) -> bool) -> bool {
    matches!(named(ty, "Option"), Some(Some(inner)) if is(inner))
}

fn is_owned_html(ty: &Type) -> bool {
    named(ty, "Html").is_some()
}

/// Whether `ty` is an `Html` or a reference to one, or an `Option` of either,
/// which are the types that a block can be passed as.
fn is_html(ty: &Type) -> bool {
    fn is_one(ty: &Type) -> bool {
        match ty {
            Type::Reference(reference) => is_owned_html(&reference.elem),
            _ => is_owned_html(ty),
        }
    }
    is_one(ty) || is_option_of(ty, is_one)
}

/// Whether `ty` can be seen to be `Copy` from how it's written. A type that
/// we don't know is taken to be owned, which is always correct.
fn is_copy(ty: &Type) -> bool {
    const PRIMITIVES: [&str; 16] = [
        "bool", "char", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64",
        "i128", "isize", "f32", "f64",
    ];
    match ty {
        Type::Reference(reference) => reference.mutability.is_none(),
        Type::Tuple(tuple) => tuple.elems.iter().all(is_copy),
        Type::FnPtr(_) => true,
        // These two are references.
        Type::Path(_) if named(ty, "LazyText").is_some() || named(ty, "Node").is_some() => true,
        Type::Path(path) => {
            let is_primitive = |ident: &Ident| PRIMITIVES.iter().any(|name| ident == name);
            path.path.get_ident().is_some_and(is_primitive) || is_option_of(ty, is_copy)
        }
        _ => false,
    }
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
