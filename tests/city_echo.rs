//! Drive the same overhead tick used by the shipped city, with a fixed cursor.
#![allow(dead_code)]
extern crate self as engine_script_sdk;
#[path = "../../Coding/Game Engine/crates/script-sdk/src/behavior.rs"]
pub mod behavior;
#[path = "../gameplay/areas/eternal-city/city.rs"]
mod city;
#[path = "../gameplay/areas/eternal-city/city_aim.rs"]
mod sampled_pointer;
use std::collections::BTreeMap;
const HEART: &str = "heart";
const LAKE: &str = "lake";
mod chapters {
    pub const HEART: bool = true;
    pub const LAKE: bool = true;
}
mod movement_audio {
    pub enum Surface {
        Pavement,
    }
    pub fn update(_: &mut crate::Game, _: f32, _: bool, _: bool, _: bool, _: Surface) {}
}
mod inventory {
    pub fn clear_feedback(_: &mut crate::Game) {}
    pub fn commit(_: &mut crate::Game) {}
    pub fn use_potions(_: &mut crate::Game) -> bool {
        true
    }
}
mod passage {
    pub fn leave_city(_: &mut crate::Game) {}
}
mod hands {
    pub fn equip(_: &mut crate::Game) {}
}
mod city_aim {
    pub fn aim(g: &crate::Game) -> [i32; 2] {
        g.cursor.unwrap_or([-3000, 0])
    }
}

#[derive(Default)]
pub struct Game<'a> {
    values: BTreeMap<String, i32>,
    objects: BTreeMap<String, [f32; 3]>,
    action: &'a str,
    previous: &'a str,
    cursor: Option<[i32; 2]>,
}
impl<'a> Game<'a> {
    fn get(&self, key: &str) -> i32 {
        self.values.get(key).copied().unwrap_or(0)
    }
    fn set(&mut self, key: &str, value: i32) {
        self.values.insert(key.into(), value);
    }
    fn position(&mut self, key: &str, pos: [f32; 3]) {
        self.objects.insert(key.into(), pos);
    }
    fn local_position(&self, key: &str) -> Option<[f32; 3]> {
        self.objects.get(key).copied()
    }
    fn pressed(&self, key: &str) -> bool {
        self.held(key) && !self.previous.split_ascii_whitespace().any(|held| held == key)
    }
    fn held(&self, key: &str) -> bool {
        self.action.split_ascii_whitespace().any(|held| held == key)
    }
    fn step_seconds(&self) -> f32 {
        1. / 60.
    }
    fn save(&self) {}
    fn travel(&self, _: &str) {
        panic!("unexpected travel")
    }
    fn play(&mut self, action: &'a str, n: i32) {
        self.action = action;
        for _ in 0..n {
            city::step(self).unwrap();
            self.previous = action;
        }
    }
}
fn street() -> Game<'static> {
    let mut g = Game::default();
    g.position("walker", [21.5, 0., 3.68]);
    for (key, value) in [
        ("city.x", 21500),
        ("city.z", 3680),
        ("city.side", 1),
        ("city.bx", -10000),
        ("city.bull", 3),
        ("city.delay", 230),
        ("player.hp", 100),
        ("player.mana", 100),
    ] {
        g.set(key, value);
    }
    g
}
#[test]
fn valid_ignis_target_needs_a_new_click_after_sprint_even_without_movement() {
    let mut g = street();
    g.set("ignis.equipped", 1);
    g.set("city.new", 1);
    g.play("sprint cast", 1);
    assert_eq!(g.get("city.target"), 3);
    assert_eq!(g.get("city.cast_hint"), 1); // Release Shift.
    assert_eq!(g.get("city.flight"), 0);
    g.play("cast", 4);
    assert_eq!(g.get("city.cast_hint"), 2); // Release LMB and click again.
    assert_eq!(g.get("city.flight"), 0);
    g.play("", 1);
    assert_eq!(g.get("city.cast_hint"), 0);
    g.play("cast", 1);
    assert_eq!(g.get("city.flight"), 12);
    assert_eq!(g.get("city.pending"), 3);
    assert_eq!(g.get("player.mana"), 100);
}

