use proc_macro::TokenStream;

mod generate;
mod parse;

#[proc_macro_derive(Topic, attributes(topic, payload))]
pub fn derive_topic(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);
    match parse::parse_topic_input(input) {
        Ok(topic_input) => generate::generate(topic_input).into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[proc_macro_derive(TopicEnum, attributes(topic_enum))]
pub fn derive_topic_enum(input: TokenStream) -> TokenStream {
    let input = syn::parse_macro_input!(input as syn::DeriveInput);
    match parse::parse_topic_enum_input(input) {
        Ok(topic_enum) => generate::generate_topic_enum(topic_enum).into(),
        Err(err) => err.to_compile_error().into(),
    }
}
