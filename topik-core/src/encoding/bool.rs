use super::{DefaultEncoding, Encoding};
use crate::{BoolRepr, TopikError};
use bytes::Bytes;
use std::marker::PhantomData;

pub struct BoolEncoding<R: BoolRepr>(PhantomData<R>);

impl<R: BoolRepr> Encoding<bool> for BoolEncoding<R> {
    fn encode(value: &bool) -> Result<Bytes, TopikError> {
        let s = if *value { R::TRUE } else { R::FALSE };
        Ok(Bytes::from(s))
    }

    fn decode(bytes: Bytes) -> Result<bool, TopikError> {
        let s = std::str::from_utf8(&bytes).map_err(|e| TopikError::Encoding(Box::new(e)))?;

        if s == R::TRUE {
            Ok(true)
        } else if s == R::FALSE {
            Ok(false)
        } else {
            Err(TopikError::EncodingMessage(format!(
                "expected '{}' or '{}', got '{}'",
                R::TRUE,
                R::FALSE,
                s
            )))
        }
    }
}

impl DefaultEncoding for bool {
    type Encoding = BoolEncoding<crate::TrueFalse>;
}
