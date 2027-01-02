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
//!   hidden function renders the `Html` it returns. So is one that returns an
//!   `Option<Html>`, which is rendered if there is one.
//!
//! A component that can be given a block also gets `__gaud_takes_a_block_name`,
//! which renders it around a closure that the block is passed as.
//!
//! A template doesn't know where among the parameters an `Attrs` is. So a
//! component that takes one has those two as `__gaud_placed_..`, and what
//! templates call only passes along to them. `@name(..)` goes to functions
//! without the `Attrs`, and `@name[..](..)` to `__gaud_attrs_..`, which take it
//! first.

use crate::ast::Fragment;
use crate::generate;
use crate::tokens::{Code, Error, Input, Result, Tokens};
use crate::tokens::{is_group, is_ident, is_punct, len_until};
use proc_macro::{Delimiter, Group, Ident, Punct, Spacing, Span, TokenStream, TokenTree};

/// The function that `#[component]` is on.
struct Component {
    docs: Tokens,
    attrs: Tokens,
    /// Whether there's an `#[inline]` among the attributes.
    is_inline: bool,
    vis: Tokens,
    is_async: bool,
    name: Ident,
    /// The parameters in the `<>`, which start with the lifetime of the scope.
    generics: Tokens,
    receiver: Option<Receiver>,
    /// Whether the receiver is a `mut self`.
    is_mut_self: bool,
    context: Ident,
    context_type: Tokens,
    params: Vec<Param>,
    /// Which of the parameters is an `Attrs`, if any.
    spread: Option<usize>,
    /// The return type, which is an `Html`, or an `Option` or `Result` of
    /// one.
    html: Tokens,
    where_clause: Tokens,
    body: Group,
}

#[derive(Clone, Copy, PartialEq)]
enum Receiver {
    Value,
    Reference,
}

/// A parameter after the context.
#[derive(Clone)]
struct Param {
    /// What it's called or taken apart as by the body.
    pattern: Tokens,
    /// What the functions that only pass it along call it.
    name: Ident,
    ty: Tokens,
}

pub fn expand(input: Input) -> Result<Code> {
    let component = Component::parse(input)?;
    let mut code = Code::default();
    // A template can't wait for anything and has nowhere to hand an error,
    // so there's nothing for one to call. The `Html` is awaited or checked
    // outside of a template and then put in. Only a `Result` that's written
    // out is seen here, and an alias of one fails to be a `Returned`.
    let is_result = named(&component.html).is_some_and(|(name, _)| name == "Result");
    if component.is_async || is_result {
        component.as_written(&mut code);
        return Ok(code);
    }

    let Some(tail) = Tail::of(&component.body)? else {
        component.expand_value(&mut code);
        component.with_attrs(&mut code);
        return Ok(code);
    };
    let can_be_lent = |param: &Param| is_html(&param.ty) || is_copy(&param.ty);
    if tail.statements.is_empty()
        && component.receiver != Some(Receiver::Value)
        && component.params.iter().all(can_be_lent)
    {
        component.expand_function(&mut code, &tail)?;
    } else {
        component.expand_closure(&mut code, tail)?;
    }
    component.with_attrs(&mut code);
    Ok(code)
}

