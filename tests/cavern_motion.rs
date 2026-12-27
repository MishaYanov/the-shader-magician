#[path = "../gameplay/areas/crystal-caverns/cavern_course.rs"]
mod cavern_course;
use cavern_course::DROP;
#[path = "../gameplay/areas/crystal-caverns/cavern_motion.rs"]
mod cavern_motion;
use cavern_motion::Motion;
fn powered(x: f32) -> Motion {
    Motion {
        x,
        velora: true,
        ..Motion::default()
    }
}
fn shift(x: f32) -> bool {
    [
        (5.0, 9.0),
        (17.6, 25.0),
        (29.0, 34.0),
        (46.0, 59.0),
        (76.0, 101.0),
        (120.0, 133.0),
        (151.0, 164.0),
        (184.0, 211.0),
        (228.0, 242.0),
        (261.3, 273.0),
        (280.0, 291.0),
    ]
    .iter()
    .any(|&(a, b)| x >= a && x < b)
}
#[test]
fn full_escape_at_varied_frame_rates() {
    for hz in [15, 30, 60, 144] {
        let mut m = powered(1.);
        let mut seen = 0;
        let mut threats = 0;
        let mut fell = false;
        let mut jumps = [61., 103.5, 134.5, 193.8, 243., 259.]
            .into_iter()
            .peekable();
        let mut start = 0;
        let mut elapsed = 0.;
        let mut previous = 0;
        let mut strikes = 0;
        for frame in 0..hz * 85 {
            let prev = m;
            let jump = jumps.next_if(|&x| m.x >= x).is_some();
            if m.phase > 0 && start == 0 {
                start = frame;
            }
            if m.threat != 0 && previous == 0 {
                strikes += 1
            }
            previous = m.threat;
            elapsed = (frame - start) as f32 / hz as f32;

            assert!(
                !m.step(1. / hz as f32, 1., shift(m.x), jump, false),
                "{hz} {frame} {prev:?}"
            );
            seen |= 1 << m.phase;
            threats |= 1 << m.threat;
            if m.x < DROP {
                assert!(m.y >= 0., "{m:?}");
            }
            fell |= m.x > DROP + 2. && m.y < -1. && !m.grounded;
            if m.solved {
                break;
            }
        }
        println!("Hz {hz} chase {elapsed}s");
        assert!((58.0..=63.0).contains(&elapsed));
        assert_eq!(strikes, 8);
        assert_eq!(seen, 15, "{m:?}");
        assert_eq!(threats, 13);
        assert!(m.solved && fell);
    }
}
#[test]
fn walk_escape_and_capture_restart() {
    for x in [99., 191.] {
        let mut m = powered(x);
        for _ in 0..100 {
            assert!(!m.step(0.016, 1., false, false, false));
        }
        assert!(m.x > x + 4.);
        let mut m = powered(x);
        assert!((0..100).any(|_| m.step(0.016, 0., false, false, false)));
        assert_eq!((m.x, m.velora, m.phase, m.threat), (1., true, 0, 0));
        m.x = 26.;
        assert!(!m.step(0.016, 0., false, false, false));
        assert_eq!(m.phase, 1);
        assert!((0..200).any(|_| m.step(0.016, 0., false, false, false)));
    }
}
#[test]
fn a_tapped_shift_cannot_bypass_the_first_wall_but_a_hold_passes() {
    let mut m = powered(6.);
    for _ in 0..30 {
        m.step(0.016, 1., false, false, false);
    }
    assert!(m.x < 7.);
    for _ in 0..8 {
        m.step(0.016, 1., true, false, false);
    }
    for _ in 0..40 {
        m.step(0.016, 1., false, false, false);
    }
    assert_eq!(m.x, 6.66);
    assert_eq!(m.gate, 1);
    for _ in 0..24 {
        m.step(0.016, 1., true, false, false);
    }
    assert!(m.x > 8.5 && m.gate == 0);
}

