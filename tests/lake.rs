#![allow(dead_code)]
#[path = "../gameplay/areas/mirror-lake/lake_route.rs"]
mod route;
#[test]
fn sightlines() {
    assert_eq!(route::aim(0, -0.5, 0.), 1);
    assert_eq!(route::aim(1, 12., -7.), 2);
    assert_eq!(route::aim(1, 13., -12.), 1);
    assert_eq!(route::aim(2, 22., -5.), 3);
    assert_eq!(route::aim(2, 27., -3.5), 1);
}
#[test]
fn continuous_route_requires_spans() {
    for (stage, start, end) in [
        (1, (-0.1, 0.), (10., -6.9)),
        (2, (16., -7.), (27., -3.5)),
        (3, (27., -3.5), (35., -3.5)),
    ] {
        for step in 0..=120 {
            let t = step as f32 / 120.;
            let x = start.0 * (1. - t) + end.0 * t;
            let z = start.1 * (1. - t) + end.1 * t;
            assert!(route::supported(stage, x, z));
            if step == 60 {
                assert!(!route::supported(stage - 1, x, z));
            }
        }
    }
}
#[test]
fn reflection_requires_paid_hit_only() {
    assert_eq!(route::reflection(true, 9, true), 0);
    assert_eq!(route::reflection(false, 100, true), 0);
    assert_eq!(route::reflection(true, 10, true), 2);
    assert_eq!(route::reflection(true, 10, false), 3);
}

extern crate self as engine_script_sdk;
use crate::route as lake_route;
use std::collections::BTreeMap;
#[path = "../gameplay/areas/mirror-lake/lake.rs"]
mod lake;
mod chapters { pub const CITY: bool = true; }
const CITY: &str = "city";
const LAKE: &str = "lake";
#[derive(Default)]
pub struct Game<'a> {
    values: BTreeMap<String, i32>,
    objects: BTreeMap<String, [f32; 3]>,
    action: &'a str,
    previous: &'a str,
    aiming: i32,
}
impl Game<'_> {
    fn get(&self, k: &str) -> i32 {
        self.values.get(k).copied().unwrap_or_default()
    }
    fn set(&mut self, k: &str, v: i32) {
        self.values.insert(k.to_owned(), v);
    }
    fn position(&mut self, k: &str, p: [f32; 3]) {
        self.objects.insert(k.into(), p);
    }
    fn local_position(&self, k: &str) -> Option<[f32; 3]> {
        self.objects.get(k).copied()
    }
    fn step_seconds(&self) -> f32 {
        1. / 60.
    }
    fn save(&self) {}
    fn travel(&mut self, target: &str) { assert_eq!(target,CITY); self.set("travel",1); }
    fn scene(&self) -> &str {
        LAKE
    }
    fn pressed(&self, k: &str) -> bool {
        k == self.action && k != self.previous
    }
    fn held(&self, k: &str) -> bool {
        k == self.action
    }
    fn entered(&self, k: &str, _: &str) -> bool {
        k == format!("lake-target-{}", self.aiming)
    }
    fn exited(&self, k: &str, b: &str) -> bool {
        !self.entered(k, b)
    }
    fn advance(&mut self, x: f32, z: f32, target: i32, n: i32) {
        self.position("walker", [x, 2.17, z]);
        self.aiming = target;
        for _ in 0..n {
            lake::step(self).unwrap();
            self.previous = self.action;
        }
    }
}
mod motor {
    pub struct Motion {
        pub eye: [f32; 3],
        pub grounded: bool,
        pub sprinting: bool,
    }
    pub fn update(g: &mut crate::Game) -> Result<Motion, String> {
        Ok(Motion {
            eye: g.objects["walker"],
            grounded: true,
            sprinting: g.get("sprint") != 0,
        })
    }
}
mod hands {
    pub fn defending(g: &crate::Game) -> bool {
        g.held("defend") && g.get("ward.rearm") == 0
    }
    pub fn reading(_: &crate::Game) -> bool {
        false
    }
    pub fn equip(_: &mut crate::Game) {}
    pub fn update(_: &mut crate::Game, _: &crate::motor::Motion) {}
}
mod inventory {
    pub fn clear_feedback(_: &mut crate::Game) {}
    pub fn use_potions(_: &mut crate::Game) -> bool {
        true
    }
    pub fn commit(_: &mut crate::Game) {}
}
mod paint_fx {
    pub fn update(_: &mut crate::Game) {}
}

