// Este é o código de um crate SEPARADO de proc-macro. Ele não roda no
// Playground: proc-macros precisam de um crate com `proc-macro = true`.
//
// Cargo.toml:
//
// [lib]
// proc-macro = true
//
// [dependencies]
// syn = { version = "2", features = ["full"] }
// quote = "1"

use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput};

#[proc_macro_derive(Campos)]
pub fn campos(input: TokenStream) -> TokenStream {
    // `parse_macro_input!` transforma o TokenStream na AST da struct.
    let entrada = parse_macro_input!(input as DeriveInput);
    let nome = &entrada.ident;

    let lista = match &entrada.data {
        Data::Struct(dados) => dados
            .fields
            .iter()
            .filter_map(|campo| campo.ident.as_ref())
            .map(|campo| campo.to_string())
            .collect::<Vec<_>>()
            .join(", "),
        // Enums e unions ficariam para outra versão do derive.
        _ => String::new(),
    };

    // `quote!` monta o código que será inserido no crate do usuário.
    let expansao = quote! {
        impl #nome {
            pub fn campos(&self) -> &'static str {
                #lista
            }
        }
    };

    expansao.into()
}