impl Component {
    fn parse(mut input: Input) -> Result<Component> {
        let (mut docs, mut attrs, mut is_inline) = (Tokens::new(), Tokens::new(), false);
        while input.is('#') {
            let hash = input.next();
            let Some(group) = input.eat_group(Delimiter::Bracket) else {
                return Err(input.error("expected `[`"));
            };
            let name = group.stream().into_iter().next();
            let is = |what| name.as_ref().is_some_and(|name| is_ident(name, what));
            is_inline |= is("inline");
            let list = if is("doc") { &mut docs } else { &mut attrs };
            list.extend(hash);
            list.push(group.into());
        }

        let mut vis = Tokens::new();
        if input.is_ident("pub") {
            vis.extend(input.next());
            vis.extend(input.eat_group(Delimiter::Parenthesis).map(TokenTree::from));
        }

        let is_async = input.eat_ident("async");
        for keyword in ["const", "unsafe", "extern"] {
            if input.is_ident(keyword) {
                let message = format!("a component can't be `{keyword}`");
                return Err(input.error(&message));
            }
        }
        if !input.eat_ident("fn") {
            return Err(input.error("expected `fn`, as only a function can be a component"));
        }
        let Some(TokenTree::Ident(name)) = input.next() else {
            return Err(input.error("expected the name of the component"));
        };

        // Signatures are made of tokens that are where the user's function
        // is. The macro's own spans change whenever a line is added above it,
        // and then everything that calls the component is checked again.
        let at = name.span();
        let generics = generics(&mut input, at)?;
        let Some(inputs) = input.eat_group(Delimiter::Parenthesis) else {
            return Err(input.error("expected the parameters of the component"));
        };
        if !(input.eat('-') && input.eat('>')) {
            return Err(Error::new(at, "a component has to return an `Html`"));
        }
        let is_body = |token: &TokenTree| is_group(token, Delimiter::Brace);
        let len = len_until(input.rest(), |token| {
            is_body(token) || is_ident(token, "where")
        });
        let html = elided(input.take(len), at);
        let len = len_until(input.rest(), is_body);
        let where_clause = input.take(len);
        let Some(body) = input.eat_group(Delimiter::Brace) else {
            return Err(input.error("expected the body of the component"));
        };

        let mut inputs = Input::of(&inputs);
        let (receiver, is_mut_self) = receiver(&mut inputs)?;
        let context_message =
            "the first parameter of a component is its context, like `cx: &Scope`";
        let context_at = inputs.span();
        let (context, context_type) = match parameter(&mut inputs) {
            Some((pattern, ty)) if ty.first().is_some_and(|token| is_punct(token, '&')) => {
                match &*pattern {
                    [token @ TokenTree::Ident(name)] if !is_ident(token, "_") => {
                        (name.clone(), elided(ty, at))
                    }
                    _ => return Err(Error::new(context_at, context_message)),
                }
            }
            _ => return Err(Error::new(context_at, context_message)),
        };

        let mut params = Vec::new();
        while !inputs.is_empty() {
            let is_self = inputs.is_ident("self");
            let start = inputs.span();
            let Some((pattern, ty)) = parameter(&mut inputs) else {
                let message = if is_self {
                    "`self` has to come first"
                } else {
                    "expected a parameter with its type, like `name: &str`"
                };
                return Err(Error::new(start, message));
            };
            let mut ty = elided(ty, at);
            // What an `impl Trait` stands for ends up in the `Html` as well.
            if ty.first().is_some_and(|token| is_ident(token, "impl")) {
                let mut bound = Code::default();
                bound.src(at, "+ 'cx");
                ty.extend(bound);
            }
            params.push(Param {
                pattern,
                name: Ident::new(&format!("__gaud_arg{}", params.len()), at),
                ty,
            });
        }

        let is_attrs = |param: &Param| named(&param.ty).is_some_and(|(name, _)| name == "Attrs");
        let mut spreads = (0..params.len()).filter(|&i| is_attrs(&params[i]));
        let spread = spreads.next();
        if spreads.next().is_some() {
            return Err(Error::new(at, "a component can only take one `Attrs`"));
        }
        // The block is what the last parameter is given, so an `Attrs` after
        // it would keep the component from taking one.
        if let [.., block, last] = &*params
            && is_attrs(last)
            && is_html(&block.ty)
        {
            let message = "the `Attrs` has to come before the parameter that takes the block";
            return Err(Error::new(at, message));
        }

        Ok(Component {
            docs,
            attrs,
            is_inline,
            vis,
            is_async,
            name,
            generics,
            receiver,
            is_mut_self,
            context,
            context_type,
            params,
            spread,
            html,
            where_clause,
            body,
        })
    }

    fn at(&self) -> Span {
        self.name.span()
    }

    /// Returns the name of one of the hidden functions.
    fn hidden(&self, what: &str) -> Ident {
        if self.spread.is_some() && matches!(what, "component" | "takes_a_block") {
            return generate::hidden(&format!("placed_{what}"), &self.name);
        }
        generate::hidden(what, &self.name)
    }

