mod helpers;

use proc_macro::TokenStream;
use quote::{ToTokens, quote};
use syn::{Ident, Item, Token, Type, parse_macro_input, punctuated::Punctuated};

#[proc_macro_attribute]
pub fn gen_either(attr: TokenStream, stream: TokenStream) -> TokenStream {
    let attr = parse_macro_input!(attr with Punctuated::<Type, Token![,]>::parse_terminated);
    let stream = parse_macro_input!(stream as Item);
    
    let mut attr = attr.into_iter();

    if attr.len() < 2 {
        panic!("You must pass at least two arguments to gen_either")
    }

    let generic = attr.next().unwrap().into_token_stream().to_string();
    let candidates = attr.into_iter().collect::<Vec<Type>>();
    
    let mut functions: Vec<TokenStream> = vec![];
    
    for candidate in candidates {
        let stream = stream.clone();
        let sanitized_candidate = sanitize_type(&candidate.clone().into_token_stream().to_string());

        let stream = match stream {
            Item::Fn(t) => {
                let mut t = t;
                t.sig.ident = Ident::new(
                    format!("{}{}", t.sig.ident.to_string(), sanitized_candidate).as_str(),
                    t.sig.ident.span()
                );
                t
            },
            _ => panic!("gen_either only accepts functions")
        };

        let stream = helpers::replace_type(stream.clone(), &generic, &candidate);
        
        functions.push(stream.into_token_stream().into());
    }

    functions.into_iter().collect()
}

#[proc_macro]
pub fn use_either(input: TokenStream) -> TokenStream {
    let mut stream = parse_macro_input!(input with Punctuated::<Item, Token![,]>::parse_terminated).into_iter();

    let function = stream.next().expect("Missing function name in use_either!");
    let parameters = stream.next_back().expect("Missing function parameters in use_either!");
    let types = stream.collect::<Vec<Item>>();
    let types = types.iter().map(|e| sanitize_type(&e.to_token_stream().to_string())).collect::<Vec<String>>();
    
    if types.len() == 0 {
        panic!("Missing types in use_either!");
    }

    quote! { 7 }.into()

}

// Sanitize type must satisfy sanitize_type(a) + sanitize_type(b) = sanitize_type(a + b) where + is appending strings
// TODO: replace .to_ascii_lowercase() with something that wont let the types collide
fn sanitize_type(name: &str) -> String {
    String::from(name)
        .to_ascii_lowercase()
        .replace("&", "_00")
        .replace("'", "_01")
        .replace("<", "_02")
        .replace(">", "_03")
        .replace("[", "_04")
        .replace("]", "_05")
        .replace("(", "_06")
        .replace(")", "_07")
        .replace("{", "_08")
        .replace("}", "_09")
        .replace(":", "_10")
        .replace("+", "_11")
        .replace("=", "_12")
        .replace(" ", "")
}