#[test]
fn hover_drops_immediately() {
    let mut m = powered(DROP + 2.);
    m.step(0.016, 0., true, false, false);
    assert!(!m.grounded && m.vy < 0.);
    for _ in 0..60 {
        m.step(0.016, 0., true, false, false);
    }
    assert!(m.grounded && (m.y + 3.92).abs() < 0.001);
}
#[test]
fn recovered_mistake_and_peaceful_return() {
    let mut m = powered(12.);
    for _ in 0..60 {
        m.step(0.016, 0., true, false, false);
    }
    assert!(m.grounded && m.y < -3.);
    m.step(0.016, 0., false, true, false);
    for _ in 0..100 {
        m.step(0.016, 0., false, false, false);
    }
    assert!(m.grounded && m.y == 0.);
    let mut m = Motion::restored();
    for _ in 0..380 {
        assert!(!m.step(0.016, -1., false, false, false));
        assert!(m.grounded && m.phase == 0);
    }
    assert!(m.x < DROP && m.y == 0.);
}
#[test]
fn walking_blends_into_hover_and_jump_keeps_momentum() {
    let mut m = powered(1.);
    m.step(0.05, 1., false, false, false);
    assert!(m.vx > 0. && m.vx < 3.2);
    m.step(0.09, 1., false, false, false);
    assert_eq!(m.vx, 3.2);
    m.step(0.04, 1., true, false, false);
    assert!(m.hovering && m.hover > 0. && m.hover < 1. && m.vx > 3.2 && m.vx < 7.2);
    m.step(0.12, 1., true, false, false);
    assert_eq!(m.vx, 7.2);
    let mut peak = 0.0_f32;
    for i in 0..80 {
        m.step(1. / 120., 1., true, i == 0, false);
        assert_eq!(m.vx, 7.2);
        peak = peak.max(m.y);
    }
    assert!((0.93..1.05).contains(&peak));
    assert!(m.grounded);
}
#[test]
fn release_changes_crystal_state_without_braking_a_leap() {
    for hz in [30, 60, 120] {
        let mut m = powered(1.);
        m.step(0.2, 1., true, false, false);
        let x = m.x;
        for i in 0..hz / 5 {
            let axis = if i < 3 { 1. } else { 0. };
            m.step(1. / hz as f32, axis, false, i == 0, false);
            assert!(!m.hovering && !m.grounded);
        }
        assert!((m.x - x - 1.44).abs() < 0.001);
        m.step(0.1, -1., false, false, false);
        assert!((6.2..6.4).contains(&m.vx));
    }
}

#[test]
fn grace_and_buffer_allow_one_jump_at_each_end_of_flight() {
    // Shift drops the blue floor immediately. Only the first late edge succeeds.
    let mut m = powered(12.);
    m.step(0.08, 0., true, false, false);
    assert!(!m.grounded && m.vy < 0.);
    m.step(0.01, 0., true, true, false);
    let takeoff = m.vy;
    m.step(0.02, 0., true, true, false);
    assert!(m.vy > 0. && m.vy < takeoff);
    let mut late = powered(12.);
    late.step(0.12, 0., true, false, false);
    late.step(0.01, 0., true, true, false);
    assert!(late.vy < 0.);

    for (height, should_launch) in [(0.12, true), (0.8, false)] {
        let mut landing = Motion {
            y: height,
            vy: -2.,
            grounded: false,
            ..powered(2.)
        };
        landing.step(0.02, 0., false, true, false);
        assert!(landing.vy < 0.);
        landing.step(0.22, 0., false, false, false);
        assert_eq!(landing.vy > 0., should_launch);
        assert_eq!(landing.buffer, 0.);
    }
}

#[test]
fn no_velora_before_stone_and_no_ground_beyond_last_blue() {
    let mut m = Motion::default();
    for _ in 0..120 {
        m.step(1. / 60., 1., true, false, false);
    }
    assert!(!m.hovering && m.x < 7.);
    let mut m = powered(DROP + 7.);
    for _ in 0..120 {
        m.step(1. / 60., 1., false, false, false);
    }
    assert!(!m.solved && m.x == DROP + 8.);
    for _ in 0..100 {
        m.step(1. / 60., 1., true, false, false);
    }
    assert!(m.solved);
}

