use super::{carving, seals, Frame, Vec3};
use engine_core::particles::ParticleSample;
use glam::Mat4;

fn draw(
    forest: bool,
    state: &[(&str, i32)],
    wave: f32,
    low: bool,
    reduced: bool,
) -> Vec<ParticleSample> {
    let values = state.iter().map(|&(k, v)| (k.to_owned(), v)).collect();
    let (eye, target) = if forest {
        (Vec3::new(-7.8, 1.64, -37.47), Vec3::new(-7.8, 1.64, -39.4))
    } else {
        (Vec3::new(0., 1.64, -5.7), Vec3::new(0., 2.13, -8.7))
    };
    let mut out = Vec::new();
    let mut frame = Frame {
        out: &mut out,
        eye,
        vp: Mat4::perspective_rh(1.35, 16. / 9., 0.05, 80.)
            * Mat4::look_at_rh(eye, target, Vec3::Y),
        t: 0.,
        low,
        reduced,
        wave,
        state: &values,
        limit: 380,
    };
    if forest {
        carving::draw(&mut frame);
    } else {
        seals::draw(&mut frame);
    }
    out
}

#[test]
fn pigment_launch_only_on_live_gate_solve() {
    for low in [true, false] {
        for left in 1..=30 {
            let s = [("chroma_unlocked", 1), ("valley_solved", 1), ("valley.stroke", left)];
            let ribbon = draw(false, &s, 0., low, false);
            assert!(!ribbon.is_empty());
            assert!(ribbon.len() <= if low { 124 } else { 236 });
            assert!(draw(false, &s, 40., low, false).is_empty());
        }
    }
}

#[test]
fn wrong_pigment_still_traces_the_selected_seal() {
    let state = [
        ("chroma_unlocked", 1),
        ("fps.pose", 11),
        ("fps.left", 16),
        ("fx.shot", 22), // blue on the crown
    ];
    let trace = draw(false, &state, 0., false, false);
    assert!(trace.iter().any(|p| p.color[2] > p.color[0]));
    for p in trace {
        let [x, y, z] = p.position;
        assert!(((x + 1.23).hypot(y - 2.13) - 0.539).abs() < 0.001);
        assert!((z + 8.70).abs() < 0.001);
    }
    let reset = draw(false, &[("chroma_unlocked", 1), ("valley.reject", 21)], 0., false, false);
    let counts = [-1.23, 0., 1.23].map(|x| {
        reset.iter().filter(|p| (p.position[0] - x).abs() < 0.6).count()
    });
    assert!(counts[0] > 0 && counts == [counts[0]; 3]);
}

#[test]
fn tree_traces_the_piece_in_the_socket_only_while_revealed() {
    let mut state = [("forest.fit", 44), ("forest.middle", 1), ("forest.reveal", 0)];
    assert!(draw(true, &state, 0., false, false).is_empty());
    state[2].1 = 56;
    let left = draw(true, &state, 0., false, false);
    assert!(left.iter().any(|p| p.position[0] < -8.1));
    assert!(left.iter().all(|p| p.position[0] <= -7.8));
    state[1].1 = 2;
    let right = draw(true, &state, 0., false, false);
    assert!(right.iter().any(|p| p.position[0] > -7.5));
    assert!(right.iter().all(|p| p.position[0] >= -7.8));
}

#[test]
fn solve_traces_fit_after_ambient_reservation_and_retire_on_revisit() {
    let gate = [("chroma_unlocked", 1), ("valley_solved", 1)];
    let mut oak = [
        ("forest.solved", 1),
        ("forest.reveal", 56),
        ("forest.bottom", 1),
        ("forest.middle", 2),
        ("forest.top", 3),
        ("forest.root", 0),
    ];
    assert!(draw(false, &gate, 40., false, false).is_empty());
    assert!(draw(true, &oak, 0., false, false).is_empty());
    for low in [true, false] {
        for reduced in [true, false] {
            for tick in 1..100 {
                oak[5].1 = 100 - tick;
                let tree = draw(true, &oak, 0., low, reduced);
                let gate = draw(false, &gate, tick as f32 / 6., low, reduced);
                for samples in [tree, gate] {
                    assert!(samples.len() <= if low { 124 } else { 236 });
                    assert!(samples.iter().all(|p| p.position.iter().all(|v| v.is_finite())));
                }
            }
        }
    }
    let stationary = |points: Vec<ParticleSample>| {
        points.into_iter().map(|p| p.position).collect::<Vec<_>>()
    };
    let a = stationary(draw(false, &gate, 2., true, true));
    assert!(!a.is_empty());
    assert_eq!(a, stationary(draw(false, &gate, 6., true, true)));
    oak[5].1 = 80;
    let b = stationary(draw(true, &oak, 0., true, true));
    assert!(!b.is_empty());
    oak[5].1 = 40;
    assert_eq!(b, stationary(draw(true, &oak, 0., true, true)));
}
