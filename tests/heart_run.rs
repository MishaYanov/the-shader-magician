//! rustc --edition 2024 --test tests/heart_run.rs
extern crate self as engine_script_sdk;
use std::collections::BTreeMap;
#[path = "../gameplay/areas/heart-of-creation/duet_score.rs"]
mod duet_score;
#[path = "../gameplay/areas/heart-of-creation/fragment_score.rs"]
mod fragment_score;
#[path = "../gameplay/areas/heart-of-creation/heart.rs"]
mod heart;
#[path = "../gameplay/areas/heart-of-creation/painting.rs"]
mod painting;
#[path = "../gameplay/areas/heart-of-creation/run.rs"]
mod run;

// The chapter only uses the campaign palette and the Atlas entry point.
const PALETTE: [[f32; 4]; 3] = [
    [1.0, 0.62, 0.035, 1.0],
    [0.04, 0.25, 1.0, 1.0],
    [1.0, 0.045, 0.04, 1.0],
];
mod passage {
    pub fn atlas(_: &mut super::Game<'_>) -> bool {
        false
    }
}

#[derive(Default)]
pub struct Game<'a> {
    hz: u32,
    values: BTreeMap<String, i32>,
    positions: BTreeMap<String, [f32; 3]>,
    saved: BTreeMap<String, i32>,
    buttons: &'a [&'a str],
    prior: &'a [&'a str],
}
impl Game<'_> {
    fn get(&self, k: &str) -> i32 {
        self.values.get(k).copied().unwrap_or_default()
    }
    fn set(&mut self, k: &str, v: i32) {
        self.values.insert(k.into(), v);
    }
    fn position(&mut self, k: &str, p: [f32; 3]) {
        self.positions.insert(k.into(), p);
    }
    fn local_position(&self, k: &str) -> Option<[f32; 3]> {
        self.positions.get(k).copied()
    }
    fn save(&mut self) {
        self.saved.clone_from(&self.values);
    }
    fn step_seconds(&self) -> f32 {
        1. / if self.hz == 0 { 60. } else { self.hz as f32 }
    }
    fn pressed(&self, k: &str) -> bool {
        self.buttons.contains(&k) && !self.prior.contains(&k)
    }
    fn held(&self, k: &str) -> bool {
        self.buttons.contains(&k)
    }
    fn tick(&mut self, buttons: &'static [&'static str]) {
        self.prior = self.buttons;
        self.buttons = buttons;
        heart::step(self).unwrap();
    }
    fn advance(&mut self, ms: i32) {
        let phase = self.get("heart.phase");
        while self.get("heart.phase") == phase && self.get("heart.ms") < ms {
            let before = self.get("heart.ms");
            self.tick(&[]);
            assert!(
                self.get("heart.ms") > before,
                "unexpected retry at {before} ms"
            );
        }
        assert_eq!(self.get("heart.phase"), phase);
    }
}
fn stairs() -> Game<'static> {
    let mut g = Game::default();
    g.set("player.hp", 100);
    heart::enter(&mut g).unwrap();
    g.tick(&["interact"]);
    g
}
#[test]
fn a_second_lane_press_waits_for_contact_and_never_skips_a_lane() {
    let mut g = stairs();
    g.tick(&["page_left"]);
    g.advance(266);
    g.tick(&["page_right"]);
    assert_eq!(g.get("heart.lane"), 0);
    assert_eq!(g.get("heart.queue"), 1);
    g.advance(350);
    assert_eq!(g.get("heart.lane"), 0);
    g.tick(&[]);
    assert_eq!(g.get("heart.lane"), 1);
    assert_eq!(g.get("heart.from"), 0);
    assert_eq!(g.get("heart.hop"), 350);
    assert_eq!(g.get("heart.queue"), 0);
    // An early press held through contact must never turn into a third hop.
    for _ in 0..25 {
        g.tick(&["page_right"]);
    }
    assert_eq!((g.get("heart.lane"), g.get("heart.hop")), (1, 0));
}

