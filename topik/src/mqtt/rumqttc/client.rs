use crate::mqtt::Mqtt;
use bytes::Bytes;
use rumqttc::{AsyncClient, EventLoop, MqttOptions, QoS};
use std::time::Duration;
use topik_core::__private::{TopicEnum, TopicWire};
use topik_core::{Encoding, TopikError};

pub struct MqttClientBuilder {
    client_id: String,
    host: String,
    port: u16,
    keep_alive: Duration,
    channel_capacity: usize,
    clean_session: bool,
    credentials: Option<(String, String)>,
    last_will: Option<rumqttc::LastWill>,
    options_modifier: Option<Box<dyn FnOnce(MqttOptions) -> MqttOptions>>,
}

impl MqttClientBuilder {
    pub fn client_id(mut self, id: impl Into<String>) -> Self {
        self.client_id = id.into();
        self
    }

    pub fn url(mut self, host: impl Into<String>, port: u16) -> Self {
        self.host = host.into();
        self.port = port;
        self
    }

    pub fn keep_alive(mut self, secs: u64) -> Self {
        self.keep_alive = Duration::from_secs(secs);
        self
    }

    pub fn channel_capacity(mut self, capacity: usize) -> Self {
        self.channel_capacity = capacity;
        self
    }

    pub fn clean_session(mut self, clean: bool) -> Self {
        self.clean_session = clean;
        self
    }

    pub fn credentials(mut self, username: impl Into<String>, password: impl Into<String>) -> Self {
        self.credentials = Some((username.into(), password.into()));
        self
    }

    pub fn last_will(mut self, will: rumqttc::LastWill) -> Self {
        self.last_will = Some(will);
        self
    }

    pub fn with_options<F>(mut self, f: F) -> Self
    where
        F: FnOnce(MqttOptions) -> MqttOptions + 'static,
    {
        self.options_modifier = Some(Box::new(f));
        self
    }

    pub fn build(self) -> (MqttClient, EventLoop) {
        let mut options = MqttOptions::new(&self.client_id, &self.host, self.port);
        options.set_keep_alive(self.keep_alive);
        options.set_clean_session(self.clean_session);

        if let Some((username, password)) = self.credentials {
            options.set_credentials(username, password);
        }

        if let Some(will) = self.last_will {
            options.set_last_will(will);
        }

        if let Some(modifier) = self.options_modifier {
            options = modifier(options);
        }

        let (client, eventloop) = AsyncClient::new(options, self.channel_capacity);
        (MqttClient { inner: client }, eventloop)
    }
}

#[derive(Clone)]
pub struct MqttClient {
    inner: AsyncClient,
}

impl MqttClient {
    pub fn builder() -> MqttClientBuilder {
        MqttClientBuilder {
            client_id: "topik-client".to_string(),
            host: "localhost".to_string(),
            port: 1883,
            keep_alive: Duration::from_secs(30),
            channel_capacity: 10,
            clean_session: true,
            credentials: None,
            last_will: None,
            options_modifier: None,
        }
    }

    pub fn inner(&self) -> &AsyncClient {
        &self.inner
    }

    pub fn pattern<M: TopicWire>(&self) -> String {
        M::wildcard_pattern::<Mqtt>()
    }

    pub fn patterns<E: TopicEnum>(&self) -> Vec<String> {
        E::patterns::<Mqtt>()
    }

    pub async fn subscribe<M: TopicWire>(&self) -> Result<(), TopikError> {
        let pattern = M::wildcard_pattern::<Mqtt>();
        self.inner
            .subscribe(pattern, QoS::AtLeastOnce)
            .await
            .map_err(|e| TopikError::Encoding(Box::new(e)))
    }

    pub async fn subscribe_many<E: TopicEnum>(&self) -> Result<(), TopikError> {
        let patterns = E::patterns::<Mqtt>();
        for pattern in patterns {
            self.inner
                .subscribe(pattern, QoS::AtLeastOnce)
                .await
                .map_err(|e| TopikError::Encoding(Box::new(e)))?;
        }
        Ok(())
    }

    pub fn publish<M: TopicWire>(&self, topic: M) -> MqttPublishBuilder<M> {
        MqttPublishBuilder {
            client: self.inner.clone(),
            topic,
            qos: QoS::AtLeastOnce,
            retain: false,
        }
    }

    pub fn parse<E: TopicEnum>(&self, topic: &str, payload: &[u8]) -> Result<E, TopikError> {
        E::try_from_raw::<Mqtt>(topic, payload)
    }

    pub fn parse_topic<M: TopicWire>(
        &self,
        topic: &str,
        payload: &[u8],
    ) -> Result<Option<M>, TopikError> {
        match M::parse::<Mqtt>(topic) {
            Ok(key) => {
                let data = M::Encoding::decode(Bytes::copy_from_slice(payload))?;
                Ok(Some(M::from_key_and_payload(key, data)))
            }
            Err(_) => Ok(None),
        }
    }

    pub async fn unsubscribe<M: TopicWire>(&self) -> Result<(), TopikError> {
        let pattern = M::wildcard_pattern::<Mqtt>();
        self.inner
            .unsubscribe(pattern)
            .await
            .map_err(|e| TopikError::Encoding(Box::new(e)))
    }

    pub fn display<M: TopicWire>(&self, topic: &M) -> String {
        topic.render::<Mqtt>()
    }
}

pub struct MqttPublishBuilder<M: TopicWire> {
    client: AsyncClient,
    topic: M,
    qos: QoS,
    retain: bool,
}

impl<M: TopicWire> MqttPublishBuilder<M> {
    pub fn qos(mut self, qos: QoS) -> Self {
        self.qos = qos;
        self
    }

    pub fn retain(mut self, retain: bool) -> Self {
        self.retain = retain;
        self
    }
}

impl<M: TopicWire + Send + 'static> std::future::IntoFuture for MqttPublishBuilder<M> {
    type Output = Result<(), TopikError>;
    type IntoFuture = std::pin::Pin<Box<dyn std::future::Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(async move {
            let topic_str = self.topic.render::<Mqtt>();
            let payload = M::Encoding::encode(self.topic.payload())?;
            self.client
                .publish(topic_str, self.qos, self.retain, payload.to_vec())
                .await
                .map_err(|e| TopikError::Encoding(Box::new(e)))
        })
    }
}
