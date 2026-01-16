use proc_macro2::{Delimiter, TokenStream, TokenTree};
use quote::quote;

enum BF {
    Incr,
    Decr,
    Left,
    Right,
    Input,
    Print,
    Loop(Vec<BF>),
}

fn parse(tokens: TokenStream) -> Vec<BF> {
    tokens.into_iter().filter_map(parse_token).collect()
}

fn parse_token(token: TokenTree) -> Option<BF> {
    match token {
        TokenTree::Punct(punct) => match punct.as_char() {
            '+' => Some(BF::Incr),
            '-' => Some(BF::Decr),
            '>' => Some(BF::Right),
            '<' => Some(BF::Left),
            ',' => Some(BF::Input),
            '.' => Some(BF::Print),
            _ => None,
        },
        TokenTree::Group(group) => {
            if group.delimiter() == Delimiter::Bracket {
                let inner = parse(group.stream());
                Some(BF::Loop(inner))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn expand(tokens: Vec<BF>) -> TokenStream {
    let expanded: Vec<_> = tokens
        .into_iter()
        .map(|token| match token {
            BF::Incr => quote! { mem[ptr] += 1; },
            BF::Decr => quote! { mem[ptr] -= 1; },
            BF::Right => quote! { ptr += 1; },
            BF::Left => quote! { ptr -= 1; },
            BF::Input => quote! { mem[ptr] = std::io::stdin().read().unwrap() as u8; },
            BF::Print => quote! { print!("{}", mem[ptr] as char); },
            BF::Loop(inner) => {
                let inner_expanded = expand(inner);

                quote! {
                    while mem[ptr] != 0 {
                        #inner_expanded
                    }
                }
            }
        })
        .collect();

    quote! {
        #(#expanded)*
    }
}

pub fn bf(tokens: TokenStream) -> TokenStream {
    let bf_tokens = parse(tokens);
    let expanded_tokens = expand(bf_tokens);

    let expanded = quote! {
        {
            let mut ptr = 0;
            let mut mem = [0u8; 20000];

            #expanded_tokens
        }
    };

    TokenStream::from(expanded)
}