    /// Adds the functions that templates call for a component that takes an
    /// `Attrs`, with and without one to hand it.
    fn with_attrs(&self, code: &mut Code) {
        let Some(index) = self.spread else {
            return;
        };
        let at = self.at();
        let mut without = self.params.clone();
        let mut with = vec![without.remove(index)];
        with.extend(without.iter().cloned());

        for with_block in [false, true] {
            if with_block && self.block().is_none() {
                break;
            }
            // The block isn't one of the parameters, it comes after them.
            let params = self.params.len() - usize::from(with_block);
            let (what, last_params, last_args) = if with_block {
                ("takes_a_block", BLOCK_PARAMS, "__gaud_block, __gaud_buf")
            } else {
                ("component", BUFFER_PARAM, "__gaud_buf")
            };
            for (prefix, given) in [("", &without), ("attrs_", &with)] {
                let mut body = Code::default();
                self.call(&mut body, self.hidden(what), |code| {
                    for (i, param) in self.params[..params].iter().enumerate() {
                        if i == index && prefix.is_empty() {
                            code.src(at, "::gaud::Attrs::NONE");
                        } else {
                            code.push(param.name.clone());
                        }
                        code.src(at, ",");
                    }
                    code.src(at, last_args);
                });
                self.function(
                    code,
                    Function {
                        name: generate::hidden(&format!("{prefix}{what}"), &self.name),
                        is_hidden: true,
                        inline: "#[inline(always)] #[allow(clippy::inline_always)]",
                        params: Params::Passed(&given[..given.len() - usize::from(with_block)]),
                        last_params,
                        output: Code::default(),
                        body,
                    },
                );
            }
        }
    }

    /// Adds `function` with the attributes, receiver and context that all of
    /// them have.
    fn function(&self, code: &mut Code, function: Function) {
        let Function {
            name,
            is_hidden,
            inline,
            params,
            last_params,
            output,
            body,
        } = function;
        let (at, call_site) = (self.at(), Span::call_site());

        if is_hidden {
            code.src(call_site, "#[doc(hidden)]");
        } else {
            code.copy(&self.docs);
        }
        if !self.is_inline {
            code.src(call_site, inline);
        }
        let allow = self.allow(&name, is_hidden, params.of());
        if !allow.is_empty() {
            code.src(call_site, &format!("#[allow({allow})]"));
        }
        code.copy(&self.attrs);
        code.copy(&self.vis);
        code.src(at, if self.is_async { "async fn" } else { "fn" });
        code.push(name);
        code.copy(&self.generics);
        code.parens(at, |code| {
            match self.receiver {
                // Only the function with the user's code in it changes it.
                Some(Receiver::Value) if self.is_mut_self && params.is_written() => {
                    code.src(at, "mut self,");
                }
                Some(Receiver::Value) => code.src(at, "self,"),
                Some(Receiver::Reference) => code.src(at, "&'cx self,"),
                None => {}
            }
            code.push(self.context.clone());
            code.src(at, ":");
            code.copy(&self.context_type);
            code.src(at, ",");
            for param in params.of() {
                match params {
                    Params::Written(_) => code.copy(&param.pattern),
                    Params::Passed(_) => code.push(param.name.clone()),
                }
                code.src(at, ":");
                code.copy(&param.ty);
                code.src(at, ",");
            }
            code.src(at, last_params);
        });
        if !output.is_empty() {
            code.src(at, "->");
            code.extend(output);
        }
        code.copy(&self.where_clause);
        code.braces(at, |code| code.extend(body));
    }

    /// Returns the lints to turn off for a function.
    ///
    /// They take it for something that the user wrote, because of where its
    /// tokens are, and would complain about our side of it.
    fn allow(&self, name: &Ident, is_hidden: bool, params: &[Param]) -> String {
        let mut allow = String::new();
        if is_hidden {
            if name.to_string().contains(|c: char| c.is_uppercase()) {
                allow.push_str("non_snake_case,");
            }
            // The context, the buffer and a `self` come on top of these.
            if params.len() > 4 {
                allow.push_str("clippy::too_many_arguments,");
            }
            if params.iter().any(|param| owns_html(&param.ty)) {
                allow.push_str("clippy::needless_pass_by_value,");
            }
        } else {
            // It's not needed if the component is only used in templates.
            allow.push_str("dead_code,");
        }
        // A lifetime that's only there once could've been left out.
        let has_lifetime = |param: &Param| param.ty.iter().any(|token| is_punct(token, '\''));
        if self.receiver.is_none() && !params.iter().any(has_lifetime) {
            allow.push_str("clippy::elidable_lifetime_names, clippy::needless_lifetimes,");
        }
        allow
    }

