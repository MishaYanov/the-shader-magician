#[path = "../gameplay/areas/eternal-city/city_rules.rs"]
mod rules;
use rules::*;
#[test]
fn failed_order_preserves_fires_then_rebuilds() {
    let mut pair = [0, 0];
    for i in [1, 2, 3, 5] {
        assert!(ignite(&mut pair, i));
    }
    assert!(!ignite(&mut pair, 4));
    assert_eq!(pair, [3, 5]);
    assert!(ignite(&mut pair, 3));
    assert_eq!(pair, [3, 5]);
    for i in [1, 3, 2, 5, 4, 6] {
        assert!(ignite(&mut pair, i));
    }
    assert_eq!(pair, [4, 6]);
}
#[test]
fn jets_alternate_and_leave_a_landing() {
    for t in 0..204 {
        assert!(!(jet(t, 1) == 2 && jet(t, 2) == 2));
    }
    assert_eq!(jet(47, 0), 1);
    assert_eq!(jet(48, 0), 2);
    assert_eq!(jet(84, 0), 0);
}
#[test]
fn fountain_blocks_bull_not_side_escape() {
    assert!(!clear([-9., 0.], [9., 0.], 0.65));
    assert!(clear([-9., 4.1], [9., 4.1], 0.35));
}

#[test]
fn blocked_shot_waits_and_fountain_rejoins() {
    let p = [5., 0.];
    assert!(escape_lane(p, [9., 0.], None, 0, 0));
    assert!(!escape_lane(p, [9., 0.], Some(([5., -4.], [5., 4.])), 0, 0));
    for b in [[3.83, 0.], [-3.83, 0.], [0., 3.83], [0., -3.83]] {
        assert!(clear(b, PATROL[rejoin(b).unwrap()], 0.55));
    }
}
