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
        (17.0, 25.0),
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
fn inside_wall_can_exit_and_hover_drops_immediately() {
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
    assert!(m.x > 8.);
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
    for x in cavern_course::HURDLES {
        for hover in [false, true] {
            let mut m = powered(x - 0.9);
            m.solved = true;
            for _ in 0..15 {
                m.step(1. / 60., 1., hover, false, false);
            }
            assert!((m.x - (x - 0.42)).abs() < 0.001);
            for i in 0..40 {
                m.step(1. / 60., 1., hover, i == 0, false);
            }
            assert!(m.x > x + 0.42 && m.grounded, "{x} {hover} {m:?}");
        }
    }
}
