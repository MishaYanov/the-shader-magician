//! Valley drops are picked without replacement. The entrance checkpoint stores
//! both the bag and which drops are gone, so retries cannot duplicate stock.
use crate::{hands, motor::Motion};
use engine_script_sdk::Game;

const SPOTS: [[f32; 3]; 3] = [[-5.95, 0.68, 3.52], [-2.78, 0.68, 1.24], [4.66, 0.68, 3.54]];
const BOTTLES: [&str; 2] = ["potion-health", "potion-mana"];
const STOCK: [&str; 2] = ["inventory.health", "inventory.mana"];
const RESOURCE: [&str; 2] = ["player.hp", "player.mana"];
const KEYS: [&str; 2] = ["drink_health", "drink_mana"];
const TAKEN: &str = "valley.taken";
const CAPACITY: i32 = 3;

fn positions(layout: i32) -> [[f32; 3]; 2] {
	let pair = (layout - 1).rem_euclid(6) as usize;
	let left = pair % 3;
	[SPOTS[left], SPOTS[(left + 1 + pair / 3) % 3]]
}
fn set(g: &mut Game<'_>, key: &str, n: i32) {
	if g.get(key) != n {
		g.set(key, n);
	}
}
pub fn enter(g: &mut Game<'_>) {
	let layout = g.get("valley.layout");
	if layout == 0 {
		return;
	}
	place(g, layout);
}
fn place(g: &mut Game<'_>, layout: i32) {
	for (i, p) in positions(layout).into_iter().enumerate() {
		g.position(
			BOTTLES[i],
			if g.get(TAKEN) & (1 << i) != 0 {
				[0., -120., 0.]
			} else {
				p
			},
		);
	}
}
pub fn arrive(g: &mut Game<'_>) {
	if g.get("valley.layout") == 0 {
		let layout = 1 + g.get("journey.seed").rem_euclid(6);
		g.set("valley.layout", layout);
		place(g, layout);
		commit(g);
	}
}
pub fn commit(g: &mut Game<'_>) {
	let packed = g.get(STOCK[0]) | (g.get(STOCK[1]) << 2) | (g.get(TAKEN) << 4);
	set(g, "valley.bag", packed);
}
pub fn retry(g: &mut Game<'_>) {
	let packed = g.get("valley.bag");
	set(g, STOCK[0], packed & 3);
	set(g, STOCK[1], (packed >> 2) & 3);
	set(g, TAKEN, (packed >> 4) & 3);
	clear_feedback(g);
}
pub fn clear_feedback(g: &mut Game<'_>) {
	for key in [
		"inventory.ticks",
		"inventory.near",
		"inventory.notice",
		"hud.release",
		"hud.reject",
		"hud.aim",
		"hud.interact",
	] {
		set(g, key, 0);
	}
}
fn notice(g: &mut Game<'_>, i: usize) {
	set(g, "inventory.notice", i as i32 + 1);
	g.set("inventory.ticks", 60);
}

pub fn use_potions(g: &mut Game<'_>) -> bool {
	let ticks = g.get("inventory.ticks");
	if ticks > 0 {
		g.set("inventory.ticks", ticks - 1);
	}
	if hands::reading(g) || g.get("player.hp") <= 0 {
		set(g, "inventory.near", 0);
		return false;
	}
	// Resolve use before contact. A new pickup cannot be consumed by the same key press.
	for i in 0..2 {
		let amount = g.get(RESOURCE[i]);
		let stock = g.get(STOCK[i]);
		if g.pressed(KEYS[i]) && stock > 0 && amount < 100 {
			g.set(STOCK[i], stock - 1);
			g.set(RESOURCE[i], (amount + 50).min(100));
			notice(g, i);
			break;
		}
	}
	true
}

pub fn step(g: &mut Game<'_>, m: &Motion) {
	if !use_potions(g) {
		return;
	}
	let [x, y, z] = m.eye;
	let mut near = 0;
	if m.grounded && y <= 2.1 {
		for (i, [px, _, pz]) in positions(g.get("valley.layout")).into_iter().enumerate() {
			let mask = 1 << i;
			if g.get(TAKEN) & mask != 0 {
				continue;
			}
			let d = (x - px).hypot(z - pz);
			if d > 1.35 {
				continue;
			}
			let n = g.get(STOCK[i]);
			if d <= 0.76 && n < CAPACITY {
				g.set(STOCK[i], n + 1);
				g.set(TAKEN, g.get(TAKEN) | mask);
				g.position(BOTTLES[i], [0., -120., 0.]);
				notice(g, i);
			} else {
				near = i as i32 + if n >= CAPACITY { 3 } else { 1 };
			}
			break;
		}
	}
	set(g, "inventory.near", near);
}