    /// Adds one of the hidden functions, which renders into a buffer.
    fn renderer(&self, code: &mut Code, what: &str, params: Params, body: Code) {
        self.function(
            code,
            Function {
                name: self.hidden(what),
                is_hidden: true,
                // Left to itself the compiler copies a template into some of
                // what calls it, which adds up to more than the calls do.
                inline: "#[inline(never)]",
                params,
                last_params: BUFFER_PARAM,
                output: Code::default(),
                body,
            },
        );
    }

    /// Adds the function that gives an `Html`, with `closure` as what renders
    /// it. `keep` is the function of the scope that takes that.
    fn value(&self, code: &mut Code, keep: &str, closure: impl FnOnce(&mut Code)) {
        let at = self.at();
        let mut body = Code::default();
        body.src(at, keep);
        body.parens(at, |code| {
            code.src(at, "::gaud::__private::scope");
            code.parens(at, |code| code.push(self.context.clone()));
            code.src(at, ",");
            closure(code);
        });
        self.function(
            code,
            Function {
                name: self.name.clone(),
                is_hidden: false,
                inline: "#[inline]",
                params: Params::Passed(&self.params),
                last_params: "",
                output: self.html.iter().cloned().collect(),
                body,
            },
        );
    }

    /// Adds the function the way the user wrote it, apart from lifetimes.
    fn as_written(&self, code: &mut Code) {
        self.function(
            code,
            Function {
                name: self.name.clone(),
                is_hidden: false,
                inline: "",
                params: Params::Written(&self.params),
                last_params: "",
                output: self.html.iter().cloned().collect(),
                body: self.body.stream().into_iter().collect(),
            },
        );
    }

    /// Adds a call to one of the functions with the receiver, the context and
    /// then what `args` adds.
    fn call(&self, code: &mut Code, name: Ident, args: impl FnOnce(&mut Code)) {
        let at = self.at();
        if self.receiver.is_some() {
            code.src(at, "self.");
        }
        code.push(name);
        code.parens(at, |code| {
            code.push(self.context.clone());
            code.src(at, ",");
            args(code);
        });
    }

    /// Adds the names of `params`, as what's passed to another function.
    fn names(&self, code: &mut Code, params: &[Param]) {
        for param in params {
            code.push(param.name.clone());
            code.src(self.at(), ",");
        }
    }

    /// Expands a component that's only a template.
    fn expand_function(&self, code: &mut Code, tail: &Tail) -> Result<()> {
        let at = self.at();
        self.value(code, "::gaud::Scope::html", |code| {
            code.src(at, "move |__gaud_buf|");
            self.call(code, self.hidden("component"), |code| {
                // An `Html` can be rendered more than once, so what it was
                // given is lent out every time.
                for Param { name, ty, .. } in &self.params {
                    code.push(name.clone());
                    if is_owned_html(ty) {
                        code.src(at, ".by_ref()");
                    } else if owns_html(ty) {
                        code.src(at, ".as_ref().map(::gaud::Html::by_ref)");
                    }
                    code.src(at, ",");
                }
                code.src(at, "__gaud_buf");
            });
        });

        let block = self.block();
        let split_at = block.and_then(|(block, _)| self.used_once(block));
        let rendered = generate::render(&tail.fragment, split_at.as_deref())?;
        let body = self.with_imports(tail, rendered.uses_scope, rendered.code);
        let (Some((block, given)), Some(after)) = (block, rendered.after) else {
            self.renderer(code, "component", Params::Written(&self.params), body);
            self.around_record(code);
            return Ok(());
        };

        // What comes before the block is a function that's shared by the two
        // ways to call this. The code of the block stays where it was written.
        self.renderer(code, "open", Params::Written(given), body);
        let around = |block: &mut dyn FnMut(&mut Code)| {
            let mut code = Code::default();
            self.call(&mut code, self.hidden("open"), |code| {
                self.names(code, given);
                code.src(at, "__gaud_buf");
            });
            code.src(at, ";");
            block(&mut code);
            code.copy(after.tokens());
            code
        };
        let with_html = around(&mut |code| {
            code.src(at, "::gaud::Render::render_to");
            code.parens(at, |code| {
                code.src(at, "&");
                code.push(block.name.clone());
                code.src(at, ", __gaud_buf");
            });
            code.src(at, ";");
        });
        let with_closure = around(&mut |code| code.src(at, "__gaud_block(__gaud_buf);"));
        self.renderer(code, "component", Params::Passed(&self.params), with_html);
        self.around(code, given, with_closure);
        Ok(())
    }

