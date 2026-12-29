//! Run with rustc --edition 2024 --test tests/chapel.rs in a test directory.
#![allow(dead_code)]
extern crate self as engine_script_sdk;
use std::collections::BTreeMap;
#[path = "../gameplay/areas/chapel-of-light/chapel.rs"]
mod chapel;
#[path = "../gameplay/areas/chapel-of-light/chapel_map.rs"]
mod chapel_map;
const VALLEY: &str = "valley";
const FOREST: &str = "forest";
const MOUNTAINS: &str = "mountains";
const CHAPEL: &str = "chapel";
#[derive(Default)]
pub struct Game<'a> {
	values: BTreeMap<String, i32>,
	scene: &'a str,
	contact: bool,
	positions: BTreeMap<String, [f32; 3]>,
	lamp: bool,
	saved: Option<BTreeMap<String, i32>>,
}
impl Game<'_> {
	fn get(&self, k: &str) -> i32 {
		self.values.get(k).copied().unwrap_or_default()
	}
	fn set(&mut self, k: &str, v: i32) {
		self.values.insert(k.to_owned(), v);
	}
	fn scene(&self) -> &str {
		self.scene
	}
	fn save(&mut self) {
		self.saved = Some(self.values.clone())
	}
	fn held(&self, k: &str) -> bool {
		(k == "defend" && (self.get("chapel.active") == 0 || self.pressed("holding"))) || self.pressed(k)
	}
	fn pressed(&self, k: &str) -> bool {
		self.get(k) == 1
	}
	fn entered(&self, key: &str, _: &str) -> bool {
		self.contact || (self.pressed("defend") || self.pressed("aiming")) && key == format!("chapel-target-{}", self.get("target"))
	}
	fn exited(&self, key: &str, probe: &str) -> bool {
		!self.entered(key, probe)
	}
	fn light(&mut self, key: &str, enabled: bool, intensity: f32, _: [f32; 3]) {
		if key == "chroma-light" {
			self.lamp = enabled && intensity > 0.;
		}
	}
	fn visible(&self, _: &str, _: bool) {}
	fn position(&mut self, key: &str, point: [f32; 3]) {
		self.positions.insert(key.into(), point);
	}
	fn local_position(&self, key: &str) -> Option<[f32; 3]> {
		Some(self.positions.get(key).copied().unwrap_or_default())
	}
	fn wait(&mut self, n: usize) {
		for _ in 0..n {
			chapel::step(self).unwrap();
		}
	}
	fn cast_at(&mut self, index: usize) {
		let [x, _, z] = chapel_map::RODS[index];
		self.position("walker", [x, chapel_map::ground(x, z + 4.) + 1.64, z + 4.]);
		self.set("target", index as i32);
		self.set("defend", 1);
		self.wait(1);
		self.set("defend", 0);
	}
	fn advance(&mut self, n: i32) {
		for _ in 0..n {
			chapel::channel(
				self,
				&motor::Motion {
					eye: [self.get("x") as f32, 1.64, 0.],
					grounded: true,
					sprinting: self.get("run") == 1,
				},
			);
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
			eye: g.local_position("walker").unwrap(),
			grounded: !g.pressed("jump"),
			sprinting: g.pressed("run"),
		})
	}
}
mod hands {
	pub const HANDS: &str = "";
	pub fn defending(g: &crate::Game) -> bool { g.held("defend") }
	pub fn reading(g: &crate::Game) -> bool {
		g.get("book") == 1
	}
	pub fn equip(_: &mut crate::Game) {}
	pub fn update(_: &mut crate::Game, _: &crate::motor::Motion) {}
}
mod inventory {
	pub fn commit(_: &mut crate::Game) {}
	pub fn clear_feedback(_: &mut crate::Game) {}
	pub fn use_potions(_: &mut crate::Game) {}
}
mod garden {
	pub const DEER: &str = "deer";
	pub fn revive(g: &mut crate::Game) {
		g.set("deer.dead", 0)
	}
}
mod forgotten {
	pub fn show_horse(_: &mut crate::Game) {}
}
mod mountains {
	pub fn show_goat(_: &mut crate::Game) {}
}
mod paint_fx {
	pub fn update(_: &mut crate::Game) {}
}
fn start() -> Game<'static> {
	let mut g = Game {
		scene: CHAPEL,
		..Game::default()
	};
	g.set("lumina_unlocked", 1);
	g.set("lumina.equipped", 1);
	g.set("player.hp", 40);
	g.set("player.mana", 60);
	g
}
fn hill() -> Game<'static> {
	let mut g = start();
	g.set("chapel.visited", 1);
	g.set("player.mana", 0);
	g.wait(1);
	g
}

