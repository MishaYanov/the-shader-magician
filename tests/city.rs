#[path = "../gameplay/areas/eternal-city/city_rules.rs"]
mod rules;
use rules::*;

#[test]
fn jump_buffer_needs_a_fresh_press_in_the_final_six_ticks() {
    for (ticks, queue) in [(7, false), (6, true), (1, true)] {
        let mut m = Motion::default();
        let p = [0., 17.];
        m.step(p, [0, 0], false, true, 0, 1. / 60.);
        assert_eq!(m.jump, 46);
        for i in (0..46).rev() {
            m.step(p, [0, 0], false, i == ticks, 0, 1. / 60.);
            if i == ticks {
                assert_eq!(m.buffered, queue);
                assert_eq!(m.jump, ticks);
            }
        }
        assert_eq!(m.jump, if queue { 46 } else { 0 });
        assert!(!m.buffered);
        for _ in 0..46 {
            m.step(p, [0, 0], false, false, 0, 1. / 60.);
        }
        assert_eq!(m.jump, 0);
    }
}

#[test]
fn releasing_velora_carries_the_jump_but_landing_returns_control() {
    let mut p = [-18.9, 1.4];
    let mut m = Motion::default();
    for i in 0..46 {
        let axis = if i < 10 { [0, -1] } else { [0, 0] };
        p = m.step(p, axis, i == 0, i == 0, 0, 1. / 60.);
        assert_eq!(m.velocity, [0., -7.8]);
    }
    assert!((p[1] - (1.4 - 46. * 0.13)).abs() < 0.001);
    assert_eq!(m.step(p, [0, 0], false, false, 0, 1. / 60.), p);
    assert_eq!(m.velocity, [0.; 2]);
}

#[test]
fn steering_cannot_reverse_a_jump_instantly_or_push_through_solid_cover() {
    let mut m = Motion::default();
    let p = m.step([0., 17.], [1, 1], true, true, 0, 1. / 60.);
    assert!((dist([0., 17.], p) - 0.13).abs() < 0.001);
    let q = m.step(p, [-1, -1], true, false, 0, 1. / 60.);
    assert!(q[0] > p[0] && q[1] > p[1]);
    for (start, mask) in [([-3.55, 0.], 0), ([24.45, -1.08], 2)] {
        let mut m = Motion::default();
        assert_eq!(m.step(start, [1, 0], true, true, mask, 1. / 60.), start);
        assert_eq!(m.velocity, [0.; 2]);
    }
}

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
        assert!(!(jet(t, 1, 0) == 2 && jet(t, 2, 0) == 2));
    }
    assert_eq!(jet(47, 0, 0), 1);
    assert_eq!(jet(48, 0, 0), 2);
    assert_eq!(jet(84, 0, 0), 0);
}
#[test]
fn fountain_blocks_bull_not_side_escape() {
    assert!(!clear([-9., 0.], [9., 0.], 0.65));
    assert!(clear([-9., 4.1], [9., 4.1], 0.35));
}

#[test]
fn stone_and_raised_cover_break_sight_and_deny_a_run_up() {
    assert!(!bull_notice([-3.9, 0.], [3.9, 0.], 0));
    assert!(!bull_room([-3.9, 0.], [8., 1.], 0));
    let (b, p) = ([25.6, -2.75], [25.6, 0.5]);
    assert!(bull_notice(b, p, 0));
    assert!(bull_room(b, p, 0));
    assert!(!bull_notice(b, p, 2));
    assert!(!bull_room(b, p, 2));
    assert!(bull_notice(b, p, 1));
    assert!(!bull_notice([5.55, 8.], [5.55, 10.], 0));
}

#[test]
fn investigation_selects_the_open_side_of_the_last_sound() {
    for side in [-1., 1.] {
        for bank in [-1., 1.] {
            let b = [3.85 * bank, 0.];
            let goal = [-8. * bank, 4. * side];
            let corner = waypoint(investigate(b, goal, 0).unwrap());
            assert!(corner[1] * side > 0.);
            assert!(bull_lane(b, corner, 0.55, 0));
            assert!(bull_lane(corner, goal, 0.65, 0));
            assert!(bull_room(corner, goal, 0));
        }
    }
}