#[test]
fn duet_queues_one_pose_until_the_last_move_has_finished() {
    let mut g = stairs();
    run::mirror(&mut g);
    g.tick(&["jump"]);
    g.advance(833);
    g.tick(&["crouch"]);
    assert!(g.get("heart.jump") > 0);
    assert_eq!(g.get("heart.slide"), 0);
    assert_eq!(g.get("heart.queue"), -1);
    for _ in 0..4 {
        g.tick(&["crouch"]);
    }
    assert_eq!(g.get("heart.jump"), 0);
    assert_eq!(g.get("heart.slide"), 900);
    assert_eq!(g.get("heart.queue"), 0);
    for _ in 0..55 {
        g.tick(&["crouch"]);
    }
    assert_eq!(g.get("heart.slide"), 0);
}

#[test]
fn a_queued_pose_neither_clears_the_current_arch_nor_survives_a_retry() {
    let mut g = stairs();
    run::mirror(&mut g);
    clear(&mut g, 3000, true);
    g.advance(5150);
    g.tick(&["jump"]);
    g.advance(5966);
    g.tick(&["crouch"]);
    assert_eq!(g.get("heart.queue"), -1);
    g.tick(&[]);
    assert_eq!(g.get("heart.ms"), 4500);
    assert_eq!(g.get("heart.queue"), 0);
    g.tick(&[]);
    assert_eq!(g.get("heart.slide"), 0);
}

#[test]
fn a_fragment_releases_its_spell_without_filling_the_camera_with_its_robe() {
    let mut g = stairs();
    g.advance(1000);
    let center = "heart-echo-0";
    let launch = g.positions[center];
    assert!((launch[2] + 69.).abs() < 0.1 && launch[1] > 21.);
    g.advance(2983);
    let fragment = g.positions[center];
    let eye = g.positions["walker"];
    assert!(eye[2] - fragment[2] > 3., "the caster must leave the landing visible");
    assert_eq!(g.get("player.hp"), 100);
    g.tick(&[]);
    assert_eq!(g.get("player.hp"), 85);
    g.tick(&[]);
    assert!(g.positions[center][1] < -50.);
}

#[test]
fn ignis_records_only_the_fragment_it_hit_for_the_length_of_the_shot() {
    let mut g = stairs();
    g.advance(2000);
    g.tick(&["cast"]);
    // One-based row/lane bit in the existing kills mask, zero means a miss.
    assert_eq!(g.get("heart.fracture"), 2);
    g.advance(2320);
    assert_eq!(g.get("heart.fracture"), 0);
    g.advance(2500);
    g.tick(&["cast"]);
    assert_eq!(g.get("heart.fracture"), 0);
    g.advance(3100);
    assert_eq!(g.get("player.hp"), 100);
}

#[test]
fn narrow_earth_and_air_casts_can_be_grazed_but_a_ward_or_fire_fills_its_lane() {
    // Begin the same sidestep just before each contact. The player's body
    // still lies just within the targeted lane, moving toward safe ground.
    for (contact, from, to, hp) in [
        (9_000, 0, 1, 85), (11_000, 1, 0, 100),
        (18_000, 0, 1, 100), (22_000, 0, 1, 85)
    ] {
        let mut g = stairs();
        g.set("heart.ms", contact - 16);
        g.set("heart.lead", from + 1);
        g.set("heart.from", from);
        g.set("heart.lane", to);
        g.set("heart.hop", 215);
        g.tick(&[]);
        assert_eq!(g.get("player.hp"), hp, "contact {contact}");
    }
}

