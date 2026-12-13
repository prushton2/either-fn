use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};
use quote::ToTokens;
use syn::visit_mut::{self, VisitMut};
use syn::{Attribute, ItemFn, Meta, ReturnType, Type};

pub(crate) fn replace_type(function: ItemFn, from: &str, to: &Type) -> ItemFn {
    let mut function = function;
    let mut replace: Replace = Replace { from, to };

    for fn_arg in &mut function.sig.inputs {
        replace.visit_fn_arg_mut(fn_arg);
    }

    if let ReturnType::Type(_, ty) = &mut function.sig.output {
        replace.visit_type_mut(ty);
    }

    // Attribute arguments aren't parsed by syn, so walk their raw tokens (recursing into nested groups like `#[foo(bar(T))]`)
    for attr in &mut function.attrs {
        if let Meta::List(meta_list) = &mut attr.meta {
            meta_list.tokens =
                replace_token_stream(std::mem::take(&mut meta_list.tokens), from, to);
        }
    }

    replace.visit_block_mut(&mut function.block);

    function
}

// Used for Verbatim and macro tokens, which syn doesn't parse. Recurses into groups so
// `(T, U)` or `[T]` inside the tokens get replaced too.
fn replace_token_stream(stream: TokenStream, from: &str, to: &Type) -> TokenStream {
    stream
        .into_iter()
        .map(|token| match token {
            // An invisible group keeps a multi-token type like `dyn A + B` as one unit
            TokenTree::Ident(ident) if ident == from => {
                let mut group = Group::new(Delimiter::None, to.to_token_stream());
                group.set_span(ident.span());
                TokenTree::Group(group)
            }
            TokenTree::Group(group) => {
                let mut new_group = Group::new(
                    group.delimiter(),
                    replace_token_stream(group.stream(), from, to),
                );
                new_group.set_span(group.span());
                TokenTree::Group(new_group)
            }
            t => t,
        })
        .collect()
}

struct Replace<'a> {
    from: &'a str,
    to: &'a Type,
}

impl VisitMut for Replace<'_> {
    fn visit_type_mut(&mut self, i: &mut syn::Type) {
        if let Type::Path(p) = i
            && p.qself.is_none()
            && p.path.is_ident(self.from)
        {
            *i = self.to.clone();
            return;
        }
        visit_mut::visit_type_mut(self, i);
    }
}

pub(crate) fn insert_macro_if_not_exists(mut function: ItemFn, attribute: Attribute) -> ItemFn {
    let mut has_attr = false;
    for attr in &function.attrs {
        if attr.to_token_stream().to_string() == attribute.to_token_stream().to_string() {
            has_attr = true;
            break;
        }
    }

    if !has_attr {
        function.attrs.push(attribute);
    }

    function
}
