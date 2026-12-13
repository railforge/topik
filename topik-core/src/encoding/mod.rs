mod bool;
mod numeric;
mod raw;

use bytes::Bytes;

use crate::TopikError;
pub use bool::BoolEncoding;
pub use numeric::{
    F32Encoding, F64Encoding, I32Encoding, I64Encoding, U8Encoding, U16Encoding, U32Encoding,
    U64Encoding,
};
pub use raw::{RawEncoding, StringEncoding};

pub trait Encoding<T> {
    fn encode(value: &T) -> Result<Bytes, TopikError>;

    fn decode(bytes: Bytes) -> Result<T, TopikError>;
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` has no default payload encoding",
    label = "no default encoding for this payload type",
    note = "choose one explicitly: `#[payload(encoding = YourEncoding)]`"
)]
pub trait DefaultEncoding: Sized {
    type Encoding: Encoding<Self>;
}
