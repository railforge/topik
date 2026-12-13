use crate::error::TopikError;
use crate::syntax::TopicSyntax;
use bytes::Bytes;

#[derive(Debug, Clone)]
pub struct RawMessage {
    pub topic: String,
    pub payload: Bytes,
}

pub trait MessageStream: Send {
    fn next(&mut self) -> impl Future<Output = Option<RawMessage>> + Send;
}

pub trait Transport: Send + Sync {
    type Syntax: TopicSyntax;
    type Stream: MessageStream;

    fn publish(
        &self,
        topic: String,
        payload: Bytes,
    ) -> impl Future<Output = Result<(), TopikError>> + Send;

    fn subscribe(
        &self,
        pattern: String,
    ) -> impl Future<Output = Result<Self::Stream, TopikError>> + Send;

    fn unsubscribe(&self, pattern: String) -> impl Future<Output = Result<(), TopikError>> + Send;
}