#[test]
fn cursor_past_either_side_of_the_market_never_clamps_to_a_paid_shot() {
    let mut g = street();
    // X=31 with Z=15 and Z=31 with X=15 are off-grid samples due east/west.
    for (action, sign) in [
        ("atlas_confirm terra_up terra_down crouch skip_intro equip_chroma equip_terra equip_specula equip_textura equip_lumina", 1),
        ("atlas_confirm terra_up terra_down crouch skip_intro equip_terra equip_specula equip_textura equip_lumina equip_ignis", -1),
    ] {
        g.action = action;
        let [x, z] = sampled_pointer::aim(&g);
        assert!(x * sign > 15000);
        assert_eq!(z, 0);
    }
}

#[test]
fn blocked_or_distant_hearth_does_not_spend_mana_on_the_nearby_paving() {
    for (x, z, cursor, reason) in [
        (3750, 4000, [14000, -800], 3), // Glass is just beyond 15 m.
        (0, 17000, [0, -10400], 4), // The oven roof blocks Coal at the gate.
        (9100, 4130, [-15000, -8000], 3), // Free aim beyond 15 m.
    ] {
        let mut g = street();
        g.set("city.x", x);
        g.set("city.z", z);
        g.set("ignis.equipped", 1);
        g.cursor = Some(cursor);
        g.play("cast", 1);
        assert_eq!(g.get("city.cast_hint"), reason);
        assert_eq!(g.get("city.target"), 0);
        assert_eq!(g.get("city.flight"), 0);
        assert_eq!(g.get("player.mana"), 100);
    }
}

#[test]
fn a_workshop_cast_from_the_market_leaves_an_afterimage_in_the_street() {
    let mut g = street();
    g.set("city.x", 5460);
    g.set("city.z", 6470);
    g.set("city.tick", 149);
    g.set("city.new", 1);
    g.set("ignis.equipped", 1);
    g.play("", 14);
    g.play("city_up sprint", 18);
    g.play("page_right sprint", 28);
    g.play("", 4);
    g.cursor = Some([10000, -800]);
    g.play("cast", 1);
    assert_eq!(g.get("city.target"), 3);
    assert_eq!(g.get("city.trace"), 36);
    assert_eq!(g.objects["city-echo-1"], [5.46, 0., 6.47]);
    g.play("", 12);
    assert_eq!((g.get("city.old"), g.get("city.new")), (1, 3));
    g.play("", 42);
    assert_eq!(g.get("city.bolt"), 1);
    assert_eq!(g.get("city.shotz"), 4130);
    assert!(g.get("city.shotx") < g.get("city.x"));
}

fn corner() -> Game<'static> {
    let mut g = street();
    g.set("city.x", 16780);
    g.set("city.cool", 97);
    g.play("page_right", 48);
    g.play("city_up", 48);
    g
}

fn corner_cast() -> Game<'static> {
    let mut g = corner();
    g.play("cast", 1);
    g
}

#[test]
fn the_burning_copy_takes_the_corner_and_fires_at_the_abandoned_spot() {
    let mut g = corner_cast();
    assert_eq!(g.get("city.imprint"), 1);
    assert_eq!(g.objects["city-mark"], [20.62, 0., -0.16]);
    let first = g.objects["city-echo-1"];
    assert!((16.78..20.62).contains(&first[0]));
    assert_eq!(first[2], 3.68);
    g.play("page_right", 36);
    assert_eq!(g.objects["city-mark"], [20.62, 0., -0.16]);
    let planted = g.objects["city-echo-1"];
    assert_eq!(planted[0], 20.62);
    assert!(planted[2] < first[2] && planted[2] > 1.84);
    g.play("", 18);
    assert_eq!(g.get("city.bolt"), 1);
    assert!(g.objects["city-mark"][1] < -100.);
    assert_eq!(g.objects["city-bolt"][0], planted[0]);
    assert_eq!(g.objects["city-bolt"][2], planted[2]);
    assert_eq!(g.get("city.endx"), 20620);
    assert!(g.get("city.endz") < -160);
    g.play("", 50);
    assert_eq!(g.get("player.hp"), 100);
}

