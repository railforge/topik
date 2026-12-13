use std::marker::PhantomData;
use tokio::sync::mpsc;
use topik_core::__private::{MessageStream, TopicEnum, TopicWire, Transport};
use topik_core::{Encoding, TopikError};

pub struct Subscriber<T: Transport + Clone, M: TopicWire> {
    pub(crate) stream: T::Stream,
    pub(crate) pattern: String,
    pub(crate) transport: T,
    pub(crate) _topic: PhantomData<M>,
}

impl<T: Transport + Clone, M: TopicWire> Subscriber<T, M> {
    pub async fn next(&mut self) -> Option<M> {
        loop {
            let raw = self.stream.next().await?;

            let key = match M::parse::<T::Syntax>(&raw.topic) {
                Ok(key) => key,
                Err(_) => continue,
            };

            let payload = match M::Encoding::decode(raw.payload) {
                Ok(payload) => payload,
                Err(_) => continue,
            };

            return Some(M::from_key_and_payload(key, payload));
        }
    }

    pub async fn unsubscribe(self) -> Result<(), TopikError> {
        self.transport.unsubscribe(self.pattern).await
    }

    pub fn pattern(&self) -> &str {
        &self.pattern
    }
}

pub struct EnumSubscriber<E: TopicEnum> {
    receiver: mpsc::Receiver<E>,
}

impl<E: TopicEnum> EnumSubscriber<E> {
    pub(crate) fn new<T: Transport + Clone + 'static>(streams: Vec<T::Stream>) -> Self
    where
        T::Stream: Send + 'static,
    {
        let (tx, rx) = mpsc::channel(256);

        for mut stream in streams {
            let tx = tx.clone();
            tokio::spawn(async move {
                while let Some(raw) = stream.next().await {
                    if let Ok(event) = E::try_from_raw::<T::Syntax>(&raw.topic, &raw.payload)
                        && tx.send(event).await.is_err()
                    {
                        break;
                    }
                }
            });
        }

        EnumSubscriber { receiver: rx }
    }

    pub async fn next(&mut self) -> Option<E> {
        self.receiver.recv().await
    }
}
