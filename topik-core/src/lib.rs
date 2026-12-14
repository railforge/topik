mod encoding;
mod error;
mod segments;
mod shape;
mod subscribe;
pub mod syntax;
mod topic;
pub mod transport;

pub use encoding::{
    BoolEncoding, Encoding, F32Encoding, F64Encoding, I32Encoding, I64Encoding, RawEncoding,
    StringEncoding, U8Encoding, U16Encoding, U32Encoding, U64Encoding,
};
pub use error::TopikError;
pub use segments::{BoolRepr, BoolSegment, OnOff, OneZero, Segment, TrueFalse, YesNo};
pub use subscribe::SubscribeBuilder;
pub use syntax::TopicSyntax;
pub use topic::{Topic, TopicEnum};

#[doc(hidden)]
pub mod __private {
    pub use crate::encoding::DefaultEncoding;
    pub use crate::shape::{
        Segment as TopicShapeSegment, accepts_same_text, overlaps, same_shape, str_eq,
    };
    pub use crate::subscribe::SubscribeBuilder;
    pub use crate::topic::private::Sealed;
    pub use crate::topic::{TopicEnum, TopicWire};
    pub use crate::transport::{MessageStream, RawMessage, Transport};

    pub use bytes::Bytes;
    pub use std::borrow::Cow;
    pub use std::string::String;
    pub use std::vec::Vec;
}