    /// Expands a component that has statements to run or arguments to own.
    fn expand_closure(&self, code: &mut Code, tail: Tail) -> Result<()> {
        let at = self.at();
        let closure = |code: &mut Code| {
            self.call(code, self.hidden("template"), |code| {
                self.names(code, &self.params);
            });
        };
        self.value(code, "::gaud::Scope::template", closure);

        // The template is called right here, so that it ends up in this
        // function and not in one of its own that only this calls.
        let mut body = Code::default();
        closure(&mut body);
        body.src(at, "(__gaud_buf)");
        self.renderer(code, "component", Params::Passed(&self.params), body);
        self.around_record(code);

        let rendered = generate::render(&tail.fragment, None)?;
        let mut closure = Code::default();
        closure.src(at, "move |__gaud_buf: &mut ::gaud::Buffer|");
        closure.braces(at, |code| code.extend(rendered.code));
        let closure = self.with_imports(&tail, rendered.uses_scope, closure);
        let mut body: Code = tail.statements.into_iter().collect();
        body.extend(closure);
        let mut output = Code::default();
        output.src(at, "impl ::gaud::__private::Template + 'cx");
        self.function(
            code,
            Function {
                name: self.hidden("template"),
                is_hidden: true,
                inline: "",
                params: Params::Written(&self.params),
                last_params: "",
                output,
                body,
            },
        );
        Ok(())
    }

    /// Returns `inner`, which is made from the template, with the import of
    /// what it uses in front of it.
    fn with_imports(&self, tail: &Tail, uses_scope: bool, inner: Code) -> Code {
        let at = Span::call_site();
        let mut code = Code::default();
        generate::imports(&mut code, &tail.macro_path);
        if !uses_scope {
            // A component has to take a context even if it has no use for it.
            code.src(at, "let _ =");
            code.push(self.context.clone());
            code.src(at, ";");
        }
        code.extend(inner);
        code
    }

    /// Expands a component that gets its `Html` from more than one place, or
    /// that returns an `Option` of one, which is rendered if it's a `Some`.
    ///
    /// Which of the two it returns is left to a trait, as the type may be
    /// written as an alias that we can't see through.
    fn expand_value(&self, code: &mut Code) {
        let at = self.at();
        self.as_written(code);
        let mut body = Code::default();
        body.src(at, "::gaud::__private::Returned::render_once");
        body.parens(at, |code| {
            self.call(code, self.name.clone(), |code| {
                self.names(code, &self.params);
            });
            code.src(at, ", __gaud_buf");
        });
        self.renderer(code, "component", Params::Passed(&self.params), body);
        self.around_record(code);
    }

    /// Splits the last parameter off if it's one that takes a block.
    fn block(&self) -> Option<(&Param, &[Param])> {
        let (block, given) = self.params.split_last()?;
        is_html(&block.ty).then_some((block, given))
    }

    /// Returns the name of `param` if the body only has it in one place, so
    /// that nothing else looks at it.
    fn used_once(&self, param: &Param) -> Option<String> {
        let [TokenTree::Ident(name)] = &*param.pattern else {
            return None;
        };
        let name = name.to_string();
        (count(self.body.stream(), &name) == 1).then_some(name)
    }

    /// Adds the function that renders this around a block, which it's given as
    /// `__gaud_block`.
    fn around(&self, code: &mut Code, given: &[Param], body: Code) {
        self.function(
            code,
            Function {
                name: self.hidden("takes_a_block"),
                is_hidden: true,
                // This is compiled again for every block, so nothing of it
                // should be left as a function.
                inline: "#[inline(always)] #[allow(clippy::inline_always)]",
                params: Params::Passed(given),
                last_params: BLOCK_PARAMS,
                output: Code::default(),
                body,
            },
        );
    }

    /// Does what [`around`](Component::around) does by passing the block as an
    /// `Html`, for a template that can't be split.
    fn around_record(&self, code: &mut Code) {
        let at = self.at();
        let Some((_, given)) = self.block() else {
            return;
        };
        let mut body = Code::default();
        self.call(&mut body, self.hidden("component"), |code| {
            self.names(code, given);
            code.src(
                at,
                "::gaud::__private::FromBlock::from_block(\
                    &::gaud::__private::Record::new(__gaud_block).html()\
                 ), __gaud_buf",
            );
        });
        self.around(code, given, body);
    }
}

