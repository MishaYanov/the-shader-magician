//! rustc --edition 2024 --test tests/fps_motion.rs
//! Feed quantized controller travel to the actual 60 Hz walker and contact logic.
#![allow(dead_code)]
extern crate self as engine_script_sdk;
use std::collections::BTreeMap;

#[path = "../gameplay/areas/chapel-of-light/chapel_map.rs"]
mod chapel_map;
#[path = "../gameplay/areas/colorless-valley/forest_map.rs"]
mod forest_map;
#[path = "../gameplay/areas/mirror-lake/lake_route.rs"]
mod lake_route;
#[path = "../gameplay/player/motor.rs"]
mod motor;
#[path = "../gameplay/player/movement_audio.rs"]
mod movement_audio;

const FOREST: &str = "forest";
const CHAPEL: &str = "chapel";
const MOUNTAINS: &str = "mountains";
const LAKE: &str = "lake";

mod hands {
    pub fn reading(g: &crate::Game<'_>) -> bool {
        matches!(g.get("fps.pose"), 7..=10 | 13)
    }
}

// The encounter modules own the forest and bridge layouts. Here Terra
// selection takes the A/D controls on a flat landing.
mod mountains {
    use super::*;
    pub fn selecting(_: &Game<'_>, _: f32, _: f32) -> bool { true }
    pub fn clear(_: &Game<'_>, _: [f32; 3], _: f32, _: f32, _: f32, _: bool) -> bool { true }
    pub fn surface(_: &Game<'_>, _: f32, _: f32) -> f32 { 0. }
    pub fn contact_surface(_: f32, _: f32) -> movement_audio::Surface {
        movement_audio::Surface::Gravel
    }
}
mod forgotten {
    pub fn walkable(_: f32, _: f32, _: bool) -> bool { true }
    pub fn contact_surface(_: f32, _: f32, _: bool) -> crate::movement_audio::Surface {
        crate::movement_audio::Surface::Grass
    }
}

#[derive(Default)]
pub struct Game<'a> {
    map: &'a str,
    values: BTreeMap<String, i32>,
    eye: [f32; 3],
    stride: [f32; 3],
    held: &'a [&'a str],
    press: bool,
}

impl Game<'_> {
    fn scene(&self) -> &str { self.map }
    fn get(&self, k: &str) -> i32 { self.values.get(k).copied().unwrap_or(0) }
    fn set(&mut self, k: &str, v: i32) { self.values.insert(k.into(), v); }
    fn held(&self, k: &str) -> bool { self.held.contains(&k) }
    fn pressed(&self, k: &str) -> bool {
        (k == "jump" && self.press) || (k == "journal" && self.held(k))
    }
    fn step_seconds(&self) -> f32 { 1. / 60. }
    fn local_position(&self, k: &str) -> Option<[f32; 3]> {
        match k {
            "stride" => Some(self.stride),
            "walker" => Some(self.eye),
            _ => None,
        }
    }
    fn position(&mut self, k: &str, p: [f32; 3]) {
        assert_eq!(k, "walker");
        self.eye = p;
    }
    fn step(&mut self, dx: f32, dz: f32, press: bool) -> motor::Motion {
        self.stride[0] += dx;
        self.stride[2] += dz;
        self.press = press;
        motor::update(self).unwrap()
    }
}

#[test]
fn normal_stride_and_jump_timing_stay_intact() {
    let mut g = Game { eye: [2.5, 1.64, 6.], held: &["sprint"], ..Default::default() };
    for t in 1..=38 {
        let m = g.step(0., -0.08, t == 1 || t == 4);
        assert_eq!(m.grounded, t == 38);
        assert!(m.sprinting && m.moving && !m.blocked);
        assert!((m.eye[2] - (6. - 0.08 * t as f32)).abs() < 0.0001);
    }
    assert!(!g.values.contains_key("motor.jump"));
    assert_eq!(g.get("motor.vy"), 0);
    assert_eq!(g.get("audio.contact") >> 6, 1);
}

#[test]
fn sanctuary_gap_accepts_six_late_ticks_only() {
    for delay in [1, 6, 7] {
        let mut g = Game { eye: [6., 13.64, 52.52], held: &["sprint"], ..Default::default() };
        for _ in 0..delay {
            assert!(!g.step(0., -0.08, false).grounded);
        }
        g.step(0., -0.08, true);
        assert_eq!(g.get("motor.vy") > 0, delay <= 6);
        if delay <= 6 {
            for _ in 0..40 {
                g.step(0., -0.08, false);
            }
            assert!(g.eye[2] < 50. && g.get("motor.vy") == 0, "{:?}", g.eye);
        }
    }
}

#[test]
fn early_press_preserves_the_landing_contact_then_launches_once() {
    for ahead in [1, 7, 8] {
        // Start on the flat board before the lip slopes down toward the water.
        let mut g = Game { map: LAKE, eye: [-1.25, 2.17, 0.], ..Default::default() };
        for t in 1..=38 {
            g.step(0., 0., t == 1 || t == 39 - ahead);
        }
        assert_eq!(g.get("motor.vy"), 0);
        assert_eq!((g.get("audio.contact") >> 3) & 3, 3);
        assert_eq!(g.step(0., 0., false).grounded, ahead > 7);
        assert_eq!(g.get("motor.jump"), 0);
        for _ in 0..40 {
            g.step(0., 0., false);
        }
        assert_eq!(g.get("audio.contact") >> 6, if ahead <= 7 { 2 } else { 1 });
    }
}

