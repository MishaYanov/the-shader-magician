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
		k == "defend"
	}
	fn pressed(&self, _: &str) -> bool {
		false
	}
	fn entered(&self, _: &str, _: &str) -> bool {
		self.contact
	}
	fn exited(&self, _: &str, _: &str) -> bool {
		!self.contact
	}
	fn light(&self, _: &str, _: bool, _: f32, _: [f32; 3]) {}
	fn visible(&self, _: &str, _: bool) {}
	fn position(&self, _: &str, _: [f32; 3]) {}
	fn local_position(&self, _: &str) -> Option<[f32; 3]> {
		Some([0.; 3])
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
	pub fn update(_: &mut crate::Game) -> Result<Motion, String> {
		unreachable!()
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
