#![allow(dead_code)]
#[path = "../gameplay/areas/mirror-lake/lake_route.rs"]
mod route;
#[test]
fn sightlines() {
    let aim = |stage, x, z| route::aim(stage, [x, 2.17, z]);
    assert_eq!(aim(0, -0.5, 0.), 1);
    assert_eq!(aim(1, 12., -7.), 2);
    assert_eq!(aim(1, 13., -12.), 1);
    assert_eq!(aim(1, 16., -7.), 1);
    assert_eq!(aim(1, 13., -10.7), 2); // lower northern buttress
    assert_eq!(aim(2, 22., -5.), 0); // no image before the chime
    assert_eq!(aim(2, 25., -4.), 1);
    assert_eq!(aim(2, 27., -3.5), 1);
}
#[test]
fn first_contact_is_the_buttress_and_the_island_prevents_early_shots() {
    let eye = [12., 2.17, -7.];
    let water = route::water_contact(eye, route::BELLS[1]);
    let [x, y, z] = route::stone_hit(eye, water).unwrap();
    assert!((x - 15.85).hypot(y - 1.08).hypot(z + 8.78) < 0.12);
    for step in 0..=80 {
        let x = step as f32 * 0.1;
        for side in [-1., 0., 1.] {
            assert_eq!(route::aim(1, [x, 2.17, -0.69 * x + side]), 2);
        }
    }
}

#[test]
fn crossing_the_inlay_ends_the_volley_and_reveals_the_last_bell_together() {
    let mut g = start();
    g.advance(-1., 0., 0, 10 + route::CHIME);
    g.advance(16., -7., 1, 10 + route::CHIME);
    let ([x, z], [dx, dz]) = route::final_stone();
    g.advance(x - dx * 0.05, z - dz * 0.05, 2, 20);
    assert_eq!((g.get("lake.bells"), g.get("lake.aim"), g.get("lake.chime")), (2, 0, 0));
    assert!(g.get("lake.wind") > 0);
    g.advance(x + dx * 0.05, z + dz * 0.05, 2, 1);
    assert_eq!((g.get("lake.wind"), g.get("lake.aim"), g.get("lake.chime")), (0, 1, 1));
    g.advance(x + dx * 0.05, z + dz * 0.05, 2, 9);
    assert_eq!(g.get("lake.solved"), 1);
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
fn every_stone_carries_weight_on_its_seating_tick() {
    for (index, &(ax,az,bx,bz,count)) in route::SPANS.iter().enumerate() {
        let stage = index as i32+1;
        for stone in 0..count {
            let u = (stone as f32+0.5)/count as f32;
            let (x,z) = (ax+(bx-ax)*u,az+(bz-az)*u);
            let seated = route::CHIME-route::seat_tick(stone);
            if !route::supported(stage-1,x,z) {
                assert_eq!(route::surface(stage,seated+1,x,z),-80.);
            }
            assert!(route::surface(stage,seated,x,z)>=0.26);
            assert!(route::supported_now(stage,0,x,z));
        }
    }
    // Traversing the depressed boards stays flush with the first stone.
    let left = route::surface(0,0,-0.01,0.);
    let right = route::surface(1,0,0.01,0.);
    assert!((left-right).abs()<0.001 && left<0.30);
}
#[test]
fn reflection_requires_paid_hit_only() {
    assert_eq!(route::reflection(true, 9, true), 0);
    assert_eq!(route::reflection(false, 100, true), 0);
    assert_eq!(route::reflection(true, 10, true), 2);
    assert_eq!(route::reflection(true, 10, false), 3);
}

extern crate self as engine_script_sdk;
#[path = "../../Coding/Game Engine/crates/script-sdk/src/behavior.rs"]
pub mod behavior;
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
    reduced: bool,
    visible: BTreeMap<String, bool>,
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
    fn visible(&mut self, k: &str, visible: bool) {
        self.visible.insert(k.into(), visible);
    }
    fn light(&mut self, k: &str, on: bool, _: f32, _: [f32; 3]) {
        self.visible(k, on);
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
        k == self.action || (k == "reduce_motion" && self.reduced)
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
            grounded: g.get("airborne") == 0,
            sprinting: g.get("sprint") != 0,
        })
    }
}
mod hands {
    pub const HANDS: &str = "hands";
    pub fn defending(g: &crate::Game) -> bool {
        g.held("defend") && g.get("ward.rearm") == 0
    }
    pub fn reading(g: &crate::Game) -> bool {
        g.get("book") == 1
    }
    pub fn equip(_: &mut crate::Game) {}
    pub fn update(g: &mut crate::Game, _: &crate::motor::Motion) {
        if !g.held("defend") {
            g.set("ward.rearm", 0);
        }
    }
}
mod stream {
    pub fn stop(g: &mut crate::Game) {
        g.set("stream.active", 0);
        g.set("stream.hit", 0);
    }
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
    // The combat timing tests play with the cinematic bypassed.
    let mut g = Game { reduced: true, ..Game::default() };
    g.position("stride", [0.; 3]);
    g.position("lake-aim", [0., 0., -16.99]);
    lake::step(&mut g).unwrap();
    assert_eq!(g.get("lake.active"), 1);
    g.action = "interact";
    g.advance(-1., 0., 0, 1);
    assert_eq!(g.get("specula.equipped"), 1);
    g.action = "defend";
    g
}