/// What a function that renders into a buffer takes after the parameters that
/// the user wrote.
const BUFFER_PARAM: &str = "__gaud_buf: &mut ::gaud::Buffer";

/// The same for a function that renders around a block.
const BLOCK_PARAMS: &str = "__gaud_block: impl ::gaud::__private::Template, \
                            __gaud_buf: &mut ::gaud::Buffer";

/// One of the functions that a component is turned into.
struct Function<'a> {
    name: Ident,
    /// Whether it's one that only our code calls.
    is_hidden: bool,
    /// How to inline it, if the component doesn't have an `#[inline]`.
    inline: &'static str,
    params: Params<'a>,
    /// The parameters after those that the user wrote.
    last_params: &'static str,
    output: Code,
    body: Code,
}

#[derive(Clone, Copy)]
enum Params<'a> {
    /// They're named or taken apart how the user wrote it, for a function that
    /// has the user's code in it.
    Written(&'a [Param]),
    /// They have names of our own, for a function that only passes them along.
    Passed(&'a [Param]),
}

impl<'a> Params<'a> {
    fn of(self) -> &'a [Param] {
        match self {
            Params::Written(params) | Params::Passed(params) => params,
        }
    }

    fn is_written(self) -> bool {
        matches!(self, Params::Written(_))
    }
}

/// Takes what comes before the next `,` and the `,` itself.
fn until_comma(input: &mut Input) -> Tokens {
    let len = len_until(input.rest(), |token| is_punct(token, ','));
    let tokens = input.take(len);
    input.next();
    tokens
}

/// Parses the generic parameters and returns them with the lifetime of the
/// scope in front.
///
/// What a component is given ends up in an `Html<'cx>`, so all of it has to
/// live that long.
fn generics(input: &mut Input, at: Span) -> Result<Tokens> {
    let mut code = Code::default();
    code.src(at, "<'cx");
    if input.eat('<') {
        let len = len_until(input.rest(), |token| is_punct(token, '>'));
        let mut params = Input::from_tokens(input.take(len), at);
        if !input.eat('>') {
            return Err(input.error("expected `>` after the generic parameters"));
        }
        while !params.is_empty() {
            let param = until_comma(&mut params);
            let is_lifetime = param.first().is_some_and(|token| is_punct(token, '\''));
            if is_lifetime && param.get(1).is_some_and(|name| is_ident(name, "cx")) {
                let message = "`'cx` is what a component names the scope's lifetime";
                return Err(Error::new(param[1].span(), message));
            }
            code.src(at, ",");
            code.copy(&param);
            if param.first().is_some_and(|token| is_ident(token, "const")) {
                continue;
            }
            let name = if is_lifetime { 2 } else { 1 };
            code.src(
                at,
                match &param[name.min(param.len())..] {
                    [] => ": 'cx",
                    [_] => "'cx",
                    [.., last] if is_punct(last, '+') => "'cx",
                    _ => "+ 'cx",
                },
            );
        }
    }
    code.src(at, ">");
    Ok(code.into_iter().collect())
}

/// Takes the `self` of a method, and returns whether it's a `mut self` next
/// to what kind it is.
fn receiver(inputs: &mut Input) -> Result<(Option<Receiver>, bool)> {
    let len = len_until(inputs.rest(), |token| is_punct(token, ','));
    let span = inputs.span();
    let first = &inputs.rest()[..len];
    if !first.iter().any(|token| is_ident(token, "self")) {
        return Ok((None, false));
    }
    let (receiver, is_mut) = match first {
        [_] => (Receiver::Value, false),
        [mutable, _] if is_ident(mutable, "mut") => (Receiver::Value, true),
        [and, _] if is_punct(and, '&') => (Receiver::Reference, false),
        [and, quote, _, _] if is_punct(and, '&') && is_punct(quote, '\'') => {
            (Receiver::Reference, false)
        }
        _ => {
            return Err(Error::new(
                span,
                "a component can only take `self` or `&self`",
            ));
        }
    };
    until_comma(inputs);
    Ok((Some(receiver), is_mut))
}