#[test]
fn the_ignis_shot_meets_the_fragment_even_high_above_the_steps() {
    let mut g = stairs();
    g.advance(1450);
    let caster = g.positions["heart-echo-0"];
    g.tick(&["cast"]);
    g.advance(1550);
    assert!(!run::alive(&g, 0, 1));
    assert!(g.positions["heart-echo-0"][1] > 0., "hold the shattered silhouette until impact");
    g.advance(1633);
    let hit = g.positions["heart-fire"];
    assert!((hit[2] - caster[2]).abs() < 1.7);
    assert!((hit[1] - caster[1]).abs() < 1.);
    assert!((g.positions["heart-echo-0"][2] - hit[2]).abs() < 0.2);
    g.advance(1700);
    assert!(g.positions["heart-echo-0"][1] < -50.);
    assert!(g.positions["heart-fire"][1] < -50.);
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
    for _ in 0..120 {
        g.tick(&["city_up"]);
    }
    assert_eq!(g.get("heart.phase"), 3);
    assert_eq!(g.get("heart.ms"), 0);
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
fn the_fireball_keeps_its_cast_lane_across_a_later_leap() {
    let mut g = stairs();
    g.advance(2000);
    g.tick(&["cast"]);
    g.tick(&["page_left"]);
    assert_eq!(g.get("heart.lane"), 0);
    assert_eq!(g.get("heart.firelane"), 1);
    // The target banks inside the original lane. The bolt must keep
    // following that fragment, exactly as if no leap had been pressed.
    let mut steady = stairs();
    steady.advance(2000);
    steady.tick(&["cast"]);
    steady.tick(&[]);
    assert_eq!(g.positions["heart-fire"][0], steady.positions["heart-fire"][0]);
    assert!(g.positions["heart-fire"][0].abs() < 0.01);
    assert!(!run::alive(&g, 0, 1));
}

#[test]
fn a_pair_assigns_roles_on_release_and_never_retargets_a_hop() {
    for lane in [0, 1] {
        let mut g = stairs();
        g.set("heart.ms", 13984);
        g.set("heart.lane", lane);
        g.tick(&[]);
        assert_eq!(g.get("heart.lead"), lane + 1);
        let other = 1 - lane;
        g.tick(if lane == 0 { &["page_right"] } else { &["page_left"] });
        g.advance(15000);
        assert_eq!(g.get("heart.lead"), lane + 1);
        let lead = g.positions[&format!("heart-echo-{}", 3 + lane)];
        let high = g.positions[&format!("heart-echo-{}", 3 + other)];
        assert!(lead[2] > high[2] + 2. && lead[1] < high[1]);
        g.advance(16000);
        assert_eq!(g.get("player.hp"), 85);
    }
}

#[test]
fn a_graze_needs_an_open_lane_and_two_live_attackers_close_the_seam() {
    for (lead, open, hp) in [(0, true, 100), (1, true, 85), (0, false, 85)] {
        let mut g = stairs();
        g.set("heart.ms", 15984);
        g.set("heart.lead", lead + 1);
        g.set("heart.from", 1);
        g.set("heart.lane", if open { 2 } else { 0 });
        g.set("heart.hop", 215);
        g.tick(&[]);
        assert_eq!(g.get("player.hp"), hp);
    }
}

#[test]
fn pressing_on_the_lip_is_too_late_to_gain_clearance() {
    for at in [3000, 6000] {
        let mut g = stairs();
        run::mirror(&mut g);
        g.set("heart.ms", at - 16);
        g.tick(if at == 3000 { &["jump"] } else { &["crouch"] });
        assert_eq!(g.get("heart.ms"), at - 1500);
        assert_eq!(g.get("heart.stumble"), 550);
    }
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

#[test]
fn a_lane_leap_clears_the_missing_step_only_while_the_boots_are_up() {
    for hz in [30, 60] {
        for (before, clears) in [(400, false), (240, true), (200, true), (100, true)] {
            let mut g = stairs();
            g.hz = hz;
            g.set("heart.lane", 0);
            g.advance(7000 - before);
            g.tick(&["page_right"]);
            while g.get("heart.phase") == 1 && g.get("heart.ms") < 7000 {
                g.tick(&[]);
            }
            assert_eq!(g.get("heart.phase") == 1, clears, "{hz} Hz, {before} ms");
        }
    }
}

#[test]
fn crossings_belong_only_to_the_lower_runner() {
    let mut g = stairs();
    run::mirror(&mut g);
    g.advance(833);
    assert!(g.positions["heart-gap-0"][1] < 0.);
    g.advance(850);
    let ahead = g.positions["heart-gap-0"][0] - g.positions["heart-null"][0];
    assert!((ahead - 12.04).abs() < 0.001);
    clear(&mut g, 3000, true);
    g.advance(3500);
    assert_eq!(g.get("heart.land"), 0);
    g.tick(&[]);
    assert_eq!(g.get("heart.jump"), 0);
    assert_eq!(g.get("heart.land"), 210);
    g.advance(3800);
    assert_eq!(g.get("heart.land"), 0);
    let behind = g.positions["heart-null"][0] - g.positions["heart-gap-0"][0];
    assert!((behind - 4.48).abs() < 0.001);
    g.tick(&[]);
    assert!(g.positions["heart-gap-0"][1] < 0.);
    clear(&mut g, 6000, false);
    assert_eq!(g.get("heart.shader"), 1);
    let a = g.positions["heart-null"];
    let b = g.positions["heart-original"];
    assert!(a[0] < 198. && b[0] > 200.);
    assert_eq!(g.positions["heart-arch-0"], [a[0], 0.17, 1.5]);
    assert!(g.positions["heart-arch-1"][1] < 0.);
    assert_eq!(g.get("heart.lower"), -1);
    assert_eq!(g.get("heart.upper"), 0);
}

// Lower obstacles, handoff time and the original's spell at that instant.
const DUET: [(&[(i32, bool)], i32, i32); 3] = [
    (&[(3000, true), (6000, false), (10000, true), (13000, false)], 17000, 3),
    (&[(24500, false), (28500, true)], 34000, 7),
    (&[(39000, true), (42000, false)], 46000, 0),
];

fn clear(g: &mut Game<'_>, at: i32, jump: bool) {
    g.advance(at - 400);
    g.tick(if jump { &["jump"] } else { &["crouch"] });
    g.advance(at);
    let lower = run::pose(g, false);
    assert_eq!((lower.0 > 1., lower.1), (jump, !jump));
    assert_eq!(run::pose(g, true), (0., false));
    let key = if jump { "gap" } else { "arch" };
    let obstacle = g.positions[&format!("heart-{key}-0")];
    assert_eq!(obstacle[0], g.positions["heart-null"][0]);
    assert_eq!(obstacle[2], g.positions["heart-null"][2]);
    assert!(g.positions["heart-arch-1"][1] < 0.);
    assert!(g.positions["heart-gap-1"][1] < 0.);
}

#[test]
fn three_exchanges_finish_in_48_seconds_and_ignite_the_grove() {
    let mut g = stairs();
    run::mirror(&mut g);
    for (i, (obstacles, start, spell)) in DUET.into_iter().enumerate() {
        if i == 1 {
            // The first accepted cast lets the original lift the prism and
            // return a path which carries us without another button.
            g.advance(18983);
            assert_eq!(g.get("heart.bridge"), 0);
            g.advance(19000);
            assert_eq!(g.get("heart.shader"), 6);
            assert_eq!(g.get("heart.bridge"), 1);
            g.advance(21000);
            assert_eq!(g.get("heart.bridge"), 2);
            g.advance(22000);
            assert_eq!(g.get("heart.lower"), 0);
            assert!(g.positions["heart-bridge"][1] > -1.);
            g.advance(23500);
            assert_eq!(g.get("heart.shader"), 5);
            assert!(g.get("heart.upper") > 0);
        }
        for &(at, jump) in obstacles {
            clear(&mut g, at, jump);
        }
        if i == 1 {
            g.advance(30000);
            assert_eq!(g.get("heart.shader"), 4);
        }
        g.advance(start - 1400);
        g.tick(if i == 1 { &["city_down"] } else { &["city_up"] });
        g.advance(start);
        assert_eq!(g.get("heart.shader"), spell);
        assert_eq!(g.get("heart.beat"), i as i32 + 1);
        if i == 2 {
            let a = g.positions["heart-null"];
            let b = g.positions["heart-original"];
            assert!((a[1] - b[1]).abs() < 0.001);
            assert!((b[0] - a[0] - 1.12).abs() < 0.001);
        }
        let travel = g.get("heart.travel");
        g.advance(start + 483);
        g.tick(if i == 0 { &["defend"] } else { &["cast"] });
        assert_eq!(g.get("heart.beat"), 0);
        assert_eq!(g.get("heart.done"), i as i32 + 1);
        assert_eq!(g.get("heart.cast"), 350);
        assert_eq!(g.get("heart.success"), 1100);
        assert_eq!(g.get("heart.erased"), [0, 1, 3][i]);
        if i < 2 {
            let (target, protected) = [
                ("heart-clamp", "heart-prism"),
                ("heart-barrier", "heart-fire"),
            ][i];
            g.advance(start + 833);
            assert!(g.positions[target][1] > 0.);
            let before_release = g.positions[protected][1];
            g.advance(start + 850);
            assert!((g.positions[protected][1] - before_release).abs() < 0.06);
            assert!(g.positions[target][1] < 0.);
            assert!(g.positions[protected][1] > 0.);
            assert_eq!(g.get("heart.erased"), [1, 3][i]);
        }
        g.advance(start + 1500);
        assert_eq!(g.get("heart.travel") - travel, 375);
    }
    g.advance(47983);
    assert_eq!(g.get("time_restored"), 0);
    assert!(!g.saved.contains_key("ending.mask"));
    g.tick(&[]);
    assert_eq!(g.get("heart.ms"), 48000);
    assert_eq!(g.get("heart.travel"), 44625);
    assert_eq!(g.get("heart.phase"), 4);
    assert_eq!(g.saved["ending.mask"], 0);
    assert_eq!(g.saved["time_restored"], 1);
    assert_eq!(g.saved["aeternum_unlocked"], 1);
}

#[test]
fn last_valid_tick_still_seats_the_prism_and_meets_the_other_hand() {
    for hz in [30, 60] {
        let mut g = stairs();
        g.hz = hz;
        g.set("deer.dead", 1);
        run::mirror(&mut g);
        for (i, (obstacles, start, _)) in DUET.into_iter().enumerate() {
            for &(at, jump) in obstacles {
                clear(&mut g, at, jump);
            }
            if i == 2 {
                g.advance(45800);
                g.tick(&["jump"]);
                g.advance(46000);
                assert_eq!(g.get("heart.lower"), 0);
                g.tick(&["crouch"]);
                assert_eq!(g.get("heart.lower"), 0);
            }
            // A choice and a stroke may also land on the same late sample.
            g.advance(start + if hz == 30 { 1433 } else { 1466 });
            g.tick(match i {
                0 => &["city_up", "defend"],
                1 => &["city_down", "cast"],
                _ => &["city_up", "cast"],
            });
            assert_eq!(g.get("heart.done"), i as i32 + 1);
            if i == 0 {
                g.advance(19000);
                assert_eq!(g.get("heart.bridge"), 1);
                assert!((g.positions["heart-prism"][1] - 2.75).abs() < 0.001);
            }
        }
        g.advance(if hz == 30 { 47966 } else { 47983 });
        g.tick(&[]);
        assert_eq!(g.get("heart.phase"), 4);
        assert_eq!(g.get("heart.travel"), 44625);
        assert_eq!(g.saved["ending.mask"], 1);
    }
}

#[test]
fn every_retry_keeps_progress_and_repeats_only_the_missed_action() {
    let mut g = stairs();
    g.set("horse.dead", 1);
    run::mirror(&mut g);
    let mut previous = 0;
    for (i, (obstacles, start, _)) in DUET.into_iter().enumerate() {
        for &(at, jump) in obstacles {
            if !jump {
                g.advance(at - 400);
                g.tick(&["jump"]);
                g.advance(at - 17);
                let travel = g.get("heart.travel");
                g.tick(&[]);
                assert_eq!(g.get("heart.stumble"), 550);
                assert_eq!(g.get("heart.land"), 0);
                g.tick(&[]);
                assert_eq!(g.get("heart.land"), 0);
                assert!(g.get("heart.travel") > travel);
                assert!((previous..at).contains(&g.get("heart.ms")));
                assert_eq!(g.get("heart.done"), i as i32);
            }
            clear(&mut g, at, jump);
            previous = at + 801;
        }

        // Holding an early click through the entire window cannot solve it.
        g.advance(start - 100);
        for _ in 0..95 {
            g.tick(&["cast"]);
        }
        assert_eq!(g.get("heart.beat"), i as i32 + 1);
        assert_eq!(g.get("heart.done"), i as i32);
        assert_eq!(g.get("heart.success"), 0);
        let travel = g.get("heart.travel");
        g.tick(&["cast"]);
        if i == 2 {
            // He keeps offering an empty hand. Holding the attack button
            // indefinitely never takes it, nor does it pull them apart.
            for _ in 0..300 {
                g.tick(&["cast"]);
                assert_eq!(g.get("heart.beat"), 3);
                assert_eq!(g.get("heart.done"), 2);
                assert_eq!(g.get("heart.miss"), 0);
                assert_eq!(g.get("heart.phase"), 3);
                assert_eq!(g.get("time_restored"), 0);
                assert!(!g.saved.contains_key("ending.mask"));
                let rise = g.positions["heart-null"][1] - g.positions["heart-original"][1];
                assert!(rise.abs() < 0.001);
            }
            assert!(g.get("heart.travel") >= travel + 1250);
            g.tick(&[]);
            g.tick(&["city_up", "cast"]);
            assert_eq!(g.get("heart.done"), 3);
            break;
        }
        assert_eq!(g.get("heart.miss"), i as i32 + 1);
        assert_eq!(g.get("heart.beat"), 0);
        assert_eq!(g.get("heart.done"), i as i32);
        assert!(g.get("heart.travel") > travel);
        assert!((previous..start).contains(&g.get("heart.ms")));
        assert_eq!(g.get("heart.ms"), start - 1500);
        assert_eq!(g.get("heart.erased"), [0, 1, 3][i]);
        assert_eq!(g.get("heart.bridge"), [0, 2, 2][i]);
        assert!(!g.saved.contains_key("ending.mask"));
        g.tick(if i == 0 { &["city_up"] } else { &["city_down"] });
        g.advance(start - 17);
        g.tick(if i == 0 { &["defend"] } else { &["cast"] });
        assert_eq!(g.get("heart.miss"), 0);
        assert_eq!(g.get("heart.done"), i as i32 + 1);
        if i < 2 {
            g.tick(&[]);
            g.tick(&["cast"]);
            assert_eq!(g.get("heart.done"), i as i32 + 1);
        }
        previous = start + 1500;
    }
    g.advance(47983);
    g.tick(&[]);
    assert_eq!(g.get("heart.phase"), 4);
    assert_eq!(g.saved["ending.mask"], 2);
    assert_eq!(g.saved["time_restored"], 1);
    g.tick(&["skip_intro"]);
    assert_eq!(g.get("heart.phase"), 6);
    g.tick(&["defend"]);
    g.tick(&["cast"]);
    assert_eq!(g.saved["flower.rgb"], 0x19b256);
    assert_eq!(g.saved["journey.complete"], 1);
    assert_eq!(g.saved["ending.mask"], 2);
}

#[test]
fn erasing_the_spell_costs_a_turn_and_the_original_rebuilds_it_in_motion() {
    for hz in [30, 60] {
        let mut g = stairs();
        g.hz = hz;
        run::mirror(&mut g);
        for (i, (obstacles, start, _)) in DUET.into_iter().take(2).enumerate() {
            for &(at, jump) in obstacles {
                clear(&mut g, at, jump);
            }
            let (spell, block) = [("heart-prism", "heart-clamp"), ("heart-fire", "heart-barrier")][i];
            g.advance(start + 1400);
            let travel = g.get("heart.travel");
            // An unsteered first click and a deliberately misdirected second one.
            g.tick(if i == 0 { &["city_up", "cast"] } else { &["city_down", "defend"] });
            assert_eq!(g.get("heart.done"), i as i32);
            assert!(g.positions[spell][1] > 0.);
            assert_eq!(g.get("heart.beat"), 0);
            for frame in 0..hz / 2 {
                g.tick(if frame % 2 == 0 { &["page_left", "cast"] } else { &[] });
                assert!(g.positions[block][1] > 0.);
                assert_eq!(g.get("heart.done"), i as i32);
                assert_eq!(g.get("heart.success"), 0);
                assert_eq!(g.get("heart.erased"), i as i32);
                assert_eq!(g.get("heart.bridge"), 2 * i as i32);
            }
            assert!(g.get("heart.ms") < start);
            assert_eq!(g.get("heart.miss"), i as i32 + 1);
            assert!(g.get("heart.travel") > travel);
            assert!(g.positions[spell][1] < 0.);
            g.advance(start - 300);
            assert!(g.positions[spell][1] > 0.);
            assert_eq!(g.get("player.hp"), 100);
            assert!(!g.saved.contains_key("ending.mask"));
            g.tick(if i == 0 { &["city_up"] } else { &["city_down"] });
            g.advance(start);
            g.tick(if i == 0 { &["defend"] } else { &["cast"] });
            g.advance(start + 500);
            assert!(g.positions[spell][1] > 0.);
            assert!(g.positions[block][1] < 0.);
            assert_eq!(g.get("heart.done"), i as i32 + 1);
        }
    }
}

#[test]
fn final_spreads_wrap_in_both_directions_without_repainting() {
    for lost in [0, 2] {
        let mut g = Game::default();
        g.set("time_restored", 1);
        g.set("ending.mask", lost);
        g.tick(&["defend"]);
        g.tick(&["cast"]);
        let saved = g.saved.clone();
        assert_eq!(saved["flower.rgb"], 0x19b256);
        g.tick(&["skip_intro", "page_left"]);
        g.tick(&["page_left"]);
        assert_eq!(g.get("heart.phase"), 8);
        assert_eq!(g.get("painting.page"), 0);
        for (key, expected) in [
            ("page_left", 2), ("page_right", 0), ("page_right", 1), ("page_right", 2),
        ] {
            g.tick(&[]);
            for _ in 0..5 {
                g.tick(if key == "page_left" { &["page_left"] } else { &["page_right"] });
                assert_eq!(g.get("painting.page"), expected);
                assert_eq!(g.get("heart.phase"), 8);
            }
        }
        g.tick(&[]);
        g.tick(&["page_left", "page_right", "journal", "cast"]);
        assert_eq!(g.get("painting.page"), 2);
        g.tick(&[]);
        g.tick(&["interact", "page_right"]);
        g.tick(&["page_left"]);
        assert_eq!(g.get("heart.phase"), 9);
        assert_eq!(g.get("painting.page"), 2);
        assert_eq!(g.get("fps.page"), 0);
        assert_eq!(g.get("ending.mask"), lost);
        assert_eq!(g.get("flower.rgb"), saved["flower.rgb"]);
        assert_eq!(g.saved, saved);
    }
}

#[test]
fn postgame_heart_turns_past_the_final_spread_and_reopens_it() {
    let mut g = Game::default();
    g.set("time_restored", 1);
    g.set("journey.complete", 1);
    g.tick(&["journal"]);
    assert_eq!(g.get("fps.page"), 3);
    for expected in [4, 5, 0] {
        g.tick(&["page_right"]);
        g.tick(&[]);
        assert_eq!(g.get("fps.page"), expected);
    }
    g.tick(&["page_left"]);
    assert_eq!(g.get("fps.page"), 5);
    g.tick(&["journal", "page_right"]);
    assert_eq!(g.get("fps.pose"), 0);
    g.tick(&[]);
    g.tick(&["journal"]);
    assert_eq!(g.get("fps.pose"), 8);
    assert_eq!(g.get("fps.page"), 5);
    g.tick(&["page_left"]);
    assert_eq!(g.get("fps.page"), 4);
    assert_eq!(g.get("heart.phase"), 0);
    assert_eq!(g.get("painting.page"), 0);
}

#[test]
fn late_miss_keeps_both_spells_and_retries_only_the_last_crossing() {
    let mut g = stairs();
    run::mirror(&mut g);
    for (obstacles, start, _) in DUET.into_iter().take(2) {
        for &(at, jump) in obstacles {
            clear(&mut g, at, jump);
        }
        g.advance(start);
        g.tick(if start == 17000 { &["city_up", "defend"] } else { &["city_down", "cast"] });
    }
    assert_eq!(g.get("heart.done"), 2);
    g.advance(38983);
    g.tick(&["defend"]);
    assert_eq!(g.get("heart.ms"), 37500);
    assert_eq!(g.get("heart.phase"), 3);
    assert_eq!(g.get("heart.done"), 2);
    assert_eq!(g.get("heart.erased"), 3);
    assert_eq!(g.get("heart.bridge"), 2);
    assert_eq!(g.get("time_restored"), 0);
    assert!(!g.saved.contains_key("ending.mask"));
    clear(&mut g, 39000, true);
}

#[test]
fn spell_buttons_never_jump_or_slide_either_runner() {
    for buttons in [&["city_up","cast"][..], &["city_down","defend"][..]] {
        let mut g = stairs();
        run::mirror(&mut g);
        g.advance(2600);
        g.tick(buttons);
        g.advance(2983);
        assert_eq!(run::pose(&g, true), (0., false));
        assert_eq!(run::pose(&g, false), (0., false));
        g.tick(&[]);
        assert_eq!(g.get("heart.ms"), 1500);
        clear(&mut g, 3000, true);
    }
}

#[test]
fn the_first_span_buffers_takeoff_but_feet_wait_for_support() {
    for hz in [30,60] {
        let mut g=stairs();
        g.hz=hz;
        run::mirror(&mut g);
        g.set("heart.ms", 9200);
        g.tick(&["jump"]);
        assert_eq!(g.get("heart.jump"), 0);
        assert_eq!(g.get("heart.upper"), 0);
        g.advance(10000);
        assert!(g.get("heart.lower") > 1000);
    }
}

#[test]
fn a_mouse_alone_cannot_cast_and_a_wrong_offer_can_be_corrected() {
    let mut g=stairs();
    run::mirror(&mut g);
    g.set("heart.ms", 16983);
    g.tick(&["defend"]);
    assert_eq!(g.get("heart.done"),0);
    g.tick(&["city_down"]);
    g.tick(&["defend"]);
    assert_eq!(g.get("heart.done"),0);
    g.tick(&["city_up"]);
    g.tick(&["defend"]);
    assert_eq!(g.get("heart.done"),1);
}

#[test]
fn a_queued_right_click_releases_the_clamp_only_after_lift_and_on_the_beat() {
    for hz in [30, 60] {
        let mut g = stairs();
        g.hz = hz;
        run::mirror(&mut g);
        let beat = duet_score::BEATS[0];
        let open = beat - duet_score::ERASE_BUFFER;
        g.set("heart.ms", open - 500);
        g.tick(&["city_up"]);
        g.advance(open - 100);
        g.tick(&["defend"]);
        assert_eq!(g.get("heart.prepared"), 0);
        g.advance(open);
        g.tick(&["defend"]);
        assert_eq!(g.get("heart.prepared"), -1);
        assert_eq!(g.get("heart.done"), 0);
        g.advance(beat);
        assert_eq!(g.get("heart.prepared"), 0);
        assert_eq!(g.get("heart.done"), 1);
        assert_eq!(g.get("heart.erased"), 0);
        g.advance(beat + duet_score::FLIGHT + 50);
        assert_eq!(g.get("heart.erased"), duet_score::CLAMP);
    }
}

#[test]
fn the_upper_keys_move_the_spells_before_null_erases_the_binding() {
    for hz in [30, 60] {
        for (index, button, key) in [
            (0, "city_up", "heart-prism"), (1, "city_down", "heart-fire")
        ] {
            let mut g = stairs();
            g.hz = hz;
            run::mirror(&mut g);
            let start = duet_score::BEATS[index];
            g.set("heart.ms", start - 1250);
            g.set("heart.done", index as i32);
            g.set("heart.erased", index as i32);
            g.advance(start - 300);
            let y = g.positions[key][1];
            if index == 0 { assert!(y < 1.); } else { assert!(y > 4.); }
            g.tick(if button == "city_up" { &["city_up"] } else { &["city_down"] });
            assert!((g.positions[key][1] - y).abs() < 0.05);
            g.advance(start);
            let lifted = g.positions[key][1];
            if index == 0 { assert!(lifted > 1.5); } else { assert!(lifted < 3.); }
            assert_eq!(g.get("heart.done"), index as i32);
            assert_eq!(g.get("heart.erased"), index as i32);
        }
    }
}

#[test]
fn restricted_palette_samples_only_the_available_pigment() {
    let mut g = Game::default();
    g.set("time_restored", 1);
    g.set("chroma.swatches", 2);
    g.tick(&["page_right"]);
    g.tick(&["cast"]);
    assert_eq!(g.get("painting.loaded"),1);
    assert_eq!(g.get("journey.complete"),0);
    g.tick(&["defend"]);
    assert_eq!(g.get("painting.mix"),0);
    g.tick(&["cast"]);
    assert_eq!(g.saved["flower.rgb"],0x0a40ff);
}

#[test]
fn a_linked_pair_can_be_broken_with_one_well_timed_cast() {
    for (time, linked) in [(14900, false), (15300, true), (15750, false)] {
        let mut g = stairs();
        g.set("heart.ms",13983);
        g.set("heart.lane", 1);
        g.advance(time);
        g.tick(&["cast"]);
        assert!(!run::alive(&g, 5, 1));
        assert_eq!(!run::alive(&g, 5, 0),linked);
        if linked {
            assert_eq!(g.get("heart.link"),16);
            g.advance(time+200);
            assert!(g.positions["heart-echo-3"][1]>0.);
            assert!(g.positions["heart-echo-4"][1]<0.);
        }
        g.tick(&["page_left"]);
        g.advance(16000);
        assert_eq!(g.get("player.hp"), if linked {100} else {85});
    }
}
