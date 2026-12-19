use proc_macro2::TokenStream;
use quote::quote;
use syn::Item;
pub fn doc_alias(alias: TokenStream, item: Item) -> TokenStream {
    let alias = proc_macro2::Literal::string(&alias.to_string());
    quote! {
        #[doc(alias = #alias)]
        #item
    }
}