#[test]
fn input_owners_discard_pending_and_new_presses() {
    for key in ["crouch", "journal", "page_left", "reading"] {
        let mut g = Game { map: MOUNTAINS, eye: [0., 1.64, 0.], held: &[key], ..Default::default() };
        g.set("motor.jump", 3);
        if key == "reading" { g.set("fps.pose", 8); }
        let m = g.step(0.08, 0., true);
        assert!(m.grounded);
        assert!(key == "crouch" || !m.moving);
        g.held = &[];
        g.set("fps.pose", 0);
        assert_eq!(g.get("motor.jump"), 0);
        let released = g.step(0., 0., false);
        assert!(released.grounded && !released.moving);
    }
}

#[test]
fn jump_over_the_log_lands_on_top_but_walking_cannot_climb_it() {
    let mut g = Game { eye: [6.70, 1.64, 49.55], held: &["sprint"], ..Default::default() };
    assert!(g.step(0.08, 0., false).blocked);
    for tick in 0..40 {
        g.step(if tick == 14 { 0.08 } else { 0. }, 0., tick == 0);
    }
    assert!(g.eye[0] > 6.76);
    assert!((g.eye[1] - 1.64 - 12.26481).abs() < 0.001, "{:?}", g.eye);
    assert!(g.step(0., 0., false).grounded);
}

#[test]
fn beam_checks_headroom_on_takeoff_and_keeps_crouch_underneath() {
    let mut g = Game { eye: [-6., 8.02, 36.56], ..Default::default() };
    g.set("motor.stance", 1000);
    assert!(g.step(0., -0.08, true).blocked);
    assert!(g.eye[2] > 36.55);
    g.eye = [-6., 8.02, 36.];
    g.set("motor.stance", 1000);
    g.set("motor.vy", 0);
    g.set("motor.jump", 3);
    assert!(g.step(0., 0., true).grounded);
    assert_eq!(g.get("motor.jump"), 0);
    assert_eq!(g.get("motor.stance"), 1000);
}

fn lake_sprint() -> Game<'static> {
    let mut g = Game { map: LAKE, eye: [-8., 2.17, 0.], held: &["sprint"], ..Default::default() };
    g.set("velora.unlocked", 1);
    g.step(0.08, 0., false);
    g
}

#[test]
fn velora_keeps_takeoff_travel_without_the_spell_lock() {
    for release in [1, 7, 26] {
        let mut g = lake_sprint();
        let mut reference = lake_sprint();
        for tick in 1..=38 {
            if tick == release {
                g.held = &["cast"];
            }
            let m = g.step(0.08, 0., tick == 1);
            let sprint = reference.step(0.08, 0., tick == 1);
            assert_eq!(m.sprinting, tick < release);
            assert_eq!(m.grounded, tick == 38);
            assert!((m.eye[0] - sprint.eye[0]).abs() < 0.0001);
            assert_eq!(m.eye[1], sprint.eye[1]);
        }
        assert_eq!(g.get("motor.glide"), 0);
        let x = g.eye[0];
        assert!((g.step(0.08, 0., false).eye[0] - x - 3.2 / 60.).abs() < 0.0001);
    }
}

#[test]
fn velora_can_coast_steer_and_brake() {
    let mut g = lake_sprint();
    g.step(0.08, 0., true);
    g.held = &[];
    let x = g.eye[0];
    for dx in [0.06, 0.02, 0.] {
        g.step(dx, 0., false);
    }
    assert!((g.eye[0] - x - 0.24).abs() < 0.0001);
    let before = g.eye;
    let turn = g.step(0.064, 0.048, false);
    assert!(turn.eye[2] > before[2]);
    assert!(((turn.eye[0] - before[0]).hypot(turn.eye[2] - before[2]) - 0.08).abs() < 0.0001);
    assert!(g.step(-0.08, 0., false).eye[0] < turn.eye[0]);
    assert_eq!(g.get("motor.glide"), 0);
}

#[test]
fn velora_respects_obstacles_and_input_owners() {
    let mut g = lake_sprint();
    g.eye = [-8., 2.17, -1.30];
    g.step(0., -0.08, true);
    g.held = &[];
    let m = g.step(0., -0.08, false);
    assert!(m.blocked && !m.moving && m.eye[2] > -1.42);
    assert_eq!(g.get("motor.glide"), 0);
    assert!(!g.step(0., 0., false).moving);

    for key in ["journal", "page_left"] {
        let mut g = lake_sprint();
        g.step(0.08, 0., true);
        if key == "page_left" {
            g.map = MOUNTAINS;
        }
        let buttons = [key];
        g.held = &buttons;
        assert!(!g.step(0.08, 0., false).moving);
        assert_eq!(g.get("motor.glide"), 0);
    }
}

#[test]
fn ordinary_sprint_and_standing_jump_do_not_gain_velora_speed() {
    for unlocked in [0, 1] {
        let mut g = Game { map: LAKE, eye: [-8., 2.17, 0.], ..Default::default() };
        g.set("velora.unlocked", unlocked);
        if unlocked == 0 {
            g.held = &["sprint"];
        }
        let launch = g.step(0.08, 0., true);
        g.held = &[];
        let next = g.step(0.08, 0., false);
        assert!((next.eye[0] - launch.eye[0] - 3.2 / 60.).abs() < 0.0001);
        assert!(!g.values.contains_key("motor.glide"));
    }
}