fn first_span() -> Game<'static> {
    let mut g = start();
    g.reduced = false;
    g.advance(-1., 0., 0, 10 + route::CHIME);
    assert_eq!(g.get("lake.bells"), 1);
    assert_eq!(g.get("lake.witnessed"), 0);
    g
}

#[test]
fn the_teacher_waits_for_the_first_grounded_step_outside_the_book() {
    let mut g = first_span();
    g.advance(0.69, -0.48, 3, 90);
    assert_eq!(lake::target(&g), None);
    g.set("airborne", 1);
    g.advance(0.7, -0.48, 3, 30);
    g.set("airborne", 0);
    g.action = "journal";
    g.advance(0.7, -0.48, 3, 1);
    g.set("book", 1);
    g.action = "";
    g.advance(0.7, -0.48, 3, 90);
    assert_eq!(g.get("lake.witnessed"), 0);
    assert_eq!(g.get("lake.wind"), 0);
    assert_eq!(g.get("lake.bolt"), 0);
    g.set("book", 0);
    g.advance(0.7, -0.48, 3, 1);
    assert_eq!(g.get("lake.intro"), route::INTRO);
    assert_eq!(g.get("lake.witnessed"), 1);
}

#[test]
fn the_reveal_consumes_exactly_450_ticks_and_never_borrows_a_guard() {
    let mut g = first_span();
    g.set("stream.active", 1);
    g.set("stream.hit", 1);
    g.set("lumina.mode", 1);
    g.set("motor.jump", 4);
    g.advance(0.7, -0.48, 3, 1);
    let foot = g.objects["walker"];
    assert_eq!(g.get("lake.intro"), 450);
    for k in ["hands", "chroma-marker", "lumina-light"] {
        assert!(!g.visible[k]);
    }
    for k in ["stream.active", "stream.hit", "lake.mirror", "lake.guard", "motor.jump"] {
        assert_eq!(g.get(k), 0);
    }
    g.position("stride", [20., 0., -10.]);
    for _ in 1..450 {
        lake::step(&mut g).unwrap();
        assert_eq!(g.objects["walker"], foot);
        assert_eq!(g.get("lake.wind"), 0);
        assert_eq!(g.get("lake.bolt"), 0);
        assert_eq!(lake::target(&g), None);
    }
    assert_eq!(g.get("lake.intro"), 1);
    lake::step(&mut g).unwrap();
    assert_eq!(g.get("lake.intro"), 0);
    assert_eq!(g.get("lake.wind"), route::WIND);
    assert_eq!(g.get("lake.sender"), 1);
    assert_eq!(g.get("motor.x"), 200000);
    assert_eq!(g.get("motor.z"), -100000);
    assert_eq!(lake::target(&g), Some(0));
    assert!(g.visible["hands"] && g.visible["chroma-marker"]);
    g.advance(0.7, -0.48, 3, 1);
    assert_eq!(g.get("lake.mirror"), 1);
    assert_eq!(g.get("lake.guard"), 0);
    g.action = "";
    g.advance(0.7, -0.48, 3, 1);
    g.action = "defend";
    g.advance(0.7, -0.48, 3, 1);
    assert_eq!(g.get("lake.mirror"), 1);
    assert_eq!(g.get("lake.guard"), 12);
}