#[test]
fn the_next_warning_starts_at_the_arcade_after_the_afterimage_fades() {
    let mut g = corner_cast();
    g.play("", 193);
    assert_eq!(g.get("city.cool"), 1);
    g.play("", 1);
    assert_eq!(g.get("city.wind"), 66);
    assert_eq!(g.objects["city-echo-1"], [25.23, 0., 3.68]);
}

#[test]
fn specula_returns_to_the_planted_copy_instead_of_the_distant_arcade() {
    let mut g = corner_cast();
    g.set("specula.equipped", 1);
    g.cursor = Some([0, 3500]);
    g.play("defend", 68);
    assert_eq!(g.get("city.bolt"), 2);
    assert_eq!((g.get("city.endx"), g.get("city.endz")), (20620, 2240));
    g.play("defend", 20);
    assert_eq!(g.get("city.echo"), 2);
    assert_eq!(g.get("player.hp"), 100);
}

#[test]
fn a_direct_ignis_hit_is_not_evaded_by_leaping_into_the_trail() {
    let mut g = corner();
    g.set("ignis.equipped", 1);
    g.cursor = Some([4610, 3840]);
    g.play("cast", 1);
    assert_eq!(g.get("city.trace"), 0);
    g.play("", 12);
    assert_eq!(g.get("city.echo"), 2);
    assert_eq!(g.get("city.wind"), 0);
}

#[test]
fn baiting_the_bull_opens_the_east_arcade_without_touching_the_fires() {
    let mut g = street();
    for (key, value) in [
        ("city.x", 9100), ("city.z", 4130),
        ("city.bx", 9000), ("city.bz", -1620),
        ("city.bull", 0), ("city.delay", 0),
        ("ignis.equipped", 1), ("city.old", 3), ("city.new", 2),
    ] {
        g.set(key, value);
    }
    g.cursor = Some([0, -4000]);
    g.play("cast", 1);
    assert_eq!(g.get("city.redirect"), 1);
    assert_eq!(g.get("city.bellows"), 0);
    g.play("", 103);
    assert!(g.get("city.bellows") > 230);
    g.play("page_right sprint", 76);
    g.play("city_up sprint", 24);
    // The southern grate normally burns at tick 204.
    assert_eq!(g.get("city.tick"), 204);
    assert_eq!(g.get("city.burn") & 6, 0);
    assert!(g.objects["city-jet-1"][1] < -100.);
    assert_eq!(g.get("player.hp"), 100);
    g.play("city_up sprint", 38);
    assert_eq!(g.get("city.z"), -3930);
    assert_eq!(g.get("city.wind"), 0);
    assert_eq!(g.get("city.bolt"), 0);
    assert_eq!((g.get("city.old"), g.get("city.new")), (3, 2));
    assert_eq!(g.get("player.hp"), 100);
    assert_eq!(g.get("city.deaths"), 0);
}

#[test]
fn capture_erases_the_old_street_and_its_warning() {
    let mut g = corner_cast();
    g.set("city.bull", 2);
    for key in ["city.bx", "city.goalx"] {
        g.set(key, 20620);
    }
    for key in ["city.bz", "city.goalz"] {
        g.set(key, -160);
    }
    g.play("", 1);
    assert_eq!(g.get("city.deaths"), 1);
    assert_eq!(g.get("city.trace"), 0);
    assert_eq!(g.get("city.imprint"), 0);
    assert!(g.objects["city-mark"][1] < -100.);
    for i in 0..12 {
        assert!(g.objects[&format!("city-print-{i}")][1] < -100.);
    }
    assert_eq!(g.objects["city-echo-1"], [25.23, 0., 3.68]);
}

