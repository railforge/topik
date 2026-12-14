use std::marker::PhantomData;

use crate::encoding::Encoding;
use crate::error::TopikError;
use crate::subscribe::SubscribeBuilder;
use crate::syntax::TopicSyntax;
use bytes::Bytes;

pub mod private {
    pub trait Sealed {}
}

pub trait Topic {
    type Payload;
    type Encoding: Encoding<Self::Payload>;
    const NAME: &'static str;
}

#[doc(hidden)]
pub trait TopicWire: Topic + private::Sealed {
    type Key;
    type SubscribeBuilder: SubscribeBuilder + Send + 'static;

    const SHAPE: &'static [crate::shape::Segment];

    fn render<S: TopicSyntax>(&self) -> String;

    fn parse<S: TopicSyntax>(topic: &str) -> Result<Self::Key, TopikError>;

    fn wildcard_pattern<S: TopicSyntax>() -> String;

    fn from_key_and_payload(key: Self::Key, payload: Self::Payload) -> Self;

    fn payload(&self) -> &Self::Payload;

    fn subscribe_builder() -> Self::SubscribeBuilder;

    fn decode_payload(bytes: Bytes) -> Result<Self::Payload, TopikError>
    where
        Self: Sized,
    {
        Self::Encoding::decode(bytes)
    }

    fn display<S: TopicSyntax>(&self) -> TopicDisplay<'_, Self, S>
    where
        Self: Sized,
    {
        TopicDisplay {
            topic: self,
            protocol: PhantomData,
        }
    }
}

pub struct TopicDisplay<'a, M: TopicWire, S: TopicSyntax> {
    topic: &'a M,
    protocol: PhantomData<S>,
}

impl<'a, M: TopicWire, S: TopicSyntax> std::fmt::Display for TopicDisplay<'a, M, S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.topic.render::<S>())
    }
}

pub trait TopicEnum: Sized + Send + 'static {
    fn patterns<S: TopicSyntax>() -> Vec<String>;

    fn try_from_raw<S: TopicSyntax>(topic: &str, payload: &[u8]) -> Result<Self, TopikError>;
}
