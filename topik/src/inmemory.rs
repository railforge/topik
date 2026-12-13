use std::marker::PhantomData;
use std::sync::Arc;

use bytes::Bytes;
use tokio::sync::broadcast;
use topik_core::transport::{MessageStream, RawMessage, Transport};
use topik_core::{TopicSyntax, TopikError};

const CHANNEL_CAPACITY: usize = 1024;

pub(crate) fn matches_pattern(
    topic: &str,
    pattern: &str,
    sep: char,
    single: &str,
    multi: &str,
) -> bool {
    if topic == pattern {
        return true;
    }

    let topic_segments: Vec<&str> = topic.split(sep).collect();
    let pattern_segments: Vec<&str> = pattern.split(sep).collect();

    match_segments(&topic_segments, &pattern_segments, single, multi)
}

fn match_segments(topic: &[&str], pattern: &[&str], single: &str, multi: &str) -> bool {
    match (topic, pattern) {
        ([], []) => true,
        (_, [p]) if *p == multi => !topic.is_empty(),
        ([t, topic_rest @ ..], [p, pattern_rest @ ..]) => {
            let head_matches = *p == single || *p == *t;
            head_matches && match_segments(topic_rest, pattern_rest, single, multi)
        }
        _ => false,
    }
}

struct InMemoryInner {
    sender: broadcast::Sender<RawMessage>,
}

pub struct InMemoryTransport<S: TopicSyntax> {
    inner: Arc<InMemoryInner>,
    _protocol: PhantomData<S>,
}

impl<S: TopicSyntax> InMemoryTransport<S> {
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(CHANNEL_CAPACITY);
        InMemoryTransport {
            inner: Arc::new(InMemoryInner { sender }),
            _protocol: PhantomData,
        }
    }
}

impl<S: TopicSyntax> Default for InMemoryTransport<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: TopicSyntax> Clone for InMemoryTransport<S> {
    fn clone(&self) -> Self {
        InMemoryTransport {
            inner: Arc::clone(&self.inner),
            _protocol: PhantomData,
        }
    }
}

pub struct InMemoryStream {
    receiver: broadcast::Receiver<RawMessage>,
    pattern: String,
    sep: char,
    single: &'static str,
    multi: &'static str,
}

impl MessageStream for InMemoryStream {
    async fn next(&mut self) -> Option<RawMessage> {
        loop {
            match self.receiver.recv().await {
                Ok(msg) => {
                    if matches_pattern(&msg.topic, &self.pattern, self.sep, self.single, self.multi)
                    {
                        return Some(msg);
                    }
                    continue;
                }
                Err(broadcast::error::RecvError::Closed) => return None,
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
            }
        }
    }
}

impl<S: TopicSyntax + Send + Sync> Transport for InMemoryTransport<S> {
    type Syntax = S;
    type Stream = InMemoryStream;

    async fn publish(&self, topic: String, payload: Bytes) -> Result<(), TopikError> {
        let msg = RawMessage { topic, payload };
        let _ = self.inner.sender.send(msg);
        Ok(())
    }

    async fn subscribe(&self, pattern: String) -> Result<Self::Stream, TopikError> {
        let receiver = self.inner.sender.subscribe();
        Ok(InMemoryStream {
            receiver,
            pattern,
            sep: S::SEPARATOR,
            single: S::SINGLE_WILDCARD,
            multi: S::MULTI_WILDCARD,
        })
    }

    async fn unsubscribe(&self, _pattern: String) -> Result<(), TopikError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mqtt_exact_match() {
        assert!(matches_pattern(
            "sensors/42/temperature",
            "sensors/42/temperature",
            '/',
            "+",
            "#"
        ));
    }

    #[test]
    fn mqtt_single_wildcard() {
        assert!(matches_pattern(
            "sensors/42/temperature",
            "sensors/+/temperature",
            '/',
            "+",
            "#"
        ));
    }

    #[test]
    fn mqtt_single_wildcard_no_match() {
        assert!(!matches_pattern(
            "sensors/42/temperature",
            "sensors/+/humidity",
            '/',
            "+",
            "#"
        ));
    }

    #[test]
    fn mqtt_multi_wildcard() {
        assert!(matches_pattern(
            "sensors/42/temperature",
            "sensors/#",
            '/',
            "+",
            "#"
        ));
    }

    #[test]
    fn mqtt_multi_wildcard_deep() {
        assert!(matches_pattern(
            "sensors/42/temperature/raw",
            "sensors/#",
            '/',
            "+",
            "#"
        ));
    }

    #[test]
    fn mqtt_multi_wildcard_no_match_empty() {
        assert!(!matches_pattern("sensors", "sensors/#", '/', "+", "#"));
    }

    #[test]
    fn mqtt_multiple_single_wildcards() {
        assert!(matches_pattern(
            "sensors/42/temperature",
            "sensors/+/+",
            '/',
            "+",
            "#"
        ));
    }
}
