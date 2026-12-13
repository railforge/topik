use std::future::{Future, IntoFuture};
use std::marker::PhantomData;
use std::pin::Pin;
use topik_core::__private::{SubscribeBuilder, TopicEnum, TopicWire, Transport};
use topik_core::{Encoding, TopikError};

use crate::subscriber::{EnumSubscriber, Subscriber};

pub struct TopikClient<T: Transport> {
    transport: T,
}

impl<T: Transport> TopikClient<T> {
    pub fn new(transport: T) -> Self {
        TopikClient { transport }
    }

    pub fn pattern<M: TopicWire>(&self) -> String {
        M::wildcard_pattern::<T::Syntax>()
    }

    pub fn patterns<E: TopicEnum>(&self) -> Vec<String> {
        E::patterns::<T::Syntax>()
    }

    pub async fn publish<M: TopicWire>(&self, topic: M) -> Result<(), TopikError> {
        let topic_str = topic.render::<T::Syntax>();
        let payload = M::Encoding::encode(topic.payload())?;
        self.transport.publish(topic_str, payload).await
    }

    pub fn subscribe<M: TopicWire>(&self) -> TopikSubscribeBuilder<'_, T, M>
    where
        T: Clone,
    {
        TopikSubscribeBuilder {
            client: self,
            inner: M::subscribe_builder(),
        }
    }

    pub async fn subscribe_many<E: TopicEnum>(&self) -> Result<EnumSubscriber<E>, TopikError>
    where
        T: Clone + 'static,
        T::Stream: Send + 'static,
    {
        let patterns = E::patterns::<T::Syntax>();

        let mut streams = Vec::new();
        for pattern in patterns {
            let stream = self.transport.subscribe(pattern).await?;
            streams.push(stream);
        }

        Ok(EnumSubscriber::new::<T>(streams))
    }

    pub fn display<M: TopicWire>(&self, topic: &M) -> String {
        topic.render::<T::Syntax>()
    }
}

impl<T: Transport + Clone> Clone for TopikClient<T> {
    fn clone(&self) -> Self {
        TopikClient {
            transport: self.transport.clone(),
        }
    }
}

pub struct TopikSubscribeBuilder<'a, T: Transport + Clone, M: TopicWire> {
    client: &'a TopikClient<T>,
    inner: M::SubscribeBuilder,
}

impl<'a, T: Transport + Clone, M: TopicWire> TopikSubscribeBuilder<'a, T, M> {
    pub fn pin<F>(mut self, f: F) -> Self
    where
        F: FnOnce(M::SubscribeBuilder) -> M::SubscribeBuilder,
    {
        self.inner = f(self.inner);
        self
    }
}

impl<'a, T: Transport + Clone, M: TopicWire> IntoFuture for TopikSubscribeBuilder<'a, T, M> {
    type Output = Result<Subscriber<T, M>, TopikError>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send + 'a>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let pattern = self.inner.build_pattern::<T::Syntax>();
            let stream = self.client.transport.subscribe(pattern.clone()).await?;

            Ok(Subscriber {
                stream,
                pattern,
                transport: self.client.transport.clone(),
                _topic: PhantomData,
            })
        })
    }
}