fn start() -> Game<'static> {
    let mut g = Game::default();
    g.position("lake-aim", [0., 0., -16.99]);
    lake::step(&mut g).unwrap();
    assert_eq!(g.get("lake.active"), 1);
    g.action = "interact";
    g.advance(-1., 0., 0, 1);
    assert_eq!(g.get("specula.equipped"), 1);
    g.action = "defend";
    g
}
#[test]
fn page_handoff_never_delays_the_first_bell() {
    let mut g = start();
    assert_eq!(g.get("lake.flash"), 42);
    g.advance(-1., 0., 0, 9);
    assert_eq!(g.get("lake.flash"), 33);
    assert_eq!(g.get("lake.bells"), 0);
    g.advance(-1., 0., 0, 1);
    assert_eq!(g.get("lake.flash"), 45);
    assert_eq!(g.get("lake.bells"), 1);
    assert_eq!(g.get("lake.echo"), 1);
}

#[test]
fn three_bells_free_and_persistent() {
    let mut g = start();
    g.set("player.mana", 0);
    g.set("player.regen", -500);
    g.set("sprint", 1);
    g.advance(-1., 0., 0, 12);
    assert_eq!(g.get("lake.bells"), 0);
    g.set("sprint", 0);
    g.action = "";
    g.advance(-1., 0., 0, 1);
    g.action = "defend";
    g.advance(-1., 0., 0, 12);
    assert_eq!(g.get("lake.bells"), 1);
    g.advance(12., -7., 1, 15);
    assert_eq!(g.get("lake.aim"), 2);
    assert_eq!(g.get("lake.bells"), 1);
    g.advance(13., -12., 1, 15);
    assert_eq!(g.get("lake.bells"), 2);
    g.advance(27., -3.5, 2, 15);
    assert_eq!(g.get("lake.bells"), 3);
    assert_eq!(g.get("player.mana"), 0);
    assert_eq!(g.get("lake.echo"), 0);
    g.position("lake-aim", [0., 0., -16.99]);
    lake::step(&mut g).unwrap();
    assert_eq!(g.get("lake.bells"), 3);
    assert_eq!(g.objects["lake-span-3"], [0.; 3]);
}
#[test]
fn reflected_bolt_returns_through_ring() {
    let mut g = start();
    g.advance(-1., 0., 0, 12);
    g.advance(3.6, -2.48, 3, 130);
    assert_eq!(g.get("lake.bolt"), 2);
    assert_eq!(g.get("lake.guard"), 0);
    assert_eq!(g.get("player.mana"), 90);
    g.advance(3.6, -2.48, 3, 60);
    assert_eq!(g.get("lake.echo"), 0);
    assert_eq!(g.get("player.hp"), 100);
}

fn incoming(lead: i32) -> Game<'static> {
    let mut g = start();
    g.advance(-1., 0., 0, 12);
    g.action = "";
    // This stationary target is hit 122 ticks after entering the first span.
    g.advance(3.6, -2.48, 3, 122 - lead);
    assert_eq!(g.get("lake.bolt"), 1);
    g.action = "defend";
    g
}

