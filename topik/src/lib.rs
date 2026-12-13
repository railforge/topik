//! Typed pub/sub topics for Rust.
//!
//! Define your topics once, get compile-time guarantees everywhere.

mod client;
pub mod inmemory;
pub mod mqtt;
mod subscriber;

// TODO: bytes cannot be a dependency for no_std compliance
pub use bytes::Bytes;
pub use client::TopikClient;
pub use subscriber::{EnumSubscriber, Subscriber};
pub use topik_core::{Topic, TopicEnum, TopikError};
pub use topik_macros::{Topic, TopicEnum};

pub mod prelude {
    pub use crate::encoding::{
        BoolEncoding, F32Encoding, F64Encoding, I32Encoding, I64Encoding, RawEncoding,
        StringEncoding, U8Encoding, U16Encoding, U32Encoding, U64Encoding,
    };
    pub use crate::inmemory::InMemoryTransport;
    pub use crate::mqtt::Mqtt;
    pub use crate::segment::{BoolRepr, BoolSegment, OnOff, OneZero, TrueFalse, YesNo};
    pub use crate::{EnumSubscriber, Subscriber, Topic, TopicEnum, TopikClient, TopikError};

    #[cfg(feature = "rumqttc")]
    pub use crate::mqtt::rumqttc::{MqttClient, MqttTransport, MqttTransportBuilder};
}

pub mod encoding {
    pub use topik_core::{
        BoolEncoding, Encoding, F32Encoding, F64Encoding, I32Encoding, I64Encoding, RawEncoding,
        StringEncoding, U8Encoding, U16Encoding, U32Encoding, U64Encoding,
    };
}

pub mod segment {
    pub use topik_core::{BoolRepr, BoolSegment, OnOff, OneZero, Segment, TrueFalse, YesNo};
}

pub mod syntax {
    pub use topik_core::TopicSyntax;
}

pub mod transport {
    pub use topik_core::transport::{MessageStream, RawMessage, Transport};
}

#[doc(hidden)]
pub mod __private {
    pub use topik_core::__private::*;
}
