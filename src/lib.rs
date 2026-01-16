mod internal;

use proc_macro::TokenStream;

#[proc_macro]
pub fn bf(tokens: TokenStream) -> TokenStream {
    internal::bf(tokens.into()).into()
}
