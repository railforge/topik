use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::LitStr;

use crate::parse::{SegmentKind, TopicEnumInput, TopicInput};

pub fn generate(input: TopicInput) -> TokenStream {
    let name = &input.name;
    let key_name = format_ident!("{}Key", name);
    let builder_name = format_ident!("{}SubscribeBuilder", name);
    let name_str = name.to_string();
    let encoding = &input.payload.encoding;
    let payload_name = &input.payload.name;
    let payload_ty = &input.payload.ty;

    let fields = &input.fields;
    let segments = &input.segments;
    let segment_count = segments.len();

    let key_fields = fields.iter().map(|f| {
        let fname = &f.name;
        let fty = &f.ty;
        quote! { pub #fname: #fty }
    });

    let render_segments = segments.iter().map(|seg| match seg {
        SegmentKind::Literal(lit) => quote! {
            ::std::borrow::Cow::Borrowed(#lit)
        },
        SegmentKind::Dynamic(ident) => quote! {
            ::topik::segment::Segment::render(&self.#ident)
        },
    });

    let parse_stmts = segments.iter().enumerate().map(|(i, seg)| match seg {
        SegmentKind::Literal(lit) => quote! {
            match parts.get(#i) {
                Some(&#lit) => {}
                Some(got) => return Err(::topik::TopikError::LiteralMismatch {
                    position: #i,
                    expected: #lit.to_string(),
                    got: got.to_string(),
                }),
                None => return Err(::topik::TopikError::MissingSegment {
                    position: #i,
                    topic: topic.to_string(),
                }),
            }
        },
        SegmentKind::Dynamic(ident) => {
            let field_ty = fields
                .iter()
                .find(|f| f.name == *ident)
                .map(|f| &f.ty)
                .expect("segment field not found");
            quote! {
                let #ident = <#field_ty as ::topik::segment::Segment>::parse(
                    parts.get(#i).ok_or(::topik::TopikError::MissingSegment {
                        position: #i,
                        topic: topic.to_string(),
                    })?
                )?;
            }
        }
    });

    let key_field_names = fields.iter().map(|f| &f.name);

    let from_key_fields = fields.iter().map(|f| {
        let fname = &f.name;
        quote! { #fname: key.#fname }
    });

    let builder_fields = fields.iter().map(|f| {
        let fname = &f.name;
        let fty = &f.ty;
        quote! { pub #fname: Option<#fty> }
    });

    let builder_setters = fields.iter().map(|f| {
        let fname = &f.name;
        let fty = &f.ty;
        quote! {
            pub fn #fname(mut self, value: #fty) -> Self {
                self.#fname = Some(value);
                self
            }
        }
    });

    let builder_default_fields = fields.iter().map(|f| {
        let fname = &f.name;
        quote! { #fname: None }
    });

    let builder_pattern_segments = segments.iter().map(|seg| match seg {
        SegmentKind::Literal(lit) => quote! {
            ::std::borrow::Cow::Borrowed(#lit)
        },
        SegmentKind::Dynamic(ident) => quote! {
            match &self.#ident {
                Some(v) => ::topik::segment::Segment::render(v),
                None => ::std::borrow::Cow::Borrowed(P::SINGLE_WILDCARD),
            }
        },
    });

    let shape_segments = segments.iter().map(|seg| match seg {
        SegmentKind::Literal(lit) => quote! {
            ::topik::__private::TopicShapeSegment::Literal { value: #lit }
        },
        SegmentKind::Dynamic(ident) => quote! {
            ::topik::__private::TopicShapeSegment::Dynamic {
                field: ::core::stringify!(#ident),
            }
        },
    });

    quote! {
        #[doc(hidden)]
        #[derive(Debug, Clone)]
        pub struct #key_name {
            #(#key_fields,)*
        }

        pub struct #builder_name {
            #(#builder_fields,)*
        }

        impl #builder_name {
            #(#builder_setters)*
        }

        impl ::topik::__private::SubscribeBuilder for #builder_name {
            fn build_pattern<P: ::topik::syntax::TopicSyntax>(&self) -> String {
                let mut sep_buf = [0u8; 4];
                let sep = P::SEPARATOR.encode_utf8(&mut sep_buf);
                [
                    #(#builder_pattern_segments,)*
                ]
                .join(sep)
            }
        }

        impl ::topik::__private::Sealed for #name {}

        impl ::topik::Topic for #name {
            type Payload = #payload_ty;
            type Encoding = #encoding;
            const NAME: &'static str = #name_str;
        }

        impl ::topik::__private::TopicWire for #name {
            type Key = #key_name;
            type SubscribeBuilder = #builder_name;

            const SHAPE: &'static [::topik::__private::TopicShapeSegment] = &[
                #(#shape_segments,)*
            ];

            fn render<P: ::topik::syntax::TopicSyntax>(&self) -> String {
                let mut sep_buf = [0u8; 4];
                let sep = P::SEPARATOR.encode_utf8(&mut sep_buf);
                [
                    #(#render_segments,)*
                ]
                .join(sep)
            }

            fn parse<P: ::topik::syntax::TopicSyntax>(
                topic: &str
            ) -> Result<Self::Key, ::topik::TopikError> {
                let parts: Vec<&str> = topic.split(P::SEPARATOR).collect();
                if parts.len() != #segment_count {
                    return Err(::topik::TopikError::ParseError {
                        topic: topic.to_string(),
                        reason: ::std::format!(
                            "expected {} segments, found {}",
                            #segment_count,
                            parts.len()
                        ),
                    });
                }
                #(#parse_stmts)*
                Ok(#key_name {
                    #(#key_field_names,)*
                })
            }

            fn wildcard_pattern<P: ::topik::syntax::TopicSyntax>() -> String {
                ::topik::__private::SubscribeBuilder::build_pattern::<P>(
                    &<Self as ::topik::__private::TopicWire>::subscribe_builder(),
                )
            }

            fn from_key_and_payload(
                key: Self::Key,
                #payload_name: #payload_ty,
            ) -> Self {
                Self {
                    #(#from_key_fields,)*
                    #payload_name,
                }
            }

            fn payload(&self) -> &Self::Payload {
                &self.#payload_name
            }

            fn subscribe_builder() -> Self::SubscribeBuilder {
                #builder_name {
                    #(#builder_default_fields,)*
                }
            }
        }
    }
}