/// Takes a parameter, and returns `None` if it has no type.
fn parameter(inputs: &mut Input) -> Option<(Tokens, Tokens)> {
    let mut param = until_comma(inputs);
    // The `:` before the type is the first that isn't one of a `::`.
    let is_colon = |i: usize| param.get(i).is_some_and(|token| is_punct(token, ':'));
    let mut colon = 0;
    while !is_colon(colon) || is_colon(colon + 1) {
        colon += if is_colon(colon) { 2 } else { 1 };
        if colon >= param.len() {
            return None;
        }
    }
    let ty = param.split_off(colon + 1);
    param.pop();
    (!param.is_empty() && !ty.is_empty()).then_some((param, ty))
}

/// A body that ends in a template and returns nowhere else.
struct Tail {
    statements: Tokens,
    /// The macro as it was named, like `html` or `gaud::html`.
    macro_path: Tokens,
    fragment: Fragment,
}

impl Tail {
    fn of(body: &Group) -> Result<Option<Tail>> {
        let mut statements: Tokens = body.stream().into_iter().collect();
        let Some(start) = last_html(&statements) else {
            return Ok(None);
        };
        let mut macro_path = statements.split_off(start);
        // This also finds a `return` in a closure, which wouldn't matter.
        if !statements.is_empty() && count(statements.iter().cloned().collect(), "return") > 0 {
            return Ok(None);
        }
        let Some(TokenTree::Group(template)) = macro_path.pop() else {
            return Ok(None);
        };
        macro_path.pop();
        let fragment = Fragment::parse(Input::of(&template))?;
        Ok(Some(Tail {
            statements,
            macro_path,
            fragment,
        }))
    }
}

/// Returns where the `html!` that `tokens` end in starts, if it's an
/// expression of its own.
fn last_html(tokens: &[TokenTree]) -> Option<usize> {
    let [path @ .., name, bang, TokenTree::Group(_)] = tokens else {
        return None;
    };
    if !is_punct(bang, '!') || !is_ident(name, "html") {
        return None;
    }
    let mut path = path;
    while let [rest @ .., a, b] = path
        && is_punct(a, ':')
        && is_punct(b, ':')
    {
        path = match rest {
            [rest @ .., TokenTree::Ident(_)] => rest,
            rest => rest,
        };
    }
    let ends_statement = match path.last() {
        None => true,
        Some(token) => is_group(token, Delimiter::Brace) || is_punct(token, ';'),
    };
    ends_statement.then_some(path.len())
}

/// Counts how often the identifier `name` is written in `tokens`.
fn count(tokens: TokenStream, name: &str) -> usize {
    // Going through the tokens takes a lot longer than this, and it's only
    // needed if the text has the name more than once, as in a string.
    let found = tokens.to_string().matches(name).count();
    if found <= 1 {
        return found;
    }
    count_exactly(tokens, name)
}

fn count_exactly(tokens: TokenStream, name: &str) -> usize {
    tokens
        .into_iter()
        .map(|token| match token {
            TokenTree::Group(group) => count_exactly(group.stream(), name),
            token => usize::from(is_ident(&token, name)),
        })
        .sum()
}

/// Returns the name of the type that `ty` is, and the first type it's given.
fn named(ty: &[TokenTree]) -> Option<(String, &[TokenTree])> {
    let mut rest = ty;
    loop {
        if let [a, b, after @ ..] = rest
            && is_punct(a, ':')
            && is_punct(b, ':')
        {
            rest = after;
        }
        let [TokenTree::Ident(name), after @ ..] = rest else {
            return None;
        };
        rest = after;
        match rest {
            [] => return Some((name.to_string(), &[])),
            [open, args @ .., close] if is_punct(open, '<') && is_punct(close, '>') => {
                let mut args = args;
                // A lifetime comes before the types.
                while args.first().is_some_and(|token| is_punct(token, '\'')) {
                    let len = len_until(args, |token| is_punct(token, ','));
                    args = args.get(len + 1..).unwrap_or(&[]);
                }
                let len = len_until(args, |token| is_punct(token, ','));
                return Some((name.to_string(), &args[..len]));
            }
            [colon, ..] if is_punct(colon, ':') => {}
            _ => return None,
        }
    }
}

fn is_option_of(ty: &[TokenTree], is: fn(&[TokenTree]) -> bool) -> bool {
    named(ty).is_some_and(|(name, inner)| name == "Option" && is(inner))
}