#[test]
fn holding_through_the_cut_and_raising_after_it_both_return_the_bolt() {
    for held in [false, true] {
        let mut g = first_span();
        g.action = if held { "defend" } else { "" };
        g.advance(0.7, -0.48, 3, 1 + route::INTRO);
        assert_eq!(g.get("lake.wind"), route::WIND);
        g.action = "defend";
        g.advance(0.7, -0.48, 3, 1);
        assert_eq!(g.get("lake.guard"), if held { 0 } else { 12 });
        g.advance(0.7, -0.48, 3, 199);
        assert_eq!(g.get("lake.mirror"), 1);
        assert_eq!(g.get("player.hp"), 100);
        assert_eq!(g.get("player.mana"), 90);
        assert_eq!(g.get("lake.bolt"), 2);
    }
}

#[test]
fn skipping_starts_the_full_warning_and_a_fall_never_replays_the_shot() {
    for reduced in [false, true] {
        let mut g = first_span();
        g.reduced = reduced;
        g.advance(3.6, -2.48, 3, 1);
        if !reduced {
            assert_eq!(g.get("lake.intro"), route::INTRO);
            g.action = "skip_intro";
            g.advance(3.6, -2.48, 3, 1);
        }
        assert_eq!(g.get("lake.intro"), 0);
        assert_eq!(g.get("lake.witnessed"), 1);
        assert_eq!(g.get("lake.wind"), route::WIND);
        g.reduced = false;
        g.position("walker", [4., 0.5, 0.]);
        lake::step(&mut g).unwrap();
        lake::step(&mut g).unwrap();
        g.action = "defend";
        g.advance(-1., 0., 0, 10 + route::CHIME);
        g.advance(3.6, -2.48, 3, 1);
        assert_eq!(g.get("lake.intro"), 0);
        assert_eq!(g.get("lake.wind"), route::WIND);
    }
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
    assert_eq!(g.get("lake.shards"), 0);
    for _ in 0..60 {
        g.advance(3.6, -2.48, 3, 1);
        if g.get("lake.echo") == 0 { break; }
    }
    assert_eq!(g.get("lake.echo"), 0);
    assert_eq!(g.get("player.hp"), 100);
    assert_eq!((g.get("lake.broken"), g.get("lake.shards")), (1, 66));
    g.advance(3.6, -2.48, 3, 65);
    assert_eq!((g.get("lake.broken"), g.get("lake.shards")), (1, 1));
    g.advance(3.6, -2.48, 3, 1);
    assert_eq!((g.get("lake.broken"), g.get("lake.shards")), (0, 0));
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
    g.action = "defend";
    g.advance(-1.,0.,0,10);
    assert_eq!(g.get("lake.echo"),1);
    assert_eq!(g.get("lake.flash"),route::CHIME);
    assert_eq!(g.get("lake.bolt"),0);
    assert_eq!(g.objects["lake-span-2"],[0.,-120.,0.]);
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
    for (mask, turn, right_step, x, z, sender) in [
        (6, 1, 0, 18., -6.5, 2),
        (4, 1, 0, 18., -6.5, 0),
        (6, 1, 0, 22., -5., 3),
        (6, 0, 0, 22., -5., 2),
        (2, 0, 0, 16., -10., 0),
        // Same footprint. The requested twin can now see us from the bank.
        (6, 1, 6800, 18., -6.5, 3),
    ] {
        let mut g = start();
        g.advance(-1., 0., 0, 12);
        g.advance(13., -12., 1, 15);
        g.set("lake.echo", mask);
        g.set("lake.turn", turn);
        g.set("lake.right", right_step);
        g.advance(x, z, -1, 1);
        assert_eq!(g.get("lake.sender"), sender, "mask {mask}, step {right_step}");
    }
}

#[test]
fn stepping_aside_after_the_charge_flashes_beats_the_committed_shot() {
    let mut g = start();
    g.advance(-1., 0., 0, 10);
    g.action = "";
    g.advance(3.6, -2.48, 3, 61);
    assert_eq!(g.get("lake.wind"), 12);
    // Move laterally on the span in the final 0.2 s before release.
    for j in 1..=12 {
        g.advance(3.6, -2.48 + j as f32 * 0.06, 3, 1);
    }
    assert_eq!(g.get("lake.bolt"), 1);
    g.advance(3.6, -1.76, 3, 70);
    assert_eq!(g.get("player.hp"), 100);
    assert_eq!(g.get("lake.echo"), 1);
}

#[test]
fn stepping_just_beyond_acquisition_range_does_not_drop_an_active_warning() {
    let mut g = start();
    g.advance(-1., 0., 0, 10);
    g.action = "";
    // About 9.06 m from the teacher. Close enough to track, too far to acquire.
    g.advance(0.8, -0.05, 3, 1);
    assert_eq!(g.get("lake.wind"), 0);
    g.advance(0.8, -0.65, 3, 1);
    assert_eq!(g.get("lake.wind"), route::WIND);
    g.advance(0.8, -0.05, 3, 1);
    assert_eq!(g.get("lake.wind"), route::WIND - 1);
}