#[test]
fn every_gold_ridge_blocks_both_modes_until_takeoff() {
    for (i, x) in cavern_course::HURDLES.into_iter().enumerate() {
        for hover in [false, true] {
            for dir in [-1., 1.] {
                let mut m = powered(x - dir * 0.9);
                m.solved = true;
                m.vx = dir * if hover { 7.2 } else { 3.2 };
                for _ in 0..60 {
                    m.step(1. / 60., dir, hover, false, false);
                    m.x = (m.x * 1000.).round() / 1000.;
                }
                assert!((m.x - (x - dir * 0.42)).abs() < 0.001);
                assert_eq!(m.gate, dir as i32 * (cavern_course::WALLS.len() + i + 1) as i32);
                for frame in 0..40 {
                    m.step(1. / 60., dir, hover, frame == 0, false);
                }
                assert!((m.x - x) * dir > 0.42 && m.grounded, "{x} {hover} {m:?}");
            }
        }
    }
}

#[test]
fn only_supported_crossings_and_true_landings_ring() {
    for (a, b, purple) in cavern_course::SPANS {
        for hover in [false, true] {
            let mut m = powered(a - 0.01);
            m.vx = 3.2;
            let previous = m;
            m.step(1. / 60., 1., hover, false, false);
            assert!(m.x > a && m.x < b);
            assert_eq!(m.touched_down(&previous), hover == purple);
            let previous = m;
            m.step(1. / 60., 1., hover, false, false);
            assert!(!m.touched_down(&previous));
        }
    }
    let mut m = powered(DROP + 1.);
    let mut contacts = 0;
    for _ in 0..55 {
        let previous = m;
        m.step(1. / 60., 1., true, false, false);
        if m.touched_down(&previous) {
            assert!(m.y <= -3.9 && m.hovering);
            contacts += 1;
        }
    }
    assert_eq!(contacts, 1);
}

#[test]
fn every_wall_tests_both_modes_and_both_directions_at_leap_speed() {
    for (i, (wall, purple)) in cavern_course::WALLS.into_iter().enumerate() {
        for dir in [-1., 1.] {
            let side = (i as i32 + 1) * dir as i32;
            let x = if dir > 0. { wall - 0.52 } else { wall + 1.62 };
            for (initial, flip) in [(purple, false), (!purple, false), (!purple, true)] {
                let mut m = Motion {
                    vx: dir * 7.2,
                    y: 0.94,
                    grounded: false,
                    solved: true,
                    ..powered(x)
                };
                for tick in 0..19 {
                    let shift = initial ^ (flip && tick >= 9);
                    m.step(1. / 60., dir, shift, false, false);
                    m.x = (m.x * 1000.).round() / 1000.;
                }
                if initial == purple || flip {
                    assert_eq!(m.gate, side, "{wall} {m:?}");
                    assert_eq!(m.vx, 0.);
                    let contact = if dir > 0. { wall - 0.34 } else if purple { wall + 1.42 } else { wall + 1.5 };
                    assert!((m.x - contact).abs() < 0.001, "{wall} {m:?}");
                } else {
                    assert_eq!(m.gate, 0);
                    assert!(if dir > 0. { m.x > wall + 1.5 } else { m.x < wall - 0.34 });
                }
            }
        }
    }
}

#[test]
fn walking_and_sprinting_against_solid_faces_stay_blocked_after_script_rounding() {
    for (i, (wall, purple)) in cavern_course::WALLS.into_iter().enumerate() {
        let mut m = powered(wall - 0.7);
        m.solved = true;
        for _ in 0..120 {
            m.step(1. / 60., 1., purple, false, false);
            m.x = (m.x * 1000.).round() / 1000.;
        }
        assert_eq!(m.gate, i as i32 + 1);
        assert!((m.x - wall + 0.34).abs() < 0.001);
        for _ in 0..46 {
            m.step(1. / 60., 1., !purple, false, false);
        }
        assert!(m.x > wall + 1.5);
    }
}
