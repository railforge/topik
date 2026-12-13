#![allow(dead_code)]

use bytes::Bytes;

use topik::__private::TopicWire;
use topik::Topic;
use topik::mqtt::Mqtt;
use topik::segment::{BoolSegment, OnOff, OneZero, Segment, TrueFalse, YesNo};

#[derive(Topic)]
#[topic(segments("device", device_id, "active", state))]
struct DeviceState {
    device_id: u64,
    state: BoolSegment<OneZero>,
    #[payload]
    data: Bytes,
}

#[derive(Topic)]
#[topic(segments("home", room, "light", state))]
struct LightState {
    room: String,
    state: BoolSegment<TrueFalse>,
    #[payload]
    data: Bytes,
}

#[derive(Topic)]
#[topic(segments("switch", device_id, state))]
struct SwitchState {
    device_id: u64,
    state: BoolSegment<YesNo>,
    #[payload]
    data: Bytes,
}

#[derive(Topic)]
#[topic(segments("relay", device_id, state))]
struct RelayState {
    device_id: u64,
    state: BoolSegment<OnOff>,
    #[payload]
    data: Bytes,
}

macro_rules! bool_repr_tests {
    (
        $name:ident => $struct:ident : $repr:ty,
        true topic  $true_topic:expr,
        false topic $false_topic:expr,
        invalid     $invalid_topic:expr,
        with true  $true_val:expr,
        with false $false_val:expr
    ) => {
        #[test]
        fn $name() {
            // render
            assert_eq!($true_val.render::<Mqtt>(), $true_topic);
            assert_eq!($false_val.render::<Mqtt>(), $false_topic);

            // parse
            let t = $struct::parse::<Mqtt>($true_topic).unwrap();
            assert!(t.state.as_bool());
            let f = $struct::parse::<Mqtt>($false_topic).unwrap();
            assert!(!f.state.as_bool());

            // invalid values rejected
            assert!($struct::parse::<Mqtt>($invalid_topic).is_err());

            // round trip
            let key = $struct::parse::<Mqtt>(&$true_val.render::<Mqtt>()).unwrap();
            assert!(key.state.as_bool());
        }
    };
}

bool_repr_tests!(
    bool_onezero => DeviceState : BoolSegment<OneZero>,
    true topic  "device/1/active/1",
    false topic "device/1/active/0",
    invalid     "device/1/active/yes",
    with true  DeviceState { device_id: 1, state: BoolSegment::from(true),  data: Bytes::new() },
    with false DeviceState { device_id: 1, state: BoolSegment::from(false), data: Bytes::new() }
);

bool_repr_tests!(
    bool_truefalse => LightState : BoolSegment<TrueFalse>,
    true topic  "home/living/light/true",
    false topic "home/living/light/false",
    invalid     "home/living/light/1",
    with true  LightState { room: "living".to_string(), state: BoolSegment::from(true),  data: Bytes::new() },
    with false LightState { room: "living".to_string(), state: BoolSegment::from(false), data: Bytes::new() }
);

bool_repr_tests!(
    bool_yesno => SwitchState : BoolSegment<YesNo>,
    true topic  "switch/5/yes",
    false topic "switch/5/no",
    invalid     "switch/5/1",
    with true  SwitchState { device_id: 5, state: BoolSegment::from(true),  data: Bytes::new() },
    with false SwitchState { device_id: 5, state: BoolSegment::from(false), data: Bytes::new() }
);

bool_repr_tests!(
    bool_onoff => RelayState : BoolSegment<OnOff>,
    true topic  "relay/3/on",
    false topic "relay/3/off",
    invalid     "relay/3/0",
    with true  RelayState { device_id: 3, state: BoolSegment::from(true),  data: Bytes::new() },
    with false RelayState { device_id: 3, state: BoolSegment::from(false), data: Bytes::new() }
);

#[test]
fn string_segment_renders() {
    let topic = LightState {
        room: "kitchen".to_string(),
        state: BoolSegment::from(false),
        data: Bytes::new(),
    };
    assert_eq!(topic.render::<Mqtt>(), "home/kitchen/light/false");
}

#[test]
fn string_segment_parses() {
    let key = LightState::parse::<Mqtt>("home/living/light/true").unwrap();
    assert_eq!(key.room, "living");
}

#[test]
fn string_segment_round_trip() {
    let topic = LightState {
        room: "bedroom".to_string(),
        state: BoolSegment::from(true),
        data: Bytes::new(),
    };
    let rendered = topic.render::<Mqtt>();
    let key = LightState::parse::<Mqtt>(&rendered).unwrap();
    assert_eq!(key.room, "bedroom");
    assert!(key.state.as_bool());
}

macro_rules! int_segment_tests {
    ($($name:ident => $ty:ty),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                for v in [0 as $ty, 1 as $ty, <$ty>::MIN, <$ty>::MAX] {
                    let rendered = v.render();
                    assert_eq!(<$ty as Segment>::parse(&rendered).unwrap(), v);
                }
            }
        )+
    };
}

int_segment_tests!(
    u8_segment_round_trip => u8,
    u16_segment_round_trip => u16,
    u32_segment_round_trip => u32,
    u64_segment_round_trip => u64,
    u128_segment_round_trip => u128,
    usize_segment_round_trip => usize,
    i8_segment_round_trip => i8,
    i16_segment_round_trip => i16,
    i32_segment_round_trip => i32,
    i64_segment_round_trip => i64,
    i128_segment_round_trip => i128,
    isize_segment_round_trip => isize,
);

#[test]
fn integer_segments_reject_out_of_range() {
    assert!(<i8 as Segment>::parse("128").is_err());
    assert!(<i16 as Segment>::parse("32768").is_err());
    assert!(<u128 as Segment>::parse("-1").is_err());
    assert!(<usize as Segment>::parse("-1").is_err());
    assert!(<u8 as Segment>::parse("").is_err());
}

#[test]
fn i128_min_round_trips() {
    let v = i128::MIN;
    let rendered = v.render();
    assert_eq!(<i128 as Segment>::parse(&rendered).unwrap(), v);
}

#[test]
fn parse_rejects_trailing_segments() {
    let err = DeviceState::parse::<Mqtt>("device/1/active/1/extra").unwrap_err();
    match err {
        topik_core::TopikError::ParseError { reason, .. } => {
            assert!(
                reason.contains("expected 4 segments"),
                "unexpected reason: {reason}"
            );
        }
        other => panic!("expected ParseError, got: {other:?}"),
    }
}

#[test]
fn parse_rejects_too_few_segments() {
    let err = DeviceState::parse::<Mqtt>("device/1/active").unwrap_err();
    assert!(matches!(err, topik_core::TopikError::ParseError { .. }));
}