#[test]
fn the_city_aims_at_the_cast_instead_of_tracking_the_escape() {
    let mut g = street();
    g.play("cast", 1);
    assert_eq!((g.get("city.imprint"), g.get("city.wind")), (1, 54));
    g.play("city_up", 26);
    g.play("", 28);
    assert_eq!(g.get("city.bolt"), 1);
    assert_eq!(g.get("city.endz"), 3680);
    g.play("", 55);
    assert_eq!(g.get("player.hp"), 100);
    let mut stationary = street();
    stationary.play("cast", 1);
    stationary.play("", 100);
    assert_eq!(stationary.get("player.hp"), 85);
}
#[test]
fn bull_crossing_incoming_fire_stumbles_but_a_return_stays_reflectable() {
    for (bolt, redirect, stumbles) in [(1, 0, true), (2, 0, false), (1, 1, false)] {
        let mut g = street();
        for (key, value) in [
            ("city.bolt", bolt),
            ("city.shotx", 23000),
            ("city.shotz", 3680),
            ("city.endx", if bolt == 1 { 13000 } else { 25230 }),
            ("city.endz", 3680),
            ("city.redirect", redirect),
            ("city.bull", 2),
            ("city.bx", 23000),
            ("city.bz", 3670),
            ("city.goalx", 23000),
            ("city.goalz", 0),
        ] {
            g.set(key, value);
        }
        g.play("", 1);
        assert_eq!(g.get("city.bull") == 3, stumbles);
        assert_eq!(g.get("city.snare") > 0, stumbles);
        assert_eq!(g.get("city.bolt") == 0, stumbles);
        assert_eq!(g.get("player.hp"), 100);
    }
}

#[test]
fn the_copy_cannot_steal_a_committed_shot() {
    for wind in [18, 12, 1] {
        let mut g = street();
        g.set("city.wind", wind);
        g.set("city.endx", 16000);
        g.set("city.endz", 1000);
        g.play("cast", 1);
        assert_eq!(g.get("city.imprint"), 0);
        assert_eq!(g.get("city.endz"), 1000);
    }
}

#[test]
fn an_echo_mark_fades_when_its_ring_is_dispersed() {
    let mut g = street();
    g.play("cast", 1);
    assert_eq!(g.get("city.imprint"), 1);
    g.set("city.echo", 2);
    g.play("", 110);
    assert_eq!(g.get("city.bolt"), 0);
    assert_eq!(g.get("city.imprint"), 0);
    assert_eq!(g.get("player.hp"), 100);
}

#[test]
fn an_imprint_leaves_time_to_mirror_and_send_the_bolt_home() {
    let mut g = street();
    g.set("specula.equipped", 1);
    g.set("city.x", 26500);
    g.play("cast", 1);
    g.play("defend", 100);
    assert_eq!(g.get("city.ward"), 1);
    assert_eq!(g.get("player.hp"), 100);
    assert_eq!(g.get("city.echo"), 2);
}
#[test]
fn an_ordinary_shot_marks_the_locked_player_position_until_release() {
    let mut g = street();
    g.play("", 48);
    assert_eq!(g.get("city.wind"), 19);
    assert!(g.objects["city-mark"][1] < -100.);
    g.play("", 1);
    assert_eq!(g.objects["city-mark"], [21.5, 0., 3.68]);
    g.play("city_up", 17);
    assert_eq!(g.get("city.z"), 2320);
    assert_eq!(g.objects["city-mark"], [21.5, 0., 3.68]);
    g.play("", 1);
    assert_eq!(g.get("city.bolt"), 1);
    assert!(g.objects["city-mark"][1] < -100.);
    assert_eq!(g.get("city.endz"), 3680);
    assert!(g.get("city.endx") < 21500);
}

#[test]
fn doubling_back_onto_the_copy_cancels_the_point_blank_shot() {
    let mut g = corner_cast();
    g.play("", 24);
    g.play("city_down", 30);
    assert_eq!(g.objects["city-echo-1"], [20.62, 0., 2.24]);
    assert_eq!(g.objects["walker"], g.objects["city-echo-1"]);
    assert_eq!(g.get("city.bolt"), 0);
    assert!(g.objects["city-mark"][1] < -100.);
    g.play("city_up", 30);
    g.play("", 18);
    assert_eq!(g.get("player.hp"), 100);
    assert_eq!(g.get("city.wind"), 66);
}

