//! Run with rustc --edition 2024 --test tests/encounters.rs.
//! Replay the real encounter controller at the gameplay clock.
#![allow(dead_code)]
extern crate self as engine_script_sdk;
use std::collections::BTreeMap;
#[path = "../gameplay/encounters/encounter_ai.rs"]
mod encounter_ai;
use encounter_ai::{DEER, GOAT, HORSE, Mode, update};
mod motor {
	pub fn covered(_: f32, _: f32) -> bool {
		false
	}
	#[derive(Default)]
	pub struct Motion {
		pub eye: [f32; 3],
		pub moving: bool,
		pub sprinting: bool,
	}
}
use motor::Motion;
#[derive(Default)]
pub struct Game<'a> {
	values: BTreeMap<String, i32>,
	world: BTreeMap<String, [f32; 3]>,
	button: &'a str,
}
impl Game<'_> {
	fn get(&self, k: &str) -> i32 {
		self.values.get(k).copied().unwrap_or(0)
	}
	fn set(&mut self, k: &str, v: i32) {
		self.values.insert(k.into(), v);
	}
	fn held(&self, k: &str) -> bool {
		self.button == k
	}
	fn step_seconds(&self) -> f32 {
		1. / 60.
	}
	fn collision(&mut self, _: &str, _: bool) {}
	fn entered(&self, _: &str, _: &str) -> bool {
		false
	}
	fn exited(&self, _: &str, _: &str) -> bool {
		false
	}
}

#[test]
fn final_half_second_is_dodgeable() {
	for (profile, x, z, name) in [
		(&DEER, 5.81, -3.42, "deer"),
		(&GOAT, -37.25, -0.7, "goat"),
		(&HORSE, -23.5, -4.9, "horse"),
	] {
		let mut g = Game::default();
		let mut m = Motion {
			eye: [x, 1.64, z + 2.],
			..Default::default()
		};
		let actor = [x, 0., z];
		let tick =
			|g: &mut Game<'_>, m: &Motion| update(g, profile, actor, m, true, true, |_, _| true);
		assert_eq!(tick(&mut g, &m).mode, Mode::Warn);
		while g.get(&format!("{name}.ai.timer")) > 30 {
			tick(&mut g, &m);
		}
		m.eye[0] += 1.6;
		for _ in 0..30 {
			tick(&mut g, &m);
		}
		let rush = tick(&mut g, &m);
		assert!(rush.attack_active);
		assert!(
			(rush.pos[0] - x).abs() < 0.001,
			"{name} redirected after commit"
		);
	}
}

#[test]
fn cover_protects_player_during_committed_rush() {
	let mut g = Game::default();
	let actor = [5.81, 0., -3.42];
	let m = Motion {
		eye: [5.81, 1.64, -2.5],
		..Default::default()
	};
	let tick = |g: &mut Game<'_>, sight| update(g, &DEER, actor, &m, sight, sight, |_, _| true);
	assert_eq!(tick(&mut g, true).mode, Mode::Warn);
	for _ in 0..60 {
		tick(&mut g, true);
	}
	let blocked = tick(&mut g, false);
	assert!(blocked.pos[1] > actor[2]);
	assert!(!blocked.attack_active);
}

#[path = "../gameplay/areas/colorless-valley/combat.rs"]
mod combat;
#[path = "../gameplay/areas/colorless-valley/garden.rs"]
mod garden;
const NULL: [&str; 2] = ["mist", "fragments"];
const WAVE: &str = "wave";
const PALETTE: [[f32; 4]; 3] = [[1.; 4]; 3];
mod hands {
	pub const HANDS: &str = "hands";
}
mod inventory {
	pub fn retry(_: &mut crate::Game<'_>) {}
}
impl Game<'_> {
	fn local_position(&self, k: &str) -> Option<[f32; 3]> {
		self.world.get(k).copied()
	}
	fn position(&mut self, k: &str, v: [f32; 3]) {
		self.world.insert(k.into(), v);
	}
	fn light(&mut self, _: &str, _: bool, _: f32, _: [f32; 3]) {}
	fn visible(&mut self, _: &str, _: bool) {}
	fn animate(&mut self, _: &str, _: &str, _: bool) {}
	fn tint(&mut self, _: &str, _: [f32; 4]) {}
	fn travel(&mut self, _: &str) {}
}

#[test]
fn casting_behind_patrol_draws_attention_only_in_clear_view() {
	for (sight, expected) in [(false, Mode::Patrol), (true, Mode::Investigate)] {
		let mut g = Game::default();
		g.set("stream.active", 1);
		let m = Motion { eye: [5.81, 1.64, -6.0], ..Default::default() };
		let step = update(&mut g, &DEER, [5.81, 0., -3.42], &m, sight, false, |_, _| true);
		assert_eq!(step.mode, expected);
		assert_eq!(g.get("deer.ai.aggro"), 0);
	}
}

