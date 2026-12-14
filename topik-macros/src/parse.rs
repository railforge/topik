use syn::{Attribute, DeriveInput, Error, Fields, Ident, LitStr, Result, Type, parse::ParseStream};

pub struct TopicInput {
    pub name: Ident,
    pub segments: Vec<SegmentKind>,
    pub payload: PayloadField,
    pub fields: Vec<TopicField>,
}

pub enum SegmentKind {
    Literal(String),
    Dynamic(Ident),
}

pub struct PayloadField {
    pub name: Ident,
    pub ty: Type,
    pub encoding: Type,
}

pub struct TopicField {
    pub name: Ident,
    pub ty: Type,
}

pub fn parse_topic_input(input: DeriveInput) -> Result<TopicInput> {
    if !input.generics.params.is_empty() {
        return Err(Error::new_spanned(
            &input.generics.params,
            "Topic does not support generics or lifetimes",
        ));
    }

    let name = input.ident.clone();

    let fields = match &input.data {
        syn::Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => &fields.named,
            _ => {
                return Err(Error::new_spanned(
                    &name,
                    "Topic can only be derived on structs with named fields",
                ));
            }
        },
        _ => {
            return Err(Error::new_spanned(
                &name,
                "Topic can only be derived on structs, not enums or unions",
            ));
        }
    };

    let topic_attrs = parse_topic_attrs(&input.attrs, &name)?;

    let segments = topic_attrs
        .segments
        .ok_or_else(|| Error::new_spanned(&name, "missing #[topic(segments(...))] attribute"))?;

    let mut payload: Option<PayloadField> = None;
    let mut topic_fields: Vec<TopicField> = Vec::new();

    for field in fields {
        let field_name = field
            .ident
            .clone()
            .ok_or_else(|| Error::new_spanned(field, "Topic fields must be named"))?;

        match (
            parse_payload_attr(&field.attrs, &field.ty)?,
            payload.is_some(),
        ) {
            (Some(_), true) => {
                return Err(Error::new_spanned(
                    field,
                    "only one field can be marked #[payload]",
                ));
            }
            (Some(encoding), false) => {
                payload = Some(PayloadField {
                    name: field_name,
                    ty: field.ty.clone(),
                    encoding,
                })
            }
            (None, _) => topic_fields.push(TopicField {
                name: field_name,
                ty: field.ty.clone(),
            }),
        }
    }

    let payload =
        payload.ok_or_else(|| Error::new_spanned(&name, "one field must be marked #[payload]"))?;

    // check if every dynamic segment names a field
    for segment in &segments {
        if let SegmentKind::Dynamic(ident) = segment {
            let exists = topic_fields.iter().any(|f| f.name == *ident);
            if !exists {
                return Err(Error::new_spanned(
                    ident,
                    format!("segment '{}' does not match any field on the struct", ident),
                ));
            }
        }
    }

    // check if every non-payload field has a segment
    for f in &topic_fields {
        let used = segments
            .iter()
            .any(|s| matches!(s, SegmentKind::Dynamic(ident) if *ident == f.name));
        if !used {
            return Err(Error::new_spanned(
                &f.name,
                format!("field '{}' is neither a segment nor #[payload]", f.name),
            ));
        }
    }

    Ok(TopicInput {
        name,
        segments,
        payload,
        fields: topic_fields,
    })
}

struct TopicAttrs {
    segments: Option<Vec<SegmentKind>>,
}

fn parse_topic_attrs(attrs: &[Attribute], _span: &Ident) -> Result<TopicAttrs> {
    let mut segments: Option<Vec<SegmentKind>> = None;

    for attr in attrs {
        if !attr.path().is_ident("topic") {
            continue;
        }

        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("segments") {
                if segments.is_some() {
                    return Err(meta.error("segments(...) specified more than once"));
                }
                let content;
                syn::parenthesized!(content in meta.input);
                segments = Some(parse_segments(&content)?);
                Ok(())
            } else {
                Err(meta.error("unknown topic attribute. Expected segments(...)"))
            }
        })?;
    }

    Ok(TopicAttrs { segments })
}

fn parse_payload_attr(attrs: &[Attribute], field_ty: &Type) -> Result<Option<Type>> {
    for attr in attrs {
        if !attr.path().is_ident("payload") {
            continue;
        }
        let mut encoding: Option<Type> = None;
        if attr.meta.require_list().is_ok() {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("encoding") {
                    meta.input.parse::<syn::Token![=]>()?;
                    encoding = Some(meta.input.parse::<Type>()?);
                    Ok(())
                } else {
                    Err(meta.error("unknown payload attribute. Expected encoding = ..."))
                }
            })?;
        }
        let encoding = encoding.unwrap_or_else(
            || syn::parse_quote!(<#field_ty as ::topik::__private::DefaultEncoding>::Encoding),
        );
        return Ok(Some(encoding));
    }
    Ok(None)
}

