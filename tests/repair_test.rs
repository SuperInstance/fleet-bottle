use chrono::{Duration, Utc};
use fleet_bottle::*;

fn text(s: &str) -> BottleBuilder {
    Bottle::builder("a").payload(BottlePayload::Text(s.into()))
}

fn report(confidence: f64) -> Bottle {
    Bottle::builder("a")
        .payload(BottlePayload::Discovery(
            serde_json::from_value(
                serde_json::json!({"subject": "s", "details": [], "confidence": 0.0}),
            )
            .map(|mut r: DiscoveryReport| {
                r.confidence = confidence;
                r
            })
            .unwrap(),
        ))
        .build()
}

#[test]
fn a_bad_frame_does_not_take_good_ones_with_it() {
    let t = MemoryTransport::new(WireFormat::Json);
    t.send(&text("one").build()).unwrap();
    t.inject_raw(b"junk".to_vec());
    t.send(&text("two").build()).unwrap();
    assert!(t.receive().is_err());
    assert_eq!(t.receive().unwrap().len(), 2);
}

#[test]
fn urgent_first_and_expired_not_delivered() {
    let t = MemoryTransport::new(WireFormat::BinaryV1);
    let priorities = [
        Priority::Low,
        Priority::Emergency,
        Priority::Normal,
        Priority::High,
    ];
    // Small fixed-seed generator; compare with picking the best one by one.
    let mut seed = 7u64;
    for _ in 0..50 {
        let mut model: Vec<Bottle> = Vec::new();
        for i in 0..8 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mut b = text(&i.to_string()).priority(priorities[(seed >> 33) as usize % 4]);
            let expired = (seed >> 40) & 3 == 0;
            if expired {
                b = b.ttl(Duration::seconds(-60));
            }
            let b = b.build();
            t.send(&b).unwrap();
            if !expired {
                model.push(b);
            }
        }
        let mut expected = Vec::new();
        while !model.is_empty() {
            let top = model.iter().map(|b| b.priority).max().unwrap();
            let i = model.iter().position(|b| b.priority == top).unwrap();
            expected.push(model.remove(i));
        }
        assert_eq!(t.receive().unwrap(), expected);
    }
}

#[test]
fn what_cannot_be_read_back_is_not_written() {
    for bad in [f64::NAN, f64::INFINITY] {
        assert!(encode(&report(bad), WireFormat::Json).is_err());
        assert!(encode(&report(bad), WireFormat::BinaryV1).is_err());
    }
    let mut seed = 3u64;
    for _ in 0..2000 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let b = report((seed >> 11) as f64 / (1u64 << 53) as f64);
        assert_eq!(decode(&encode(&b, WireFormat::Json).unwrap()).unwrap(), b);
    }
}

#[test]
fn huge_ttl_does_not_panic() {
    let b = text("x").ttl(Duration::MAX).build();
    assert!(!b.is_expired(Utc::now()));
    assert_eq!(b.expires_at(), None);
}

#[test]
fn frames_with_extra_bytes_or_unknown_version_are_refused() {
    let mut frame = encode(&text("x").build(), WireFormat::BinaryV1).unwrap();
    frame.push(0);
    assert!(decode(&frame).is_err());
    frame.pop();
    frame[4] = 9;
    assert!(matches!(
        decode(&frame),
        Err(WireError::UnsupportedVersion(9))
    ));
}