#[test]
fn stepping_out_of_sight_forces_a_fresh_warning_and_preserves_cover() {
    let mut g = start();
    g.advance(-1., 0., 0, 10);
    g.action = "";
    g.advance(0.8, -0.65, 3, 27);
    assert!(g.get("lake.wind") > 0);
    g.advance(0.8, 0.35, 3, 1);
    assert_eq!(g.get("lake.wind"), 0);
    assert_eq!(g.get("lake.sender"), 0);
    g.advance(0.8, -0.65, 3, 24);
    assert_eq!(g.get("lake.wind"), route::WIND);
    g.advance(-0.5, 0., 3, 100);
    for key in ["lake.bolt", "lake.wind", "lake.sender", "lake.cooldown", "lake.bx"] {
        assert_eq!(g.get(key), 0);
    }
}

#[test]
fn far_echo_leads_a_stride_but_cannot_aim_off_the_span() {
    let eye = [21., 2.17, -5.45];
    let stride = [3., 0., 0.87];
    assert_eq!(route::commitment(0, eye, stride), eye);
    let near = route::commitment(1, eye, stride);
    let far = route::commitment(2, eye, stride);
    assert!(far[0] > near[0] && near[0] > 21.6 && far[0] <= 21.87);
    assert_eq!(route::commitment(1, eye, [0.; 3]), eye);
    let brink = [21., 2.17, -4.1];
    assert_eq!(route::commitment(1, brink, [0., 0., 3.]), brink);
}

#[test]
fn sustained_paint_shatters_the_echo_once_on_the_thirtieth_hit() {
    let mut g = start();
    g.advance(-1., 0., 0, 10 + route::CHIME);
    g.action = "cast";
    g.set("stream.hit", 1);
    for k in 1..180 {
        g.set("stream.clock", k);
        g.advance(3.6, -2.48, 3, 1);
    }
    assert_eq!((g.get("lake.h0"), g.get("lake.echo")), (29, 1));
    assert_eq!((g.get("lake.broken"), g.get("lake.shards")), (0, 0));
    g.set("stream.clock", 180);
    g.advance(3.6, -2.48, 3, 1);
    assert_eq!((g.get("lake.h0"), g.get("lake.echo")), (30, 0));
    assert_eq!((g.get("lake.broken"), g.get("lake.shards")), (1, 66));
    assert_eq!(lake::target(&g), None);
    assert_eq!(lake::target_center(&g), None);
    g.advance(3.6, -2.48, 3, 66);
    assert_eq!(g.get("lake.h0"), 30);
    assert_eq!((g.get("lake.broken"), g.get("lake.shards")), (0, 0));
}

#[test]
fn sustained_stream_staggers_tracking_but_cannot_erase_a_committed_bolt() {
    for early in [true, false] {
        let mut g = start();
        g.advance(-1., 0., 0, 10);
        g.action = "";
        g.advance(3.6, -2.48, 3, if early { 23 } else { 33 });
        g.set("stream.hit", 1);
        for k in 1..=30 {
            g.set("stream.clock", k);
            g.advance(3.6, -2.48, 3, 1);
        }
        g.set("stream.hit", 0);
        if early {
            assert_eq!(g.get("lake.wind"), 0);
            assert_eq!(g.get("lake.cooldown"), route::STAGGER);
            g.advance(3.6, -2.48, 3, route::STAGGER);
            assert_eq!(g.get("lake.wind"), route::WIND);
        } else {
            g.advance(3.6, -2.48, 3, 10);
            assert_eq!(g.get("lake.bolt"), 1);
        }
        assert_eq!(g.get("lake.h0"), 5);
        assert_eq!(g.get("lake.echo"), 1);
    }
}

#[test]
fn a_distant_twin_must_run_into_range_before_it_can_steal_the_charge() {
    let mut g = start();
    g.advance(-1., 0., 0, 12);
    g.advance(13., -12., 1, 15);
    // The right twin has started moving but is still beyond nine metres.
    g.advance(19., -6., 4, 32);
    assert_eq!((g.get("lake.sender"), g.get("lake.relay")), (2, 0));
    g.advance(19., -6., 4, 41);
    assert_eq!((g.get("lake.sender"), g.get("lake.bolt")), (2, 1));
}