#[test]
fn quiet_rear_approach_and_deliberate_provocation() {
	let mut g = Game::default();
	let m = Motion {
		eye: [5.81, 1.64, -6.0],
		..Default::default()
	};
	let tick = |g: &mut Game<'_>, provoked| {
		update(g, &DEER, [5.81, 0., -3.42], &m, true, provoked, |_, _| true)
	};
	assert_eq!(tick(&mut g, false).mode, Mode::Patrol);
	assert_eq!(g.get("deer.ai.alert"), 0);
	assert_eq!(tick(&mut g, true).mode, Mode::Warn);
	assert_eq!(g.get("deer.ai.aggro"), 1);
}

#[test]
fn revived_deer_leaves_from_death_site_and_stays_in_woods_on_reload() {
	let mut g = Game::default();
	g.set("deer.dead", 1);
	g.set("deer.x", 5800);
	g.set("deer.z", -1800);
	garden::revive(&mut g);
	assert_eq!(g.get("deer.dead"), 1);
	g.set("valley_solved", 1);
	g.set("valley.gate", 1);
	garden::arrive(&mut g);
	combat::clear_cloud(&mut g);
	garden::fallen(&mut g);
	let corpse = g.world[garden::DEER];
	assert_eq!(corpse, [5.8, 0.035, -1.8]);
	garden::revive(&mut g);
	assert_eq!(g.get("deer.dead"), 0);
	assert_eq!(g.get("deer.hp"), 30);
	assert_eq!(g.world[garden::DEER], corpse);
	assert!(g.world["deer-blood"][1] < -100.);
	let m = Motion::default();
	for _ in 0..1000 {
		garden::step(&mut g, &m);
	}
	assert_eq!(g.get("garden.pose"), 5);
	assert_eq!(g.get("deer.ai.enabled"), -1);
	let woods = g.world[garden::DEER];
	assert!(woods[2] < -20.);
	g.world.clear();
	garden::arrive(&mut g);
	assert_eq!(g.world[garden::DEER], woods);
}

#[test]
fn crouch_is_quieter_but_not_invisibility() {
	let mut g = Game {
		button: "crouch",
		..Default::default()
	};
	let m = Motion {
		eye: [5.81, 1.02, -2.22],
		..Default::default()
	};
	g.position(garden::DEER, [5.81, 0.035, -3.42]);
	g.set("deer.hp", 30);
	g.set("chroma_unlocked", 1);
	for _ in 0..60 {
		garden::step(&mut g, &m);
	}
	assert_eq!(g.get("deer.ai.mode"), Mode::Warn as i32);
}

#[test]
fn hearing_turns_before_walking_without_seeing_through_cover() {
	for (sprinting, velora, expects_noise) in [(false, 0, false), (true, 0, true), (true, 1, false)]
	{
		let mut g = Game::default();
		g.set("velora.unlocked", velora);
		let m = Motion {
			eye: [5.81, 1.64, -7.42],
			moving: true,
			sprinting,
		};
		let actor = [5.81, 0., -3.42];
		let step = update(&mut g, &DEER, actor, &m, false, false, |_, _| true);
		assert_eq!(step.mode == Mode::Investigate, expects_noise);
		assert_eq!(step.pos, [5.81, -3.42]);
		assert_eq!(g.get("deer.ai.aggro"), 0);
	}
}

#[test]
fn return_takes_visible_corner_after_stall() {
	let mut g = Game::default();
	encounter_ai::reset(&mut g, &DEER, true);
	g.set("deer.ai.mode", Mode::Return as i32);
	let mut actor = [3.15, 0., -3.42];
	let allowed = |x: f32, z: f32| !(3.8..5.1).contains(&x) || z < -4.15;
	let mut done = false;
	for _ in 0..420 {
		let step = update(
			&mut g,
			&DEER,
			actor,
			&Motion::default(),
			false,
			false,
			allowed,
		);
		let [x, z] = step.pos;
		assert!(allowed(x, z));
		assert!((x - actor[0]).hypot(z - actor[2]) < 0.028);
		actor = [x, 0., z];
		if step.mode == Mode::Idle {
			done = true;
			break;
		}
	}
	assert!(done);
}

#[test]
fn swept_contact_includes_grazing_hit() {
	assert_eq!(
		encounter_ai::contact([0., 0.], [0., 0.12], [1., 1.6, 0.06]),
		[0., 0.06]
	);
}

#[test]
fn direct_hit_brakes_before_camera_then_opens_space() {
	for (profile, x, z, contact, clear) in [
		(&DEER, 5.81, -3.42, 1.08, 1.8),
		(&HORSE, -23.5, -4.9, 1.35, 2.15),
		(&GOAT, -37.25, -0.7, 1.32, 1.8),
	] {
		let mut g = Game::default();
		let mut actor = [x, 0., z];
		let player = Motion { eye: [x, 1.64, z + 2.], ..Default::default() };
		let mut hit = false;
		for _ in 0..115 {
			let s = update(&mut g, profile, actor, &player, true, true, |_, _| true);
			actor = [s.pos[0], 0., s.pos[1]];
			let gap = player.eye[2] - actor[2];
			assert!(gap > contact - 0.15);
			if s.attack_active && gap <= contact {
				assert_eq!(s.mode, Mode::Recover);
				hit = true;
			}
		}
		assert!(hit && player.eye[2] - actor[2] >= clear);
	}
}