fn dodged_twice(second: &'static str) -> Game<'static> {
    let mut g = street();
    for (key, value) in [
        ("city.x", 11000), ("city.z", 0), ("city.bx", 6000),
        ("city.bull", 0), ("city.delay", 0),
    ] {
        g.set(key, value);
    }
    // Run across the horns first as they point east, then south.
    for dodge in ["city_down", second] {
        g.play("", 1);
        assert_eq!(g.get("city.bull"), 1);
        assert_eq!(g.get("city.delay"), 90);
        assert_eq!(g.get("city.goalx"), g.get("city.x"));
        assert_eq!(g.get("city.goalz"), g.get("city.z"));
        g.play(dodge, 25);
        for _ in 0..110 {
            g.play("", 1);
            if g.get("city.bull") == 3 {
                break;
            }
        }
        assert_eq!(g.get("city.delay"), 150);
        g.play("", 150);
        assert_eq!(g.get("city.bull"), 0);
    }
    g
}

#[test]
fn repeated_sidestep_changes_the_next_warning_but_never_steers_a_rush() {
    let mut alternate = dodged_twice("page_right");
    alternate.play("", 1);
    assert_eq!(alternate.get("city.goalz"), 2000);

    let mut habitual = dodged_twice("page_left");
    habitual.play("", 1);
    let locked = habitual.get("city.goalz");
    assert!(locked < 1200);
    habitual.play("city_down", 25);
    habitual.play("", 70);
    assert_eq!(habitual.get("city.bull"), 2);
    assert_eq!(habitual.get("city.goalz"), locked);
    habitual.play("", 18);
    assert_eq!(habitual.get("city.deaths"), 0);

    let mut repeat = dodged_twice("page_left");
    repeat.play("", 1);
    repeat.play("city_up", 25);
    repeat.play("", 84);
    assert_eq!(repeat.get("city.deaths"), 1);

    let mut bait = dodged_twice("page_left");
    bait.play("cast", 1);
    assert_eq!(bait.get("city.goalz"), 2000);
    bait.play("", 88);
    bait.set("ignis.equipped", 1);
    bait.cursor = Some([0, -2000]);
    bait.play("cast", 1);
    assert_eq!(bait.get("city.redirect"), 1);
    assert_eq!(bait.get("city.goalz"), -120);
    assert_eq!(bait.get("city.delay"), 1);
}


#[test]
fn after_hitting_the_fountain_the_bull_turns_to_an_open_flank_or_fresh_sound() {
    for bait in [false, true] {
        let mut g = street();
        for (key, value) in [
            ("city.bx", -3900), ("city.bz", 0), ("city.dirx", 1000),
            ("city.x", -7500), ("city.z", -3000),
            ("city.bull", 2), ("city.goalx", 8000), ("city.goalz", 4000),
        ] {
            g.set(key, value);
        }
        g.play("", 1);
        assert_eq!(g.get("city.bull"), 3);
        g.play("", 55);
        assert!(g.get("city.dirz") > 900);
        if bait {
            g.play("cast", 1);
        } else {
            g.play("", 1);
        }
        g.play("city_down", 50);
        assert_eq!(g.get("city.bull"), 3);
        assert_eq!(g.get("city.bx"), -3900);
        assert_eq!(g.get("city.delay"), 44);
        assert_eq!(g.get("city.dirz") < 0, bait);
    }
}


#[test]
fn disappearing_behind_terra_breaks_an_uncommitted_arcade_warning() {
    let mut g = street();
    g.set("city.x", 25340);
    g.set("city.z", -3600);
    g.play("", 35);
    assert_eq!(g.get("city.wind"), 32);
    g.set("mountain.attack", 1);
    g.cursor = Some([260, 2520]);
    g.play("cast", 1);
    assert_eq!(g.get("city.cover"), 2);
    assert_eq!(g.get("city.wind"), 0);
    g.play("", 26);
    g.play("cast", 1);
    g.play("", 1);
    assert!(g.get("city.wind") >= 65);
    assert_eq!(g.get("city.bolt"), 0);
}


#[test]
fn bull_steps_into_the_announced_lane_but_a_crossfire_drives_it_back() {
    let mut g = street();
    for (key, value) in [
        ("city.x", 11000), ("city.z", 0), ("city.bx", 6000),
        ("city.bull", 0), ("city.delay", 0),
    ] {
        g.set(key, value);
    }
    g.play("", 1);
    g.play("city_down", 50);
    let planted = g.get("city.bx");
    assert!((7300..8100).contains(&planted));
    assert_eq!((g.get("city.bz"), g.get("city.goalz")), (0, 0));
    g.play("", 40);
    assert_eq!(g.get("city.bx"), planted);
    assert_eq!(g.get("city.bull"), 2);
    g.set("city.bolt", 1);
    g.set("city.shotx", planted);
    g.set("city.endx", 11000);
    g.play("", 36);
    assert_eq!(g.get("city.bull"), 3);
    assert!(g.get("city.bx") < planted - 1000);
    assert!(g.get("city.delay") > 150);
    assert_eq!(g.get("city.deaths"), 0);
}

#[test]
fn an_arcade_pursuer_plants_its_feet_and_chroma_buys_a_crossing() {
    for interrupt in [false, true] {
        let mut g = street();
        g.set("city.x", 19800);
        g.play("", 35);
        let foot = g.objects["city-echo-1"][0];
        assert!((23.0..24.0).contains(&foot));
        if interrupt {
            g.cursor = Some([((foot - 19.8) * 1000.) as i32, 0]);
            g.play("cast", 1);
            g.play("", 12);
            assert_eq!(g.get("city.hit1"), 1);
            assert_eq!(g.get("city.wind"), 0);
            assert_eq!(g.get("city.echo"), 0);
            g.play("", 50);
            assert!(g.objects["city-echo-1"][0] > foot + 1.);
            assert_eq!(g.get("city.bolt"), 0);
            assert_eq!(g.get("player.hp"), 100);
        } else {
            g.play("", 14);
            let lock = g.objects["city-echo-1"];
            g.play("", 18);
            assert_eq!(g.objects["city-echo-1"], lock);
            assert_eq!(g.objects["city-bolt"][0], lock[0]);
            g.play("", 30);
            assert_eq!(g.get("player.hp"), 85);
        }
    }
}


#[test]
fn specula_finds_the_forward_foot_even_when_the_arcade_is_farther_away() {
    let mut g = street();
    g.set("city.x", 19800);
    g.set("specula.equipped", 1);
    g.cursor = Some([4000, 0]);
    g.play("", 49);
    let planted = g.objects["city-echo-1"];
    assert!(planted[0] < 23.);
    g.play("defend", 36);
    assert_eq!(g.get("city.bolt"), 2);
    assert_eq!(g.get("city.endx"), (planted[0] * 1000.).round() as i32);
    g.play("defend", 20);
    assert_eq!(g.get("city.echo"), 2);
    assert_eq!(g.get("player.hp"), 100);
}


#[test]
fn aiming_through_a_roof_or_sprinting_is_quiet_until_a_blocked_cast() {
    let mut g = street();
    g.set("city.x", 0);
    g.set("city.z", 17000);
    g.cursor = Some([0, -10400]);
    g.play("", 1);
    assert_eq!(g.get("city.cast_hint"), 0);
    g.set("ignis.equipped", 1);
    g.play("cast", 1);
    assert_eq!(g.get("city.cast_hint"), 4);
    g.play("", 20);
    assert_eq!(g.get("city.cast_hint"), 4);
    g.play("", 20);
    assert_eq!(g.get("city.cast_hint"), 0);
    g.cursor = Some([3100,0]);
    g.play("sprint", 10);
    assert_eq!(g.get("city.cast_hint"), 0);
    g.play("sprint cast", 1);
    assert_eq!(g.get("city.cast_hint"), 1);
    g.play("sprint", 5);
    assert_eq!(g.get("city.cast_hint"), 1);
    g.play("", 1);
    assert_eq!(g.get("city.cast_hint"), 0);
}

fn patrol(x: i32, z: i32, px: i32, pz: i32) -> Game<'static> {
    let mut g = street();
    for (key, value) in [
        ("city.bx", x), ("city.bz", z), ("city.dirx", 1000),
        ("city.x", px), ("city.z", pz), ("city.bull", 0), ("city.delay", 0),
    ] {
        g.set(key, value);
    }
    g
}