fn paired_guard(aim: i32) -> Game<'static> {
    let mut g = start();
    g.advance(-1., 0., 0, 12);
    g.advance(13., -12., 1, 15);
    g.advance(21., -5., aim, 31);
    assert_eq!((g.get("lake.sender"), g.get("lake.wind")), (2, 42));
    g
}

#[test]
fn pair_steals_an_early_focused_guard_once_then_honours_the_return() {
    let mut g = paired_guard(4);
    g.advance(21., -5., 4, 1);
    assert_eq!((g.get("lake.sender"), g.get("lake.relay")), (3, 60));
    assert_eq!(g.get("player.mana"), 100);
    g.advance(21., -5., 5, 60);
    assert_eq!((g.get("lake.sender"), g.get("lake.bolt")), (3, 1));
    assert_eq!(g.get("lake.relay"), 0);
    g.advance(21., -5., 5, 135);
    assert_eq!(g.get("player.hp"), 100);
    assert_eq!(g.get("lake.echo"), 2);
    assert!(g.get("player.mana") < 100);
    assert_eq!(g.get("lake.broken"), 3);
    assert!(g.get("lake.shards") > 0);
    g.advance(27., -3.5, 2, 10);
    assert_eq!(g.get("lake.solved"), 1);
    assert_eq!((g.get("lake.broken"), g.get("lake.shards")), (0, 0));
}

#[test]
fn a_decoy_cannot_fire_without_an_open_partner_or_from_the_safe_shore() {
    for (aim, mask, mirror) in [(5, 6, true), (4, 2, true), (4, 6, false)] {
        let mut g = paired_guard(aim);
        g.set("lake.echo", mask);
        if !mirror { g.action = ""; }
        g.advance(21., -5., aim, 42);
        assert_eq!((g.get("lake.sender"), g.get("lake.bolt")), (2, 1));
        assert_eq!(g.get("lake.relay"), 0);
    }
    let mut g = paired_guard(4);
    g.advance(21., -5., 4, 5);
    g.advance(27., -3.5, 4, 1);
    for key in ["lake.sender", "lake.relay", "lake.bolt", "lake.wind"] {
        assert_eq!(g.get(key), 0);
    }
}

#[test]
fn twins_move_in_opposition_then_plant_before_a_return() {
    let mut g = paired_guard(-1);
    let left = g.objects["lake-target-4"];
    let right = g.objects["lake-target-5"];
    assert!(left[0] < 23.6 && right[0] > 25.4);
    assert_eq!(left, g.objects["lake-target-7"]);
    assert_eq!(right, g.objects["lake-target-8"]);
    g.advance(21., -5., -1, 22);
    assert_eq!(g.get("lake.wind"), 20);
    let planted = g.objects["lake-target-4"];
    g.advance(22., -5., 4, 20);
    assert_eq!(g.objects["lake-target-4"], planted);
    assert_eq!(g.get("lake.bx"), (planted[0] * 1000.).round() as i32);
    g.advance(21., -5., 4, 100);
    assert_eq!(g.get("lake.echo"), 4);
    assert_eq!(g.get("player.hp"), 100);
}

#[test]
fn a_glance_buys_safety_but_the_other_twin_takes_the_opening() {
    let mut g = paired_guard(-1);
    g.advance(21., -5., 7, 42);
    for _ in 0..65 {
        g.advance(21., -5., 7, 1);
        if g.get("lake.bolt") == 3 { break; }
    }
    assert_eq!(g.get("lake.bolt"), 3);
    assert_eq!(g.get("player.hp"), 100);
    assert_eq!(g.get("player.mana"), 90);
    g.advance(21., -5., 7, 42);
    assert_eq!(g.get("lake.bolt"), 0);
    g.advance(21., -5., 7, 1);
    assert_eq!((g.get("lake.sender"), g.get("lake.wind")), (3, route::WIND));
    // Walk out of the twin's line after the white flash. No second catch.
    g.action = "";
    g.advance(21., -5., -1, 52);
    for j in 1..=20 {
        g.advance(21. + 0.05 * j as f32, -5., -1, 1);
    }
    g.advance(22., -5., -1, 90);
    assert_eq!(g.get("player.hp"), 100);
    assert_eq!(g.get("lake.echo"), 6);
}