pub fn generate_topic_enum(input: TopicEnumInput) -> TokenStream {
    let name = &input.name;

    let overlap_checks: TokenStream = input
        .variants
        .iter()
        .enumerate()
        .flat_map(|(i, earlier)| {
            input.variants[i + 1..]
                .iter()
                .map(move |later| (earlier, later))
        })
        .filter(|(earlier, later)| {
            !(input.allow_overlap || earlier.allow_overlap || later.allow_overlap)
        })
        .map(|(earlier, later)| {
            let earlier_name = earlier.name.to_string();
            let later_name = later.name.to_string();
            let earlier_ty = &earlier.topic_ty;
            let later_ty = &later.topic_ty;
            let later_span = later.name.span();
            const ALLOW_NOTE: &str = "note: if the overlap is intentional, annotate one \
                 of the variants or the enum with #[topic_enum(allow(overlap))]";
            let shadowed_msg = LitStr::new(
                &format!(
                    "TopicEnum variant `{later_name}` is shadowed by earlier variant \
                     `{earlier_name}`: their topics have identical segments, so \
                     `{later_name}` can never be produced by dispatch\n{ALLOW_NOTE}"
                ),
                later_span,
            );
            let overlaps_msg = LitStr::new(
                &format!(
                    "TopicEnum variants `{earlier_name}` and `{later_name}` can match \
                     the same topic strings: a dynamic segment in one can accept the \
                     other's literal text, so which variant handles a message depends \
                     on the topic string\n{ALLOW_NOTE}"
                ),
                later_span,
            );
            quote_spanned! { later_span =>
                const _: () = {
                    const EARLIER: &[::topik::__private::TopicShapeSegment] =
                        <#earlier_ty as ::topik::__private::TopicWire>::SHAPE;
                    const LATER: &[::topik::__private::TopicShapeSegment] =
                        <#later_ty as ::topik::__private::TopicWire>::SHAPE;

                    if ::topik::__private::same_shape(EARLIER, LATER) {
                        ::core::panic!(#shadowed_msg);
                    }
                    if ::topik::__private::overlaps(EARLIER, LATER) {
                        ::core::panic!(#overlaps_msg);
                    }
                };
            }
        })
        .collect();

    let pattern_arms = input.variants.iter().map(|v| {
        let ty = &v.topic_ty;
        quote! {
            <#ty as ::topik::__private::TopicWire>::wildcard_pattern::<P>()
        }
    });

    let try_parse_arms = input.variants.iter().map(|v| {
        let variant_name = &v.name;
        let variant_name_str = variant_name.to_string();
        let ty = &v.topic_ty;
        quote! {
            if let Ok(key) = <#ty as ::topik::__private::TopicWire>::parse::<P>(topic) {
                return match <#ty as ::topik::__private::TopicWire>::decode_payload(bytes) {
                    Ok(payload) => Ok(#name::#variant_name(
                        <#ty as ::topik::__private::TopicWire>::from_key_and_payload(key, payload)
                    )),
                    Err(source) => Err(::topik::TopikError::PayloadDecode {
                        variant: #variant_name_str,
                        topic: topic.to_string(),
                        source: ::std::boxed::Box::new(source),
                    }),
                };
            }
        }
    });

    quote! {
        #overlap_checks

        impl ::topik::__private::TopicEnum for #name {
            fn patterns<P: ::topik::syntax::TopicSyntax>() -> Vec<String> {
                vec![
                    #(#pattern_arms,)*
                ]
            }

            fn try_from_raw<P: ::topik::syntax::TopicSyntax>(
                topic: &str,
                payload: &[u8],
            ) -> Result<Self, ::topik::TopikError> {
                let bytes = ::topik::__private::Bytes::copy_from_slice(payload);
                #(#try_parse_arms)*

                Err(::topik::TopikError::ParseError {
                    topic: topic.to_string(),
                    reason: "no variant matched".to_string(),
                })
            }
        }
    }
}
