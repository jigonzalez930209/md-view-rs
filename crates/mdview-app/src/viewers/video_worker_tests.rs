use super::*;
use std::sync::mpsc;

#[test]
fn drain_latest_order_coalesces_queued_seeks() {
    let (tx, rx) = mpsc::channel();
    assert!(
        tx.send(Order::Still {
            at: 1.0,
            width: 640,
            generation: 1,
        })
        .is_ok()
    );
    assert!(
        tx.send(Order::Still {
            at: 2.0,
            width: 640,
            generation: 2,
        })
        .is_ok()
    );
    assert!(
        tx.send(Order::Play {
            from: 3.5,
            width: 640,
            audio: true,
            generation: 3,
        })
        .is_ok()
    );
    let first = rx.recv();
    assert!(first.is_ok(), "expected first order");
    if let Ok(first) = first {
        let latest = drain_latest_order(first, &rx);
        assert!(
            matches!(
                latest,
                Order::Play {
                    from,
                    generation: 3,
                    ..
                } if (from - 3.5).abs() < f64::EPSILON
            ),
            "expected latest Play order"
        );
    }
}

#[test]
fn late_frame_drop_policy_caps_consecutive_drops() {
    let interval = 1.0 / 30.0;
    let mut dropped = 0;
    for _ in 0..MAX_CONSECUTIVE_DROPS {
        assert!(should_drop_late(1.0, interval, dropped));
        dropped += 1;
    }
    assert!(!should_drop_late(1.0, interval, dropped));
}

#[test]
fn recovery_fallbacks_never_jump_backwards() {
    assert!(RECOVERY_FALLBACKS.iter().all(|&offset| offset >= 0.0));
}