#[test]
fn chapel_prompt_survives_a_dropped_contact_and_consumes_the_entire_press() {
	let mut g = hill();
	g.position("walker", [-3., 5., -8.]);
	g.set("target", 2);
	g.set("aiming", 1);
	g.wait(1);
	assert_eq!(g.get("chapel.aim"), 1);
	g.set("aiming", 0);
	g.set("target", -1);
	g.set("defend", 1);
	g.wait(1);
	assert_eq!(g.get("chapel.rod"), 2);
	assert_eq!(g.get("chapel.rays"), 5);
	assert_ne!(g.get("chapel.aim"), 1);
	g.set("player.mana", 60);
	for _ in 0..60 {
		g.set("defend", 0);
		g.set("holding", 1);
		g.wait(1);
		g.advance(1);
		assert_ne!(g.get("lumina.mode"), 2);
	}
	assert_eq!(g.get("player.hp"), 40);
	assert_eq!(g.get("chapel.rays"), 5);
}

#[test]
fn a_quick_tap_can_arrive_before_aim_but_cannot_reach_across_the_hill() {
	for (x, expected) in [(-3., 2), (-18., 0)] {
		let mut g = hill();
		g.position("walker", [x, 5., -8.]);
		g.set("target", -1);
		g.set("defend", 1);
		g.wait(1);
		g.advance(1);
		g.set("defend", 0);
		g.set("aiming", 1);
		g.set("target", 2);
		g.wait(1);
		assert_eq!(g.get("chapel.rod"), expected);
		assert_eq!(g.get("chapel.rays"), if expected == 0 { 6 } else { 5 });
		if expected == 0 {
			assert_eq!(g.get("chapel.aim"), 3);
			assert!(g.get("chapel.reject") > 0);
		}
	}
}

#[test]
fn a_tap_cannot_follow_a_sprint_or_the_journal_into_a_link() {
	for key in ["run", "book", "journal"] {
		let mut g = hill();
		g.position("walker", [-3., 5., -8.]);
		g.set("target", 2);
		g.set(key, 1);
		g.set("defend", 1);
		g.wait(1);
		assert_eq!(g.get("chapel.aim"), 0);
		g.set(key, 0);
		g.set("defend", 0);
		g.set("aiming", 1);
		g.wait(1);
		assert_eq!(g.get("chapel.aim"), 1);
		assert_eq!(g.get("chapel.rays"), 6);
	}
}

#[test]
fn lost_light_leaves_a_two_second_trace_and_waits_for_an_explicit_return() {
	let mut g = hill();
	for target in [2, 6, 9, 10, 13, 15] {
		g.cast_at(target);
	}
	let top = g.positions["walker"];
	assert_eq!(g.get("chapel.trace"), 120);
	assert_eq!(g.positions["chapel-light"], chapel_map::RODS[0]);
	assert_eq!(g.get("chapel.rays"), 6);
	assert_eq!(g.get("player.mana"), 0);
	g.wait(119);
	assert_eq!(g.get("chapel.trace"), 1);
	g.wait(1);
	assert_eq!(g.get("chapel.trace"), 0);
	assert_eq!(g.positions["walker"], top);
	for key in ["book", "run", "jump", "cast", "journal"] {
		g.set(key, 1);
		g.set("interact", 1);
		g.wait(1);
		assert_eq!(g.positions["walker"], top);
		g.set(key, 0);
		g.set("interact", 0);
		g.wait(1);
	}
	g.set("interact", 1);
	g.wait(1);
	assert_eq!(g.positions["walker"], [0., 1.625, 2.]);
	assert_eq!(g.get("chapel.solved"), 0);
	assert_eq!(g.get("chapel.offer"), 0);
}

#[test]
fn outgoing_light_marks_every_choice_including_backtracking_and_cross_links() {
	let mut g = hill();
	assert_eq!(g.get("chapel.links"), (1 << 1) | (1 << 2) | (1 << 3));
	g.cast_at(1);
	assert_eq!(g.get("chapel.links"), 1 | (1 << 5));
	g.cast_at(5);
	assert_eq!(g.get("chapel.links"), (1 << 1) | (1 << 8) | (1 << 9));
	g.cast_at(8);
	g.cast_at(12);
	assert_eq!(g.get("chapel.links"), (1 << 8) | (1 << 15));
	g.cast_at(15);
	assert_eq!(g.get("chapel.links"), 0);
}