#[test]
fn bull_sees_forward_but_only_close_up_behind_and_never_through_cover() {
    for (x, expected) in [(15000, 1), (5000, 0), (8000, 1)] {
        let mut g = patrol(10000, 0, x, 0);
        g.play("", 1);
        assert_eq!(g.get("city.bull"), expected, "player x={x}");
        assert_eq!(g.get("city.tracking"), expected);
        assert_eq!(g.get("city.deaths"), 0);
    }
    let mut g = patrol(25600, -2600, 25600, 100);
    g.set("city.dirx", 0);
    g.set("city.dirz", 1000);
    g.set("city.cover", 2);
    g.play("", 1);
    assert_eq!(g.get("city.tracking"), 0);
    assert_eq!(g.get("city.bull"), 0);
}

#[test]
fn pursuit_memory_extends_sight_but_cannot_lock_or_gore_through_cover() {
    let mut g = patrol(6000, 0, 14500, 0);
    g.play("", 1);
    assert_eq!(g.get("city.bull"), 0);
    let mut g = patrol(6000, 0, 11000, 0);
    g.play("", 1);
    g.set("city.x", 14500);
    g.play("", 2);
    assert_eq!(g.get("city.tracking"), 1);
    assert_eq!(g.get("city.lost"), 0);
    assert_eq!(g.get("city.goalx"), 11000);
    g.set("city.bull", 3);
    g.set("city.delay", 150);
    g.set("city.x", -3600);
    g.play("", 53);
    assert_eq!(g.get("city.lost"), 53);
    g.play("", 1);
    assert_eq!(g.get("city.tracking"), 0);
    assert_eq!(g.get("city.deaths"), 0);
}

