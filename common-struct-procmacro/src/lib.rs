use proc_macro::TokenStream;
use quote::quote;
use syn::parse::Parser;
use syn::punctuated::Punctuated;
use syn::{
    Attribute, Fields, Ident, ItemStruct, Token, Visibility, parse_macro_input, parse_quote,
};

#[proc_macro_attribute]
pub fn common_struct(attr: TokenStream, item: TokenStream) -> TokenStream {
    let mut input = parse_macro_input!(item as ItemStruct);

    let args = match Punctuated::<Ident, Token![+]>::parse_terminated.parse2(attr.into()) {
        Ok(args) => args,
        Err(e) => return e.to_compile_error().into(),
    };

    let mut enable_serde = false;
    let mut enable_public = false;

    for arg in &args {
        match arg.to_string().as_str() {
            "serde" => enable_serde = true,
            "public" => enable_public = true,
            other => {
                return syn::Error::new(
                    arg.span(),
                    format!("Unknown option `{other}`. Available options: `serde` and `public`"),
                )
                .to_compile_error()
                .into();
            }
        }
    }

    if enable_public {
        let public_vis: Visibility = parse_quote!(pub);
        match &mut input.fields {
            Fields::Named(fields) => {
                for field in &mut fields.named {
                    field.vis = public_vis.clone();
                }
            }
            Fields::Unnamed(fields) => {
                for field in &mut fields.unnamed {
                    field.vis = public_vis.clone();
                }
            }
            Fields::Unit => {}
        }
    }

    let mut derives = vec![quote!(Debug)];
    if enable_serde {
        derives.push(quote!(serde::Serialize));
        derives.push(quote!(serde::Deserialize));
    }
    let derive_attr: Attribute = parse_quote! {
        #[derive(#(#derives),*)]
    };
    input.attrs.push(derive_attr);

    quote!(#input).into()
}
