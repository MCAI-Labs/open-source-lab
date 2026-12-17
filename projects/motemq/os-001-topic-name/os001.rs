use mqtt_protocol::{PROTOCOL_ERROR, Packet, Version, read, valid_topic_name};

#[test]
fn byte_boundaries() {
    assert!(valid_topic_name(&"a".repeat(171)));
    assert!(valid_topic_name(&"a".repeat(512)));
    assert!(!valid_topic_name(&"a".repeat(513)));
    assert!(valid_topic_name(&("屏".repeat(170) + "aa")));
    assert!(!valid_topic_name(&"屏".repeat(171)));
}

#[test]
fn concrete_names() {
    for name in ["", "room/+/temp", "room/#", "a\0b"] {
        assert!(!valid_topic_name(name));
    }
    assert!(valid_topic_name("room/温度"));
    assert!(valid_topic_name("/"));
}

// The fixtures contain one complete QoS 0 PUBLISH with no payload.
async fn parse(mut bytes: &[u8]) -> Result<Packet, u8> {
    let frame = read(&mut bytes).await.expect("complete MQTT frame");
    assert!(bytes.is_empty());
    frame.packet(Version::V5)
}

#[tokio::test]
async fn slash_is_a_name() {
    let packet = parse(&[0x30, 4, 0, 1, b'/', 0]).await;
    assert!(matches!(packet, Ok(Packet::Publish { topic, .. }) if topic == "/"));
}

#[tokio::test]
async fn wildcard_is_rejected() {
    let packet = parse(&[0x30, 4, 0, 1, b'+', 0]).await;
    assert!(matches!(packet, Err(0x90)));
}

#[tokio::test]
async fn empty_without_alias() {
    assert_eq!(PROTOCOL_ERROR, 0x82);
    assert!(matches!(
        parse(&[0x30, 3, 0, 0, 0]).await,
        Err(PROTOCOL_ERROR)
    ));
}

#[tokio::test]
async fn empty_with_alias() {
    let packet = parse(&[0x30, 6, 0, 0, 3, 0x23, 0, 1]).await;
    assert!(
        matches!(packet, Ok(Packet::Publish { topic, properties, .. })
        if topic.is_empty() && properties.topic_alias == Some(1))
    );
}