#[test]
fn a_cast_behind_stone_leaves_a_fixed_sound_and_a_distant_one_is_inaudible() {
    let mut g = patrol(-6000, 0, 6000, 0);
    g.cursor = Some([2000, 0]);
    g.play("cast", 1);
    assert!(g.get("city.search") > 0);
    assert_eq!(g.get("city.bull"), 0);
    assert_eq!(g.get("city.tracking"), 0);
    g.play("page_right", 8);
    assert!(g.get("city.x") > 6000);
    assert_eq!(g.get("city.goalx"), 6000);
    assert_eq!(g.get("city.bull"), 0);
    let mut far = patrol(-13000, 0, 13000, 0);
    far.cursor = Some([2000, 0]);
    far.play("cast", 1);
    assert_eq!(far.get("city.flight"), 12);
    assert_eq!(far.get("city.search"), 0);
    assert_eq!(far.get("city.bull"), 0);
    let mut bell = patrol(-17000, 0, 13000, 0);
    bell.cursor = Some([-4000, 0]);
    bell.set("ignis.equipped", 1);
    bell.play("cast", 1);
    assert_eq!(bell.get("city.redirect"), 1);
    assert_eq!(bell.get("city.goalx"), 9000);
    assert_eq!(bell.get("city.delay"), 90);
}

#[test]
fn ringing_the_sign_across_the_fountain_routes_before_committing() {
    for (x, z) in [(-17000, 0), (-3850, 0), (-24600, -6800), (5500, 8600)] {
        let mut g = patrol(x, z, 13000, 0);
        g.cursor = Some([-4000, 0]);
        g.set("ignis.equipped", 1);
        g.play("cast", 1);
        assert_eq!(g.get("city.redirect"), 1);
        let mut windup = 0;
        for _ in 0..660 {
            if g.get("city.bull") == 1 {
                windup += 1;
            }
            if g.get("city.bellows") > 0 { break; }
            g.play("", 1);
        }
        assert_eq!(g.get("city.bellows"), 240, "failed to reach the sign from {x} {z}");
        assert_eq!(windup, 90);
        assert_eq!(g.get("city.deaths"), 0);
    }
}

#[test]
fn a_dodged_charge_keeps_the_last_visible_stride_for_reacquisition() {
    let mut g = patrol(6000, 0, 11000, 0);
    g.play("", 1);
    g.play("city_down", 25);
    g.play("page_right", 110);
    for _ in 0..70 {
        if g.get("city.bull") == 3 { break; }
        g.play("", 1);
    }
    assert_eq!(g.get("city.bull"), 3);
    let x = g.get("city.bx");
    g.play("page_right", 50);
    g.play("", g.get("city.delay"));
    assert_eq!(g.get("city.bull"), 0);
    g.play("", 3);
    assert!(g.get("city.bx") > x || g.get("city.bull") == 1, "lost the running player");
    assert!(g.get("city.goalx") > x && g.get("city.goalx") < g.get("city.x"));
}
