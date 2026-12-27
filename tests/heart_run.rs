//! rustc --edition 2024 --test tests/heart_run.rs
extern crate self as engine_script_sdk;
use std::collections::BTreeMap;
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
        1. / 60.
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
fn first_two_obstacles_match() {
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
    assert_eq!(g.positions["heart-arch-1"], [b[0], 3.47, -1.5]);
    assert_eq!(g.get("heart.lower"), -1);
    assert_eq!(g.get("heart.upper"), -1);
}

// Lower obstacles, handoff time and the original's spell at that instant.
const DUET: [(&[(i32, bool)], i32, i32); 6] = [
    (&[(3000, true), (6000, false)], 10000, 2),
    (&[(13000, false), (16000, true)], 20000, 3),
    (&[(23000, true), (26000, false)], 30000, 4),
    (&[(33000, false), (36000, true)], 40000, 6),
    (&[(43000, true), (46000, false)], 50000, 7),
    (&[(54000, true)], 59000, 0),
];

fn clear(g: &mut Game<'_>, at: i32, jump: bool) {
    g.advance(at - 400);
    g.tick(if jump { &["jump"] } else { &["crouch"] });
    g.advance(at);
    let lower = run::pose(g, false);
    let upper = run::pose(g, true);
    assert_eq!((lower.0 > 1., lower.1), (jump, !jump));
    let copy = at <= 6000;
    assert_eq!((upper.0 > 1., upper.1), (copy == jump, copy != jump));
    for (lane, runner, is_gap) in [(0, "heart-null", jump), (1, "heart-original", copy == jump)] {
        let key = if is_gap { "gap" } else { "arch" };
        let obstacle = g.positions[&format!("heart-{key}-{lane}")];
        assert_eq!(obstacle[0], g.positions[runner][0]);
        assert_eq!(obstacle[2], g.positions[runner][2]);
    }
}

#[test]
fn six_handoffs_finish_in_one_minute() {
    let mut g = stairs();
    run::mirror(&mut g);
    for (i, (obstacles, start, spell)) in DUET.into_iter().enumerate() {
        for &(at, jump) in obstacles {
            clear(&mut g, at, jump);
        }
        if i == 2 {
            g.advance(26050);
            assert_eq!(g.get("heart.shader"), 5);
        }
        g.advance(start);
        assert_eq!(g.get("heart.shader"), spell);
        assert_eq!(g.get("heart.beat"), i as i32 + 1);
        if i == 5 {
            let a = g.positions["heart-null"];
            let b = g.positions["heart-original"];
            assert!((a[1] - b[1]).abs() < 0.001);
            assert!((b[0] - a[0] - 1.12).abs() < 0.001);
        }
        let travel = g.get("heart.travel");
        g.advance(start + if i == 5 { 983 } else { 483 });
        g.tick(&["cast"]);
        assert_eq!(g.get("heart.beat"), 0);
        assert_eq!(g.get("heart.done"), i as i32 + 1);
        assert_eq!(g.get("heart.cast"), 350);
        assert_eq!(g.get("heart.success"), 1100);
        assert_eq!(g.get("heart.erased"), 1);
        if i == 1 {
            assert_eq!(g.get("heart.bridge"), 2400);
        }
        if matches!(i, 0 | 1 | 4) {
            let target = if i == 4 {
                "heart-barrier"
            } else {
                "heart-clamp"
            };
            g.advance(start + 833);
            assert!(g.positions[target][1] > 0.);
            g.advance(start + 850);
            assert!(g.positions[target][1] < 0.);
        }
        if i < 5 {
            g.advance(start + 1500);
            assert_eq!(g.get("heart.travel") - travel, 375);
        }
    }
    assert_eq!(g.get("heart.ms"), 60000);
    assert_eq!(g.get("heart.travel"), 53625);
    assert_eq!(g.get("heart.phase"), 4);
    assert_eq!(g.saved["ending.mask"], 0);
    assert_eq!(g.saved["time_restored"], 1);
    assert_eq!(g.saved["aeternum_unlocked"], 1);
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
        assert_eq!(g.get("heart.miss"), i as i32 + 1);
        assert_eq!(g.get("heart.beat"), 0);
        assert_eq!(g.get("heart.done"), i as i32);
        assert!(g.get("heart.travel") > travel);
        assert!((previous..start).contains(&g.get("heart.ms")));
        g.advance(start - 17);
        g.tick(&["cast"]);
        assert_eq!(g.get("heart.miss"), 0);
        assert_eq!(g.get("heart.done"), i as i32 + 1);
        if i < 5 {
            g.tick(&[]);
            g.tick(&["cast"]);
            assert_eq!(g.get("heart.done"), i as i32 + 1);
        }
        previous = start + 1500;
    }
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
fn last_gap_is_fatal_and_resets_the_entire_duet() {
    let mut g = stairs();
    run::mirror(&mut g);
    for (obstacles, start, _) in DUET.into_iter().take(5) {
        for &(at, jump) in obstacles {
            clear(&mut g, at, jump);
        }
        g.advance(start);
        g.tick(&["cast"]);
    }
    assert_eq!(g.get("heart.done"), 5);
    g.advance(53983);
    g.tick(&["crouch", "cast"]);
    for k in [
        "heart.phase",
        "heart.travel",
        "heart.ms",
        "heart.done",
        "heart.erased",
        "heart.success",
        "heart.cast",
        "heart.land",
        "heart.slide",
        "time_restored",
    ] {
        assert_eq!(g.get(k), 0, "{k}");
    }
    assert!(!g.saved.contains_key("ending.mask"));
    g.tick(&["interact"]);
    assert_eq!(g.get("heart.phase"), 1);
}
