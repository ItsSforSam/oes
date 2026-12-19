use proc_macro2::{Ident, TokenStream};
use syn::Token;
use syn::parse::{Parse, ParseStream};

pub(crate) struct Input {
    a: Ident,
    _comma: Token![,],
    b: Ident,
}

impl Parse for Input {
    fn parse(input: ParseStream<'_>) -> syn::Result<Input> {
        Ok(Input {
            a: input.parse()?,
            _comma: input.parse()?,
            b: input.parse()?,
        })
    }
}

pub(crate) fn concat_idents(input: Input) -> TokenStream {
    let id = Ident::new(&format!("{}{}", input.a, input.b), input.a.span());
    TokenStream::from_iter([proc_macro2::TokenTree::Ident(id)])
}
