//! Simulates a downnstream crate and checks whether dependencies are correctly
//! exported by `topik`.
//!
//! Currently topik depends on `Bytes` due to it working with rumqttc which builds
//! on top of the tokio runtime. In the future topik will try to be runtime agnostic
//! and no_std compliant, so dependencies will change.
//!
//! The crate checks against every build-in payload. It won't compile of paths are
//! unqualified or leaky.

use topik::{Bytes, Topic, TopicEnum};

#[derive(Topic)]
#[topic(segments("sensors", device_id, "temperature"))]
pub struct F32Topic {
    pub device_id: u64,
    #[payload]
    pub data: f32,
}

#[derive(Topic)]
#[topic(segments("sensors", device_id, "humidity"))]
pub struct F64Topic {
    pub device_id: u64,
    #[payload]
    pub data: f64,
}

#[derive(Topic)]
#[topic(segments("sensors", device_id, "count"))]
pub struct U64Topic {
    pub device_id: u64,
    #[payload]
    pub data: u64,
}

#[derive(Topic)]
#[topic(segments("sensors", device_id, "u32"))]
pub struct U32Topic {
    pub device_id: u64,
    #[payload]
    pub data: u32,
}

#[derive(Topic)]
#[topic(segments("sensors", device_id, "u16"))]
pub struct U16Topic {
    pub device_id: u64,
    #[payload]
    pub data: u16,
}

#[derive(Topic)]
#[topic(segments("sensors", device_id, "u8"))]
pub struct U8Topic {
    pub device_id: u64,
    #[payload]
    pub data: u8,
}

#[derive(Topic)]
#[topic(segments("sensors", device_id, "offset"))]
pub struct I64Topic {
    pub device_id: u64,
    #[payload]
    pub data: i64,
}

#[derive(Topic)]
#[topic(segments("sensors", device_id, "delta"))]
pub struct I32Topic {
    pub device_id: u64,
    #[payload]
    pub data: i32,
}

#[derive(Topic)]
#[topic(segments("devices", device_id, "status"))]
pub struct StringTopic {
    pub device_id: u64,
    #[payload]
    pub data: String,
}

#[derive(Topic)]
#[topic(segments("devices", device_id, "raw", kind))]
pub struct RawTopic {
    pub device_id: u64,
    pub kind: String,
    #[payload]
    pub blob: Bytes,
}

#[derive(Topic)]
#[topic(segments("devices", device_id, "active"))]
pub struct BoolTopic {
    pub device_id: u64,
    #[payload]
    pub data: bool,
}

#[derive(Topic)]
#[topic(segments("devices", device_id, "enabled"))]
pub struct CustomBoolTopic {
    pub device_id: u64,
    #[payload(encoding = ::topik::encoding::BoolEncoding<::topik::segment::OneZero>)]
    pub data: bool,
}

#[derive(TopicEnum)]
pub enum AllTopics {
    F32(F32Topic),
    F64(F64Topic),
    U8(U8Topic),
    U16(U16Topic),
    U32(U32Topic),
    U64(U64Topic),
    I32(I32Topic),
    I64(I64Topic),
    String(StringTopic),
    Raw(RawTopic),
    Bool(BoolTopic),
    CustomBool(CustomBoolTopic),
}

#[test]
fn derived_topics_compile() {
    assert_eq!(F32Topic::NAME, "F32Topic");
    assert_eq!(BoolTopic::NAME, "BoolTopic");
}

#[derive(Topic)]
#[topic(segments("overlapping", "literal"))]
pub struct LiteralTopic {
    #[payload]
    pub data: f32,
}

#[derive(Topic)]
#[topic(segments("overlapping", id))]
pub struct DynamicTopic {
    pub id: u64,
    #[payload]
    pub data: f32,
}

#[derive(TopicEnum)]
#[topic_enum(allow(overlap))]
pub enum OverlappingTopics {
    Literal(LiteralTopic),
    Dynamic(DynamicTopic),
}