#[test]
fn only_a_sign_diversion_that_reaches_the_bellows_buys_extra_time() {
    let sign = WORKS[6];
    assert_eq!(rest_after_rush(false, false, sign), RECOVERY);
    assert_eq!(rest_after_rush(true, true, sign), RECOVERY);
    assert_eq!(rest_after_rush(true, true, [-3.9, 0.]), RECOVERY);
    assert_eq!(rest_after_rush(true, false, sign), 240);
    assert!(BELLOWS > RECOVERY + AIM_LOCK);
    assert!(BELLOWS as f32 * 7.8 / 60. > dist(WORKS[6], WORKS[3]));
}

#[test]
fn blocked_shot_waits_and_fountain_rejoins() {
    let p = [5., 0.];
    assert!(escape_lane(p, [9., 0.], None, 0, 0, 0));
    assert!(!escape_lane(p, [9., 0.], Some(([5., -4.], [5., 4.])), 0, 0, 0));
    for b in [[3.83, 0.], [-3.83, 0.], [0., 3.83], [0., -3.83]] {
        assert!(clear(b, PATROL[rejoin(b).unwrap()], 0.55));
    }
}

#[test]
fn only_textura_leaves_the_attack_slot_open() {
    for (specula, lumina, defense) in [
        (false, false, Defense::Textura),
        (true, false, Defense::Specula),
        (false, true, Defense::Lumina),
    ] {
        let active = Defense::held(0, true, true, specula, lumina);
        assert_eq!(active, defense);
        assert_eq!(active.allows_attack(), defense == Defense::Textura);
        let running = Defense::held(active as i32, false, true, specula, lumina);
        assert_eq!(running, Defense::Release);
        assert_eq!(Defense::held(running as i32, true, true, specula, lumina), running);
        let released = Defense::held(running as i32, true, false, specula, lumina);
        assert_eq!(released, Defense::Off);
        assert!(released.allows_attack());
        assert_eq!(Defense::held(released as i32, true, true, specula, lumina), defense);
    }
}

#[test]
fn revealed_clocks_count_down_to_the_actual_danger_edges() {
    for i in 0..GRATES.len() {
        for t in 0..408 {
            let (phase, ticks) = jet_clock(t, i, 0);
            let danger = phase == 2;
            assert!((1..=168).contains(&ticks));
            assert_eq!(danger, jet(t, i, 0) == 2);
            assert_eq!(danger, jet(t + ticks - 1, i, 0) == 2);
            assert_ne!(danger, jet(t + ticks, i, 0) == 2);
        }
    }
    assert_eq!(jet_clock(0, 0, 0), (1, 48));
    assert_eq!(jet_clock(48, 0, 0), (2, 36));
    assert_eq!(jet_clock(84, 0, 0), (0, 168));
}

#[test]
fn every_bellows_impact_gives_both_east_valves_a_full_warning_before_fire() {
    for start in 0..204 {
        for i in 1..=2 {
            let (phase, first) = jet_clock(start, i, BELLOWS);
            assert_eq!(phase, 0);
            assert!(first >= BELLOWS);
            for elapsed in 0..first {
                let (phase, left) = jet_clock(start + elapsed, i, BELLOWS - elapsed);
                assert_eq!(left, first - elapsed);
                assert_eq!(phase, i32::from(left <= 48));
            }
            assert_eq!(jet(start + first, i, 0), 2);
        }
        assert_eq!(jet_clock(start, 0, BELLOWS), jet_clock(start, 0, 0));
    }
}

#[test]
fn raised_stone_blocks_the_echo_reading_a_cast_and_the_projectile_lane() {
    let target = [25.34, -3.6];
    assert!(echo_sight(1, target, 0));
    assert!(echo_sight(1, target, 1));
    assert!(!echo_sight(1, target, 2));
    assert!(!echo_sight(1, [16., 3.68], 0));
    let ray = echo_line(ECHO[1], target);
    assert!((dist(ECHO[1], ray) - 12.).abs() < 0.0001);
    assert!(IMPRINT_TICKS > AIM_LOCK);
}

#[test]
fn overhead_cursor_follows_snap_and_rejects_stone_or_distance_before_a_click() {
    assert_eq!(cast_target([13., 0.], [-3., 0.], true), (WORKS[6], 7, 0));
    assert_eq!(cast_target([-5., 0.], [14., 0.], true), (WORKS[6], 0, OBSTRUCTED));
    assert_eq!(cast_target([-7., 0.], [15., 0.], true), (WORKS[6], 0, OUT_OF_RANGE));
    assert_eq!(cast_target([13., 0.], [-3., 0.], false), ([10., 0.], 0, 0));
}
