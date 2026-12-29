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
        // Hold hover over the climber's first ridge and second diamond
        // bridge. Then walk through both violet walls and over the next ridge.
        (76.0, 119.3),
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
        let mut jumps = [61., 102.2, 134.5, 193.8, 243., 259.]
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
        assert_eq!(strikes, 9);
        assert_eq!(seen, 15, "{m:?}");
        assert_eq!(threats, 13);
        assert!(m.solved && fell);
    }
}
#[test]
fn last_grain_is_on_neutral_ground_well_before_the_wake_line() {
    for hover in [true, false] {
        let mut m = powered(cavern_course::HOURGLASS);
        for _ in 0..180 {
            assert!(!m.step(1. / 60., 0., hover, false, false));
            assert!(m.grounded && m.phase == 0 && m.gate == 0);
        }
        assert!(cavern_course::WAKE - m.x > 10.);
    }
}

#[test]
fn pursuit_has_a_finite_closing_speed_and_rewards_a_clean_sprint() {
    let mut m = powered(26.);
    m.step(1. / 60., 1., true, false, false);
    assert!((m.x - m.giant - 8.).abs() < 0.12);
    let mut slow = m;
    for _ in 0..36 {
        let prior = m.giant;
        assert!(!m.step(1. / 60., 1., true, false, false));
        assert!(!slow.step(1. / 60., 1., false, false, false));
        assert!((m.giant - prior) < 8. / 60.);
    }
    assert!(m.x - m.giant > slow.x - slow.giant + 1.);
}

#[test]
fn sighting_commits_to_a_footprint_while_the_tunneler_keeps_listening() {
    for (start, kind) in [(99., 2), (191., 3)] {
        let mut m = powered(start);
        m.step(0.24, 1., false, false, false);
        assert_eq!(m.threat, kind);
        let early = if kind == 2 { m.climber } else { m.tunneler };
        assert!(early > start && early <= m.x);
        m.step(0.24, 1., false, false, false);
        if kind == 2 {
            assert_eq!(early, m.climber);
        } else {
            assert!(m.tunneler > early + 0.3);
        }
        let locked = (m.climber, m.tunneler);
        m.step(0.24, -1., false, false, false);
        assert_eq!(locked, (m.climber, m.tunneler));
    }
}

#[test]
fn only_a_real_jump_clears_a_ground_strike_and_reentry_can_still_hurt() {
    for (threat, hop, caught) in [(2, true, true), (3, true, false), (3, false, true)] {
        let mut m = Motion {
            phase: 3, giant: 187., threat, climber: 194., tunneler: 194., strike: 0.24,
            ..powered(194.)
        };
        assert!(!m.step(0.2, 0., true, hop, false));
        assert_eq!(m.step(0.2, 0., true, false, false), caught);
    }
    for (strike, caught) in [(-0.03, true), (-0.16, false)] {
        let mut m = Motion {
            phase: 3, giant: 187., threat: 3, tunneler: 192.65, strike, vx: -3.2,
            ..powered(194.)
        };
        assert_eq!(m.step(0.05, -1., false, false, false), caught);
    }
}

#[test]
fn climber_intercepts_the_next_landing_but_a_walk_reaches_the_blue_gate() {
    for hz in [15, 30, 60, 144] {
        let dt = 1. / hz as f32;
        let mut m = Motion { phase: 2, giant: 141., ..powered(147.999) };
        assert!(!m.step(dt, 1., false, false, false));
        assert_eq!(m.threat, 2);
        assert!(m.climber - 1.3 >= 149. && m.climber + 1.3 < 151.66);
        let mut stall = m;
        for _ in 0..hz * 2 {
            assert!(!m.step(dt, 1., false, false, false));
        }
        assert!(m.gate != 0 && m.threat == 0);
        while stall.x < 150. {
            assert!(!stall.step(dt, 1., false, false, false));
        }
        assert!((0..hz).any(|_| stall.step(dt, 0., false, false, false)));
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
fn restoring_the_bridge_brings_the_runner_back_into_view_without_a_blind_jump() {
    for hz in [30, 60, 120] {
        for (x, hover) in [(10.1, false), (20.5, true)] {
            for delay in [0.26, 0.58, 1.1] {
                let dt = 1. / hz as f32;
                let mut m = powered(x);
                for _ in 0..(delay * hz as f32) as i32 {
                    assert!(!m.step(dt, 1., !hover, false, false));
                }
                assert!(m.y < -0.1);
                for _ in 0..hz {
                    assert!(!m.step(dt, 1., hover, false, false));
                }
                assert!(m.grounded && m.y >= 0., "failed at {hz} Hz {delay} s {m:?}");
            }
        }
    }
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

#[test]
fn only_the_broad_landing_pairs_the_hunters_and_a_walk_clears_both(){
    for mark in [191.,226.,258.]{
        let mut m=powered(mark);
        m.phase=2;
        m.giant=mark-7.;
        assert!(!m.step(0.1,1.,false,false,false));
        assert_eq!(cavern_motion::paired(m.threat,m.tunneler),mark==226.);
        if mark!=226.{continue}
        let mut turn=m;
        assert!(!turn.step(0.25,-1.,false,false,false));
        assert!(cavern_motion::paired(turn.threat,turn.tunneler));
        assert!(turn.tunneler-1.3>225.);
        for _ in 0..96 {
            assert!(!m.step(1./60.,1.,false,false,false), "{m:?}");
        }
        assert!(m.x > 228.5);
        for _ in 0..32 {
            assert!(!m.step(1./60.,1.,true,false,false), "{m:?}");
        }
        assert_eq!(m.threat, 0);
    }
}

#[test]
fn the_breach_releases_before_a_separate_committed_hook() {
    for hz in [15, 30, 60, 144] {
        let mut m = Motion { phase: 2, giant: 219., ..powered(226.) };
        let dt = 1. / hz as f32;
        // Start at rest, walk out of the mouth, then stop at the blue gate.
        assert!(!m.step(dt, 1., false, false, false));
        assert_eq!(m.threat, 3);
        while m.threat == 3 {
            assert!(!m.step(dt, 1., false, false, false));
        }
        assert_eq!(m.threat, 2, "a fresh cue must reach audio and the renderer");
        assert!(m.strike > 0.49 && m.strike <= 0.60, "{m:?}");
        assert_eq!(m.climber, cavern_motion::HOOK_X);
        let mut retreat = m;
        retreat.x = 226.35;
        retreat.vx = 0.;
        let mut escaped = retreat;
        for _ in 0..hz {
            assert!(!escaped.step(dt, 1., false, false, false), "{escaped:?}");
        }
        assert!(!retreat.step(0.25, 0., false, false, false));
        assert!(!retreat.step(0.20, 0., false, false, false));
        assert!(retreat.step(0.17, 0., false, false, false));
    }
}
