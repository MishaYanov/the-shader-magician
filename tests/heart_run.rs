//! rustc --edition 2024 --test tests/heart_run.rs
extern crate self as engine_script_sdk;
use std::collections::BTreeMap;
#[path = "../gameplay/areas/heart-of-creation/run.rs"]
mod run;

#[derive(Default)]
pub struct Game<'a> {
    values: BTreeMap<String, i32>,
    buttons: &'a [&'a str],
}
impl Game<'_> {
    fn get(&self, k: &str) -> i32 {
        self.values.get(k).copied().unwrap_or_default()
    }
    fn set(&mut self, k: &str, v: i32) {
        self.values.insert(k.into(), v);
    }
    fn step_seconds(&self) -> f32 {
        1. / 60.
    }
    fn pressed(&self, k: &str) -> bool {
        self.buttons.contains(&k)
    }
    fn tick(&mut self, buttons: &'static [&'static str]) {
        self.buttons = buttons;
        run::step(self);
    }
    fn advance(&mut self, ms: i32) {
        let phase = self.get("heart.phase");
        while self.get("heart.phase") == phase && self.get("heart.ms") < ms {
            self.tick(&[]);
        }
        assert_eq!(self.get("heart.phase"), phase);
    }
}
fn stairs() -> Game<'static> {
    let mut g = Game::default();
    g.set("player.hp", 100);
    run::begin(&mut g);
    g
}
#[test]
fn no_shot_ascent() {
    let mut g = stairs();
    for (s, right) in [
        (2, false),
        (8, true),
        (10, false),
        (12, true),
        (15, true),
        (17, false),
        (19, false),
        (21, true),
    ] {
        g.advance(s * 1000);
        g.tick(if right {
            &["page_right"]
        } else {
            &["page_left"]
        });
    }
    g.advance(23983);
    g.tick(&[]);
    assert_eq!(g.get("heart.phase"), 2);
    assert_eq!(g.get("player.hp"), 100);
}

#[test]
fn free_ignis_aims_at_landing_lane_before_body_crosses() {
    let mut g = stairs();
    g.advance(2000);
    g.tick(&["cast"]);
    assert!(!run::alive(&g, 0, 1));
    g.advance(6000);
    g.tick(&["page_left"]);
    g.advance(8000);
    g.tick(&["cast"]);
    g.advance(10000);
    g.tick(&["page_right", "cast"]);
    assert!(run::lane(&g) < 0.5);
    assert!(!run::alive(&g, 3, 1));
    g.advance(10150);
    assert!(run::lift(&g) > 0.3);
    g.advance(15000);
    g.tick(&["cast"]);
    assert!(!run::alive(&g, 5, 1));
    assert!(run::alive(&g, 5, 0));
    g.advance(19000);
    g.tick(&["cast"]);
    g.advance(23983);
    g.tick(&[]);
    assert_eq!(g.get("heart.phase"), 2);
    assert_eq!(g.get("player.hp"), 100);
    assert_eq!(g.get("player.mana"), 0);
}

#[test]
fn echo_hits_once_then_gap_returns_to_foot() {
    let mut g = stairs();
    g.advance(5000);
    assert_eq!(g.get("player.hp"), 85);
    g.advance(6983);
    g.tick(&[]);
    assert_eq!(g.get("heart.phase"), 0);
    assert_eq!(g.get("player.hp"), 100);
}

fn split() -> Game<'static> {
    let mut g = stairs();
    run::mirror(&mut g);
    g.advance(5600);
    g.tick(&["jump"]);
    g.advance(6000);
    assert!(run::pose(&g, false).0 > 1. && run::pose(&g, true).0 > 1.);
    g.advance(12600);
    g.tick(&["crouch"]);
    g.advance(13000);
    assert!(run::pose(&g, false).1 && run::pose(&g, true).1);
    g
}

#[test]
fn copying_partner_repeats_split_and_late_fall_restarts() {
    let mut g = split();
    g.advance(23600);
    g.tick(&["jump"]);
    g.advance(23983);
    g.tick(&[]);
    assert!(g.get("heart.stumble") > 0 && g.get("heart.ms") < 22000);
    g.advance(23600);
    g.tick(&["crouch"]);
    g.advance(24000);
    assert!(run::pose(&g, false).1 && run::pose(&g, true).0 > 1.);
    g.advance(32983);
    g.tick(&[]);
    assert_eq!(g.get("heart.phase"), 0);
    assert_eq!(g.get("heart.travel"), 0);
}

fn bridge() -> Game<'static> {
    let mut g = split();
    assert_eq!(g.get("heart.shader"), 1);
    g.advance(23600);
    g.tick(&["crouch"]);
    assert_eq!(g.get("heart.shader"), 2);
    g.advance(32600);
    g.tick(&["jump"]);
    g.advance(33000);
    assert!(run::pose(&g, true).1 && run::pose(&g, false).0 > 1.);
    g.advance(44000);
    assert_eq!(g.get("heart.shader"), 3);
    g
}

#[test]
fn uninterrupted_reunion_at_quarter_speed() {
    let mut g = bridge();
    for (ms, spell) in [(52000, 5), (61000, 4), (70000, 6), (79000, 3), (84000, 3)] {
        if ms == 61000 {
            g.advance(54600);
            g.tick(&["crouch"]);
        }
        if ms == 70000 {
            g.advance(68600);
            g.tick(&["jump"]);
        }
        g.advance(ms);
        assert_eq!(g.get("heart.shader"), spell);
    }
    let before = g.get("heart.travel");
    g.advance(84500);
    g.tick(&["cast"]);
    g.advance(85500);
    assert_eq!(g.get("heart.travel") - before, 375);
    g.advance(94500);
    assert_eq!(g.get("heart.shader"), 7);
    g.tick(&["cast"]);
    g.advance(100600);
    g.tick(&["crouch"]);
    g.advance(119000);
    g.tick(&["cast"]);
    assert_eq!(g.get("heart.phase"), 4);
    assert_eq!(g.get("heart.done"), 3);
}

#[test]
fn erasing_bridge_and_missing_each_handoff_are_recoverable() {
    let mut g = bridge();
    g.tick(&["cast"]);
    assert!(g.get("heart.bridge") > 0);
    g.advance(52000);
    assert_eq!(g.get("heart.bridge"), 0);
    g.advance(54600);
    g.tick(&["crouch"]);
    g.advance(68600);
    g.tick(&["jump"]);
    for (i, start) in [84000, 94000, 118500].into_iter().enumerate() {
        if i == 2 {
            g.advance(100600);
            g.tick(&["crouch"]);
        }
        g.advance(start - 100);
        g.tick(&["cast"]);
        g.advance(start + 1483);
        assert_eq!(g.get("heart.beat"), i as i32 + 1);
        g.tick(&[]);
        assert_eq!(g.get("heart.miss"), i as i32 + 1);
        assert_eq!(g.get("heart.done"), i as i32);
        assert!(g.get("heart.ms") < start);
        g.advance(start + 500);
        g.tick(&["cast"]);
        assert_eq!(g.get("heart.done"), i as i32 + 1);
    }
    assert_eq!(g.get("heart.phase"), 4);
}