#[test]
fn teacher_copies_a_sidestep_and_resets_both_sensors_at_safety() {
    let mut g = start();
    g.advance(-1., 0., 0, 12);
    g.action = "";
    g.advance(3.6, -1.5, 3, 30);
    let left = g.objects["lake-target-3"];
    assert!(left[2] < -6.);
    assert_eq!(left, g.objects["lake-target-6"]);
    g.advance(3.6, -3.45, 3, 30);
    let right = g.objects["lake-target-3"];
    assert!(right[2] > -5.25);
    assert_eq!(right, g.objects["lake-target-6"]);
    g.advance(10., -6.9, -1, 1);
    assert_eq!(g.objects["lake-target-3"], route::ECHOES[0]);
    assert_eq!(g.objects["lake-target-6"], route::ECHOES[0]);
    assert_eq!(g.get("lake.wind"), 0);
}

#[test]
fn timing_an_off_axis_block_keeps_the_long_recovery() {
    let mut g = paired_guard(-1);
    g.action = "";
    g.advance(21., -5., 7, 42 + 28);
    g.action = "defend";
    g.advance(21., -5., 7, 10);
    assert_eq!(g.get("lake.bolt"), 3);
    assert!(g.get("lake.guard") < 0);
    g.advance(21., -5., 7, 45);
    assert_eq!(g.get("lake.wind"), 0);
    assert_eq!(g.get("lake.bolt"), 0);
    assert!(g.get("lake.cooldown") > 0);
}

#[test]
fn a_stationary_guard_cannot_freeze_the_flanking_twin() {
    let mut g = paired_guard(-1);
    let start = g.objects["lake-target-5"];
    g.advance(21., -5., -1, 42);
    let firing = g.objects["lake-target-4"];
    let crossing = g.objects["lake-target-5"];
    assert!(start[0] - crossing[0] > 2.);
    g.advance(21., -5., 4, 40);
    assert_eq!(g.get("lake.bolt"), 2);
    assert_eq!(firing, g.objects["lake-target-4"]);
    assert!(crossing[0] - g.objects["lake-target-5"][0] > 1.5);
    assert_eq!(g.objects["lake-target-5"], g.objects["lake-target-8"]);
}

#[test]
fn paint_knocks_a_running_twin_out_of_its_cast_and_opens_its_shell() {
    let mut g = paired_guard(-1);
    g.action = "cast";
    g.set("stream.hit", 1);
    for tick in 1..=18 {
        g.set("stream.clock", tick);
        g.advance(21., -5., 4, 1);
    }
    assert_eq!(g.get("lake.wind"), 0);
    assert_eq!(g.get("lake.h1"), 3);
    let height = g.objects["lake-target-4"][1];
    for tick in 19..=36 {
        g.set("stream.clock", tick);
        g.advance(21., -5., 4, 1);
    }
    assert!(g.objects["lake-target-4"][1] < height - 0.4);
    assert_eq!(lake::target_center(&g), Some(g.objects["lake-target-4"]));
    assert_eq!(g.get("lake.h1"), 12);
    for tick in 37..=72 {
        g.set("stream.clock", tick);
        g.advance(21., -5., 4, 1);
    }
    assert_eq!(g.get("lake.echo"), 4);
    assert_eq!(g.get("player.hp"), 100);
}

#[test]
fn walking_clear_of_a_locked_twin_opens_an_attack_without_spending_mana() {
    let mut g = paired_guard(-1);
    g.action = "";
    g.advance(21., -5., -1, 22);
    for j in 1..=20 {
        g.advance(21. + j as f32 * 0.05, -5., -1, 1);
    }
    g.advance(22., -5., 4, 46);
    assert!(g.get("lake.stun") > 45);
    assert_eq!((g.get("player.hp"), g.get("player.mana")), (100, 100));
    assert_eq!(g.get("lake.echo"), 6);
    g.set("stream.hit", 1);
    g.set("stream.clock", 6);
    g.advance(22., -5., 4, 1);
    assert_eq!(g.get("lake.h1"), 3);
    g.set("stream.hit", 0);
    g.advance(22., -5., 4, 70);
    assert_eq!(g.get("lake.stun"), 0);
    assert_eq!(g.objects["lake-target-4"][1], 2.4);
}

#[test]
fn twins_can_be_aimed_at_before_their_first_stride() {
    let mut g = start();
    g.advance(-1., 0., 0, 12);
    g.advance(13., -12., 1, 15);
    assert_eq!(g.get("lake.wind"), 0);
    for i in 1..=2 {
        let center = route::caster(i, 0, 0);
        assert_eq!(g.objects[&format!("lake-target-{}", 3 + i)], center);
        assert_eq!(g.objects[&format!("lake-target-{}", 6 + i)], center);
    }
}