fn parse_segments(input: ParseStream) -> Result<Vec<SegmentKind>> {
    let mut segments = Vec::new();

    while !input.is_empty() {
        if input.peek(LitStr) {
            let lit: LitStr = input.parse()?;
            validate_literal(&lit)?;
            segments.push(SegmentKind::Literal(lit.value()));
        } else if input.peek(Ident) {
            let ident: Ident = input.parse()?;
            if segments
                .iter()
                .any(|s| matches!(s, SegmentKind::Dynamic(prev) if *prev == ident))
            {
                return Err(Error::new_spanned(
                    &ident,
                    format!("field '{ident}' appears more than once in segments(...)"),
                ));
            }
            segments.push(SegmentKind::Dynamic(ident));
        } else {
            return Err(input.error("expected a string literal or field name in segments(...)"));
        }

        if input.peek(syn::Token![,]) {
            input.parse::<syn::Token![,]>()?;
        }
    }

    if segments.is_empty() {
        return Err(input.error("segments(...) cannot be empty"));
    }

    Ok(segments)
}

fn validate_literal(lit: &LitStr) -> Result<()> {
    let value = lit.value();
    if value.is_empty() {
        return Err(Error::new_spanned(lit, "literal segments cannot be empty"));
    }
    if let Some(c) = value
        .chars()
        .find(|c| matches!(c, '/' | '.' | ':' | '+' | '#' | '*' | '>') || c.is_whitespace())
    {
        return Err(Error::new_spanned(
            lit,
            format!(
                "literal segment '{value}' contains reserved character '{c}' \
                 (separators and wildcards are protocol-reserved)"
            ),
        ));
    }
    Ok(())
}

pub struct TopicEnumInput {
    pub name: Ident,
    pub allow_overlap: bool,
    pub variants: Vec<TopicEnumVariant>,
}

pub struct TopicEnumVariant {
    pub name: Ident,
    pub topic_ty: Type,
    pub allow_overlap: bool,
}

pub fn parse_topic_enum_input(input: DeriveInput) -> Result<TopicEnumInput> {
    let name = input.ident.clone();

    let allow_overlap = parse_allow_overlap_attr(&input.attrs)?;

    let variants = match &input.data {
        syn::Data::Enum(data) => &data.variants,
        _ => {
            return Err(Error::new_spanned(
                &name,
                "TopicEnum can only be derived on enums",
            ));
        }
    };

    let mut parsed_variants = Vec::new();

    for variant in variants {
        let topic_ty = match &variant.fields {
            syn::Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                fields.unnamed.first().unwrap().ty.clone()
            }
            _ => {
                return Err(Error::new_spanned(
                    &variant.ident,
                    "TopicEnum variants must be tuple variants with exactly one field e.g. Temperature(TemperatureReading)",
                ));
            }
        };

        let allow_overlap = parse_allow_overlap_attr(&variant.attrs)?;

        parsed_variants.push(TopicEnumVariant {
            name: variant.ident.clone(),
            topic_ty,
            allow_overlap,
        });
    }

    if parsed_variants.is_empty() {
        return Err(Error::new_spanned(
            &name,
            "TopicEnum must have at least one variant",
        ));
    }

    Ok(TopicEnumInput {
        name,
        allow_overlap,
        variants: parsed_variants,
    })
}

fn parse_allow_overlap_attr(attrs: &[Attribute]) -> Result<bool> {
    let mut allow_overlap = false;

    for attr in attrs {
        if !attr.path().is_ident("topic_enum") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("allow") {
                if allow_overlap {
                    return Err(meta.error("allow(...) specified more than once"));
                }
                let content;
                syn::parenthesized!(content in meta.input);
                let option: Ident = content.parse()?;
                if option != "overlap" {
                    return Err(Error::new_spanned(
                        &option,
                        format!("unknown option '{option}'; expected allow(overlap)"),
                    ));
                }
                if !content.is_empty() {
                    return Err(content.error("trailing tokens in allow(...)"));
                }
                allow_overlap = true;
                Ok(())
            } else {
                Err(meta.error("unknown topic_enum attribute. Expected allow(...)"))
            }
        })?;
    }

    Ok(allow_overlap)
}
