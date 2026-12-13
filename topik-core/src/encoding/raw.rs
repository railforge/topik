use bytes::Bytes;

use super::{DefaultEncoding, Encoding};
use crate::TopikError;

pub struct RawEncoding;

impl Encoding<Bytes> for RawEncoding {
    fn encode(value: &Bytes) -> Result<Bytes, TopikError> {
        Ok(value.clone())
    }

    fn decode(bytes: Bytes) -> Result<Bytes, TopikError> {
        Ok(bytes)
    }
}

impl DefaultEncoding for Bytes {
    type Encoding = RawEncoding;
}

pub struct StringEncoding;

impl Encoding<String> for StringEncoding {
    fn encode(value: &String) -> Result<Bytes, TopikError> {
        Ok(Bytes::from(value.clone()))
    }

    fn decode(bytes: Bytes) -> Result<String, TopikError> {
        String::from_utf8(bytes.into()).map_err(|e| TopikError::Encoding(Box::new(e)))
    }
}

impl DefaultEncoding for String {
    type Encoding = StringEncoding;
}