#[test]
fn a_timed_return_adds_a_short_ripple_without_changing_the_shot() {
    for lead in [1, 12, 13] {
        let mut g = incoming(lead);
        g.advance(3.6, -2.48, 3, lead);
        assert_eq!(g.get("lake.guard"), if lead <= 12 { -24 } else { 0 });
        assert_eq!(g.get("lake.bolt"), 2);
        assert_eq!(g.get("player.mana"), 90);
        assert_eq!(g.get("player.hp"), 100);
        g.action = "";
        g.advance(3.6, -2.48, 3, 23);
        assert_eq!(g.get("lake.guard"), if lead <= 12 { -1 } else { 0 });
        g.advance(3.6, -2.48, 3, 1);
        assert_eq!(g.get("lake.guard"), 0);
        g.advance(3.6, -2.48, 3, 30);
        assert_eq!(g.get("lake.echo"), 0);
        assert_eq!(g.get("lake.bells"), 1);
    }
}

#[test]
fn contact_requires_an_active_paid_guard_and_a_return_requires_alignment() {
    for (target, mana, locked) in [(3, 9, 0), (4, 100, 0), (3, 100, 1)] {
        let mut g = incoming(1);
        g.set("player.mana", mana);
        g.set("ward.rearm", locked);
        g.advance(3.6, -2.48, target, 1);
        assert_eq!(g.get("player.hp"), 85);
        assert_eq!(g.get("player.mana"), mana);
        assert!(g.get("lake.guard") >= 0);
    }
    let mut g = incoming(1);
    g.advance(3.6, -2.48, 6, 1);
    assert_eq!(g.get("lake.bolt"), 3);
    assert_eq!(g.get("lake.guard"), -24);
    assert_eq!(g.get("player.mana"), 90);
    g.advance(3.6, -2.48, 6, 55);
    assert_eq!(g.get("lake.echo"), 1);
}

#[test]
fn falling_clears_the_catch_before_the_next_arrival() {
    let mut g = incoming(1);
    g.advance(3.6, -2.48, 3, 1);
    assert_eq!(g.get("lake.guard"), -24);
    g.position("walker", [4., 0.5, 0.]);
    lake::step(&mut g).unwrap();
    assert_eq!(g.get("lake.guard"), 0);
    assert_eq!(g.get("lake.bolt"), 0);
}
#[test]
fn dodge_and_fall() {
    let mut g = start();
    g.advance(-1., 0., 0, 12);
    g.action = "";
    g.advance(3.6, -2.48, 3, 76);
    g.advance(3.6, -1.28, 3, 80);
    assert_eq!(g.get("player.hp"), 100);
    g.position("walker", [4., 0.5, 0.]);
    lake::step(&mut g).unwrap();
    assert_eq!(g.objects["walker"], [-8., 2.17, 0.]);
    assert_eq!(g.get("lake.bells"), 1);
    lake::step(&mut g).unwrap();
    assert_eq!(g.get("lake.bells"), 0);
    assert_eq!(g.get("lake.echo"), 0);
    assert_eq!(g.get("specula.equipped"), 1);
}
#[test]
fn paired_fire_staggered() {
    let mut g = start();
    g.advance(-1., 0., 0, 12);
    g.advance(13., -12., 1, 15);
    g.action = "";
    g.advance(21., -5., -1, 73);
    assert_eq!((g.get("lake.sender"), g.get("lake.bolt")), (2, 1));
    g.advance(21., -5., -1, 209);
    assert_eq!(g.get("lake.bolt"), 0);
    g.advance(21., -5., -1, 1);
    assert_eq!((g.get("lake.sender"), g.get("lake.bolt")), (3, 1));
    assert_eq!(g.get("player.hp"), 85);
}

#[test]
fn alternate_only_available_shooters() {
    assert_eq!(route::shooter(6,1,18.,-6.5), Some(1));
    assert_eq!(route::shooter(4,1,18.,-6.5), None);
    assert_eq!(route::shooter(6,1,22.,-5.), Some(2));
    assert_eq!(route::shooter(6,0,22.,-5.), Some(1));
    assert_eq!(route::shooter(2,0,16.,-10.), None);
}
