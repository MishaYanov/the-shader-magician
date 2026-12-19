//! Run with rustc --edition 2024 --test tests/inventory.rs
extern crate self as engine_script_sdk;
use std::collections::BTreeMap;
#[path = "../assets/gameplay/inventory.rs"]
mod inventory;
mod hands {
	pub fn reading(g: &crate::Game<'_>) -> bool {
		g.get("fps.pose") == 8
	}
}
mod motor {
	pub struct Motion {
		pub eye: [f32; 3],
		pub grounded: bool,
	}
}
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
	fn position(&mut self, k: &str, p: [f32; 3]) {
		self.world.insert(k.into(), p);
	}
	fn pressed(&self, k: &str) -> bool {
		self.button == k
	}
	fn tick(&mut self, [x, _, z]: [f32; 3]) {
		inventory::step(
			self,
			&motor::Motion {
				eye: [x, 1.64, z],
				grounded: true,
			},
		)
	}
}
fn start(seed: i32) -> Game<'static> {
	let mut g = Game::default();
	g.set("player.hp", 100);
	g.set("player.mana", 100);
	g.set("journey.seed", seed);
	inventory::arrive(&mut g);
	g
}
#[test]
fn six_distinct_layouts_and_reentry() {
	let mut found = Vec::new();
	for seed in 0..6 {
		let mut g = start(seed);
		let layout = g.world.clone();
		assert_ne!(layout["potion-health"], layout["potion-mana"]);
		assert!(!found.contains(&layout));
		g.world.clear();
		inventory::enter(&mut g);
		assert_eq!(g.world, layout);
		found.push(layout);
	}
}
#[test]
fn effects_and_blocked_shortcuts() {
	for (obj, key, bag, stat) in [
		(
			"potion-health",
			"drink_health",
			"inventory.health",
			"player.hp",
		),
		("potion-mana", "drink_mana", "inventory.mana", "player.mana"),
	] {
		let mut g = start(0);
		let pos = g.world[obj];
		g.button = key;
		g.tick(pos);
		g.tick(pos);
		assert_eq!(g.get(bag), 1);
		assert!(g.world[obj][1] < 0.);
		g.set(stat, 23);
		g.set("fps.pose", 8);
		g.tick(pos);
		assert_eq!(g.get(stat), 23);
		g.set("fps.pose", 0);
		g.tick(pos);
		assert_eq!(g.get(stat), 73);
		assert_eq!(g.get(bag), 0);
		g.tick(pos);
		assert_eq!(g.get(stat), 73);
		g.set(bag, 2);
		g.tick(pos);
		assert_eq!(g.get(stat), 100);
		g.tick(pos);
		assert_eq!(g.get(bag), 1);
	}
}
#[test]
fn full_bag_leaves_item() {
	let mut g = start(1);
	let p = g.world["potion-health"];
	g.set("inventory.health", 3);
	g.tick(p);
	assert_eq!(g.get("inventory.near"), 3);
	assert_eq!(g.world["potion-health"], p);
	g.set("player.hp", 40);
	g.button = "drink_health";
	g.tick(p);
	assert_eq!(g.get("player.hp"), 90);
	assert_eq!(g.get("inventory.health"), 3);
	assert_eq!(g.get("valley.taken"), 1);
}
#[test]
fn retry_restores_bag_and_floor_together() {
	let mut g = start(3);
	let p = g.world.clone();
	g.set("inventory.mana", 1);
	inventory::commit(&mut g);
	g.tick(p["potion-health"]);
	g.set("player.mana", 10);
	g.button = "drink_mana";
	g.tick(p["potion-health"]);
	assert_eq!(g.get("inventory.mana"), 0);
	inventory::retry(&mut g);
	inventory::enter(&mut g);
	assert_eq!(g.world, p);
	assert_eq!(g.get("inventory.mana"), 1);
	assert_eq!(g.get("inventory.health"), 0);
	g.button = "";
	g.tick(p["potion-health"]);
	inventory::commit(&mut g);
	g.tick(p["potion-mana"]);
	inventory::retry(&mut g);
	inventory::enter(&mut g);
	assert_eq!(g.get("inventory.health"), 1);
	assert_eq!(g.get("inventory.mana"), 1);
	assert_eq!(g.world["potion-mana"], p["potion-mana"]);
	assert!(g.world["potion-health"][1] < 0.);
}