#[test]
fn atlas_hint_waits_for_the_light_even_with_reduced_motion() {
	for reduced in [0, 1] {
		let mut g = hill();
		g.set("reduce_motion", reduced);
		for rod in [1, 5, 8, 12, 15] {
			g.cast_at(rod);
		}
		g.wait(if reduced == 1 { 0 } else { 119 });
		assert_eq!(g.get("chapel.atlas_hint"), 0);
		g.wait(1);
		assert_eq!(g.get("chapel.atlas_hint"), 150);
		g.wait(150);
		assert_eq!(g.get("chapel.atlas_hint"), 0);
		chapel::enter(&mut g).unwrap();
		g.wait(1);
		assert_eq!(g.get("chapel.atlas_hint"), 0);
	}
}

#[test]
fn last_ray_lights_the_altar_and_stays_there_on_reentry() {
	for reduced in [0, 1] {
		let mut g = hill();
		g.set("reduce_motion", reduced);
		for target in [1, 5, 8, 12, 15] {
			g.cast_at(target);
		}
		assert_eq!(g.get("chapel.rays"), 1);
		assert_eq!(g.get("player.mana"), 0);
		assert_eq!(g.saved.as_ref().unwrap()["chapel.solved"], 1);
		if reduced == 0 {
			g.wait(120);
			assert_eq!(g.positions["chapel-light"], chapel_map::RODS[15]);
			g.wait(45);
			assert!((-62. ..-60.).contains(&g.positions["chapel-light"][2]));
			assert!(g.lamp);
			g.wait(45);
		} else {
			g.wait(1);
		}
		let altar = g.positions["chapel-light"];
		assert!((altar[2] + 67.05).abs() < 0.01 && altar[1] > 16.5);
		assert_eq!(g.positions["chapel-ray-0"], altar);
		assert!(g.positions["chapel-seal"][2] < altar[2]);
		assert!(g.lamp);
		chapel::enter(&mut g).unwrap();
		g.wait(1);
		assert_eq!(g.positions["chapel-light"], altar);
		assert!(g.lamp);
		assert_eq!(g.get("chapel.dawn"), 0);
		assert_eq!(g.get("chapel.aisle"), 0);
	}
}

#[test]
fn invalid_target_and_interruptions_do_not_bill_a_heal() {
	for key in ["book", "run", "chapel.aim"] {
		let mut g = start();
		g.advance(44);
		g.set(key, 1);
		g.advance(60);
		g.set(key, 0);
		g.advance(44);
		assert_eq!(g.get("player.hp"), 40);
		assert_eq!(g.get("player.mana"), 60);
		g.advance(1);
		assert_eq!(g.get("player.hp"), 70);
		assert_eq!(g.get("player.mana"), 30);
		g.advance(179);
		assert_eq!(g.get("player.mana"), 30);
	}
}
#[test]
fn damage_interrupts_and_passive_heal_observes_grace_period() {
	let mut g = start();
	g.advance(44);
	g.set("player.hp", 35);
	g.advance(1);
	assert_eq!(g.get("player.mana"), 60);
	g.set("lumina.equipped", 0);
	g.advance(359);
	assert_eq!(g.get("player.hp"), 35);
	g.advance(1);
	assert_eq!(g.get("player.hp"), 36);
}
#[test]
fn revival_requires_restoration_and_range_then_saves_the_living_animal() {
	for (scene, clear, dead) in [
		(VALLEY, "valley_solved", "deer.dead"),
		(FOREST, "forest.solved", "horse.dead"),
		(MOUNTAINS, "mountain.solved", "goat.dead"),
	] {
		let mut g = start();
		g.scene = scene;
		g.contact = true;
		g.set(dead, 1);
		g.set("player.mana", 0);
		g.advance(91);
		assert!(g.saved.is_none());
		g.set(clear, 1);
		g.set("x", 4);
		g.advance(91);
		assert!(g.saved.is_none());
		g.set("x", 3);
		g.advance(89);
		assert!(g.saved.is_none());
		g.advance(1);
		assert_eq!(g.saved.unwrap()[dead], 0);
	}
}