fn is_owned_html(ty: &[TokenTree]) -> bool {
    named(ty).is_some_and(|(name, _)| name == "Html")
}

/// Whether `ty` is an `Html` or an `Option` of one, and not a reference.
fn owns_html(ty: &[TokenTree]) -> bool {
    is_owned_html(ty) || is_option_of(ty, is_owned_html)
}

/// Returns what `ty` refers to if it's a shared reference.
fn referenced(ty: &[TokenTree]) -> Option<&[TokenTree]> {
    let [and, ty @ ..] = ty else {
        return None;
    };
    if !is_punct(and, '&') {
        return None;
    }
    let ty = match ty {
        [quote, _, ty @ ..] if is_punct(quote, '\'') => ty,
        ty => ty,
    };
    let is_mut = ty.first().is_some_and(|token| is_ident(token, "mut"));
    (!is_mut).then_some(ty)
}

/// Whether `ty` is an `Html` or a reference to one, or an `Option` of either,
/// which are the types that a block can be passed as.
fn is_html(ty: &[TokenTree]) -> bool {
    fn is_one(ty: &[TokenTree]) -> bool {
        is_owned_html(referenced(ty).unwrap_or(ty))
    }
    is_one(ty) || is_option_of(ty, is_one)
}

/// Whether `ty` can be seen to be `Copy` from how it's written. A type that
/// we don't know is taken to be owned, which is always correct.
fn is_copy(ty: &[TokenTree]) -> bool {
    // The last two are references.
    const COPY: [&str; 19] = [
        "bool", "char", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64",
        "i128", "isize", "f32", "f64", "LazyText", "Node", "Attrs",
    ];
    match ty {
        [TokenTree::Group(group)] if group.delimiter() == Delimiter::Parenthesis => {
            let mut types = Input::of(group);
            while !types.is_empty() {
                if !is_copy(&until_comma(&mut types)) {
                    return false;
                }
            }
            true
        }
        [first, ..] if is_ident(first, "fn") => true,
        _ if referenced(ty).is_some() => true,
        _ => named(ty).is_some_and(|(name, inner)| {
            COPY.contains(&&*name) || name == "Option" && is_copy(inner)
        }),
    }
}

/// Gives every lifetime that was left out of a type the lifetime of the scope,
/// and does the same for an `Html`, `LazyText`, `Node` or `Attrs` that was
/// written without one.
fn elided(ty: Tokens, at: Span) -> Tokens {
    let mut input = Input::from_tokens(ty, at);
    let mut code = Code::default();
    let mut after_name = false;
    while let Some(token) = input.next() {
        let next = input.rest().first();
        let next_is = |c| next.is_some_and(|token| is_punct(token, c));
        let mut is_name = false;
        match token {
            TokenTree::Punct(punct) if punct.as_char() == '&' => {
                let mut and = Punct::new('&', Spacing::Alone);
                and.set_span(punct.span());
                code.push(and);
                if !next_is('\'') {
                    code.src(at, "'cx");
                }
            }
            TokenTree::Punct(punct)
                if punct.as_char() == '\'' && next.is_some_and(|name| is_ident(name, "_")) =>
            {
                input.next();
                code.src(at, "'cx");
            }
            TokenTree::Ident(name) => {
                is_name = true;
                let text = name.to_string();
                code.push(name);
                if matches!(&*text, "Html" | "LazyText" | "Node" | "Attrs")
                    && !next_is('<')
                    && !next_is(':')
                {
                    code.src(at, "<'cx>");
                }
            }
            // The lifetimes left out in the arguments of a function type are
            // its own, and so are those of what it returns.
            TokenTree::Group(group)
                if after_name && group.delimiter() == Delimiter::Parenthesis =>
            {
                code.push(group);
                if next_is('-') {
                    let is_end = |token: &TokenTree| {
                        [',', '+', '>', '='].iter().any(|&c| is_punct(token, c))
                    };
                    code.extend(input.take(2));
                    let len = len_until(input.rest(), is_end);
                    code.extend(input.take(len));
                }
            }
            TokenTree::Group(group) if group.delimiter() != Delimiter::Brace => {
                let inner = elided(group.stream().into_iter().collect(), at);
                code.group(group.delimiter(), group.span(), |code| code.extend(inner));
            }
            token => code.push(token),
        }
        after_name = is_name;
    }
    code.into_iter().collect()
}
