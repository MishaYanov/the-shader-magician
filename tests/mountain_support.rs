//! Terrain and live motor integration. Run rustc --edition 2024 --test tests/mountain_support.rs.
//! Exercise the actual terrain, sampler and walking collision rules.
#![allow(dead_code)]
extern crate self as engine_script_sdk;
#[path = "../gameplay/areas/hollow-mountains/mountain_map.rs"]
mod mountain_map;
#[path = "../gameplay/areas/hollow-mountains/mountains.rs"]
mod mountains;

use mountain_map::COLUMNS;
use mountains::{clear, surface};
const MOUNTAIN_RETRY: &str = "";
const CHAPEL: &str = "";
mod chapters {
	pub const CHAPEL: bool = true;
}
#[path = "../gameplay/player/movement_audio.rs"]
mod movement_audio;
#[path = "../gameplay/player/motor.rs"]
mod motor;
#[path = "../gameplay/areas/chapel-of-light/chapel_map.rs"]
mod chapel_map;
#[path = "../gameplay/areas/colorless-valley/forest_map.rs"]
mod forest_map;
#[path = "../gameplay/areas/mirror-lake/lake_route.rs"]
mod lake_route;
const LAKE: &str = "lake";
const FOREST: &str = "forest";
const MOUNTAINS: &str = "mountains";
mod forgotten {
	pub fn walkable(_: f32, _: f32, _: bool) -> bool { unreachable!() }
	pub fn contact_surface(_: f32, _: f32, _: bool) -> crate::movement_audio::Surface {
		unreachable!()
	}
}
use std::collections::BTreeMap;

struct Game<'a> {
	values: BTreeMap<String, i32>,
	eye: [f32; 3],
	stride: [f32; 3],
	sprint: bool,
	solved: bool,
	columns: &'a [[f32; 5]],
}
impl Game<'_> {
	fn get(&self, key: &str) -> i32 {
		self.values.get(key).copied().unwrap_or((self.solved && key == "mountain.solved") as i32)
	}
	fn local_position(&self, key: &str) -> Option<[f32; 3]> {
		if key == "walker" { return Some(self.eye); }
		if key == "stride" { return Some(self.stride); }
		let i: usize = key.strip_prefix("mountain-column-")?.parse().ok()?;
		let [x, z, _, _, y] = self.columns[i];
		Some([x, y, z])
	}
	fn set(&mut self, key: &str, value: i32) {
		self.values.insert(key.into(), value);
	}
	fn scene(&self) -> &str { MOUNTAINS }
	fn step_seconds(&self) -> f32 { 1. / 60. }
	fn position(&mut self, key: &str, p: [f32; 3]) {
		assert_eq!(key, "walker");
		self.eye = p;
	}
	fn step(&mut self, dx: f32, dz: f32) -> motor::Motion {
		self.stride[0] += dx;
		self.stride[2] += dz;
		motor::update(self).unwrap()
	}
	fn visible(&mut self, _: &str, _: bool) {
		unreachable!()
	}
	fn tint(&mut self, _: &str, _: [f32; 4]) {
		unreachable!()
	}
	fn travel(&mut self, _: &str) {
		unreachable!()
	}
	fn save(&mut self) {
		unreachable!()
	}
	fn held(&self, key: &str) -> bool { key == "sprint" && self.sprint }
	fn pressed(&self, _: &str) -> bool { false }
	fn entered(&self, _: &str, _: &str) -> bool {
		unreachable!()
	}
	fn exited(&self, _: &str, _: &str) -> bool {
		unreachable!()
	}
}

mod hands {
	use super::*;
	pub const HANDS: &str = "";
	pub fn update(_: &mut Game<'_>, _: &motor::Motion) {
		unreachable!()
	}
	pub fn equip(_: &mut Game<'_>) {
		unreachable!()
	}
	pub fn reading(_: &Game<'_>) -> bool { false }
	pub fn defending(_: &Game<'_>) -> bool {
		unreachable!()
	}
}
mod inventory {
	use super::*;
	pub fn commit(_: &mut Game<'_>) {
		unreachable!()
	}
	pub fn clear_feedback(_: &mut Game<'_>) {
		unreachable!()
	}
	pub fn use_potions(_: &mut Game<'_>) -> bool {
		unreachable!()
	}
}
mod chapel {
	pub fn holding(_: &crate::Game<'_>) -> bool {
		unreachable!()
	}
}
mod paint_fx {
	pub fn update(_: &mut crate::Game<'_>) {
		unreachable!()
	}
}
mod encounter_ai {
	use super::*;
	pub const GOAT: () = ();
	pub enum Mode {
		Stagger,
		Warn,
	}
	pub struct Step {
		pub mode: Mode,
		pub pos: [f32; 2],
		pub attack_active: bool,
		pub attack_started: bool,
	}
	pub fn update(
		_: &mut Game<'_>,
		_: &(),
		_: [f32; 3],
		_: &motor::Motion,
		_: bool,
		_: bool,
		_: fn(f32, f32) -> bool,
	) -> Step {
		unreachable!()
	}
	pub fn reset(_: &mut Game<'_>, _: &(), _: bool) {
		unreachable!()
	}
	pub fn deflect(_: &mut Game<'_>, _: &()) {
		unreachable!()
	}
	pub fn deactivate(_: &mut Game<'_>, _: &()) {
		unreachable!()
	}
	pub fn stagger(_: &mut Game<'_>, _: &(), _: i32) {
		unreachable!()
	}
	pub fn contact(_: [f32; 2], _: [f32; 2], _: [f32; 3]) -> [f32; 2] {
		unreachable!()
	}
}

const SOLVED: Game<'static> = Game {
	solved: true, columns: COLUMNS, values: BTreeMap::new(),
	eye: [0.; 3], stride: [0.; 3], sprint: true,
};
const STEP: f32 = 0.35;

fn supported(points: &[(f32, f32)]) {
	for pair in points.windows(2) {
		let [(x, z), (u, v)] = pair else { unreachable!() };
		let n = ((u - x).hypot(v - z) / 0.08).ceil() as i32;
		let (mut a, mut b) = (*x, *z);
		for i in 1..=n {
			let t = i as f32 / n as f32;
			let (c, d) = (x + (u - x) * t, z + (v - z) * t);
			let h = surface(&SOLVED, a, b);
			let y = surface(&SOLVED, c, d);
			assert!(
				h > -1.
					&& y > -1. && (h - y).abs() <= STEP
					&& clear(&SOLVED, [a, h, b], c, d, h + STEP, true)
					&& clear(&SOLVED, [c, y, d], a, b, y + STEP, true),
				"blocked ({a},{b}) {h} -> ({c},{d}) {y}"
			);
			(a, b) = (c, d);
		}
	}
}

#[test]
fn fork_heights_match_baked_trail_and_lower_landing() {
	// Ridge01_10_102 and Ridge01_10_101 pass above part of the landing.
	for (x, z, h) in
		[(-19.50, -13.75, 11.867), (-20., -14.50, 11.904), (-18.6, -14.34, 11.836), (-15.17, -14.34, 11.13)]
	{
		let y = surface(&SOLVED, x, z);
		assert!((y - h).abs() < 0.08, "({x},{z}) {y}, expected {h}");
	}
}

#[test]
fn fork_is_reversible_from_both_paths() {
	for i in 0..=38 {
		let x = -23. + i as f32 * 0.2;
		supported(&[(x, -14.5), (x, -7.1)]);
	}
	supported(&[
		(-37.3, 0.9),
		(-38.48, -3.36),
		(-37., -7.3),
		(-33.81, -10.66),
		(-30., -12.46),
		(-25.55, -12.7),
		(-20.47, -11.37),
		(-17.4, -14.34),
	]);
	supported(&[
		(-19.2, 10.),
		(-18.2, 6.2),
		(-15.7, 3.3),
		(-11.8, 1.4),
		(-6.6, 0.3),
		(-2.4, -1.2),
		(-0.2, -3.4),
		(0.1, -5.8),
		(-1.5, -7.9),
		(-5., -9.4),
		(-14.8, -10.4),
		(-19.1, -10.8),
		(-17.4, -14.34),
	]);
}

#[test]
fn summit_approach_is_reversible_even_beside_the_first_torch() {
	supported(&[
		(-17.4, -14.34),
		(-22.79, -15.16),
		(-24.07, -18.74),
		(-22.87, -21.65),
		(-20.78, -23.2),
		(21.1, -23.2),
		(25.49, -24.37),
		(26.96, -25.63),
		(28.4, -29.55),
		(28.4, -33.2),
	]);
	for i in 0..=10 {
		let z = -24.5 - i as f32 * 0.15;
		supported(&[(25.55, z), (27.5, z), (27.5, -28.5)]);
	}
}

#[test]
fn bridges_gate_and_void_still_block() {
	let mut columns = COLUMNS.to_vec();
	columns[7][4] -= 1.4;
	let g = Game { solved: false, columns: &columns, ..SOLVED };
	assert!(!clear(&g, [-19.27, 12.07, -23.2], -19.2, -23.2, 12.07 + STEP, true));
	assert!(!clear(&g, [28.4, 14., -31.6], 28.4, -31.7, 14. + STEP, true));
	assert!(!clear(&g, [-16., 11.13, -14.83], -16., -14.91, 11.13 + STEP, true));
	assert!(!clear(&g, [24., 12.07, -25.5], 24., -26.5, 12.07 + STEP, true));
}

#[test]
fn trail_from_spawn_reaches_both_fork_entrances() {
	supported(&[
		(0., 56.2),
		(-3.1, 52.3),
		(-3.77, 48.4),
		(-1.95, 44.55),
		(-0.81, 42.92),
		(5.5, 42.9),
		(-0.8, 42.9),
		(-2.6, 40.52),
		(-7.55, 38.81),
		(-17.05, 37.6),
		(-22.44, 36.19),
		(-25.81, 33.96),
		(-27.17, 30.92),
		(-26.5, 27.01),
		(-23.28, 24.39),
		(-20.66, 23.87),
		(-15.6, 23.8),
		(10., 23.8),
		(14.8, 22.84),
		(18.24, 20.99),
		(20.26, 18.55),
		(20.81, 15.9),
		(19.85, 13.38),
		(17.35, 11.35),
		(13.26, 10.16),
		(9.25, 10.),
		(-19.2, 10.),
		(-24.63, 9.3),
		(-31.48, 6.51),
		(-35.22, 3.7),
		(-37.3, 0.9),
	]);
}

#[test]
fn summit_torch_blocks_entry_but_never_traps_a_player() {
	assert!(!clear(&SOLVED, [25.79, 13., -26.18], 25.79, -26.24, 13.6, true));
	assert!(clear(&SOLVED, [25.79, 13., -26.30], 25.79, -26.24, 13.6, true));
	supported(&[(25.79, -26.18), (26.55, -26.18), (26.55, -30.)]);
}

#[test]
fn no_long_steps_near_landing_perimeters() {
	for (left, north) in [(-24., -15.5), (23., -28.)] {
		let mut worst = (0., 0., 0., 0., 0.);
		for i in 0..125 {
			for j in 0..125 {
				let (x, z) = (left + i as f32 * 0.08, north + j as f32 * 0.08);
				let h = surface(&SOLVED, x, z);
				if h < 0. {
					continue;
				}
				for (a, b) in [(x + 0.08, z), (x, z + 0.08)] {
					let y = surface(&SOLVED, a, b);
					if y >= 0. && (y - h).abs() > worst.0 {
						worst = ((y - h).abs(), x, z, h, y);
					}
				}
			}
		}
		assert!(worst.0 <= STEP, "step height, x, z, start, end: {worst:?}");
	}
}


fn walking(x: f32, z: f32) -> Game<'static> {
	let y = surface(&SOLVED, x, z);
	assert!(y > -1., "unsupported start ({x},{z})");
	Game { eye: [x, y + 1.64, z], ..SOLVED }
}

#[test]
fn holding_up_at_the_outer_summit_shoulder_climbs_past_torch_bases() {
	for x in [25.55, 25.79, 26.1, 26.24] {
		let mut g = walking(x, -25.45);
		for _ in 0..86 {
			let m = g.step(0., -0.08);
			assert!(m.grounded, "airborne at {:?}", m.eye);
			for (a,b) in [(25.79, -26.76), (25.96, -28.98)] {
				assert!((m.eye[0]-a).hypot(m.eye[2]-b) >= 0.56);
			}
		}
		assert!(g.eye[2] < -29.8 && g.eye[0] > 26.5, "from {x} stopped at {:?}", g.eye);
	}
}

#[test]
fn oblique_fork_input_slides_toward_the_overlook() {
	let mut g = walking(-16., -14.8);
	for _ in 0..92 {
		let m = g.step(-0.024, -0.076);
		assert!(m.grounded, "airborne at {:?}", m.eye);
	}
	assert!(g.eye[0] < -19.8 && g.eye[2] < -15., "stopped at {:?}", g.eye);
}

#[test]
fn sprint_opens_on_long_bends_without_affecting_treads_guard_or_casting_banks() {
	for (x, z) in [(-15., 37.8), (19., 18.), (-8., -9.7)] {
		let mut g = walking(x,z);
		let m = g.step(0.08, 0.);
		assert!(m.eye[0] - x > 0.097, "slow at {x} {z}");
		g.sprint = false;
		let walk = g.step(0.08, 0.);
		assert!((walk.eye[0] - m.eye[0] - 3.2/60.).abs() < 0.001);
	}
	for (x,z) in [(-37., 0.), (26.9,-26.), (-15.53,23.8), (9.03,10.), (-20.78,-23.2)]
		.into_iter().chain(COLUMNS.iter().map(|c| (c[0], c[1]))) {
		let mut g = walking(x,z);
		let m = g.step(0.08,0.);
		assert!((m.eye[0] - x - 0.08).abs() < 0.0001, "drift at {x} {z}: {:?}", m.eye);
	}
}


#[test]
fn standing_against_the_old_wall_can_move_into_the_opening() {
	for (x, z) in [(25.55, -26.25), (25.79, -26.18), (25.5, -25.76), (26.29, -26.5)] {
		let mut g = walking(x, z);
		for _ in 0..82 {
			let m = g.step(0., -0.08);
			assert!(m.grounded, "airborne at {:?}", m.eye);
			assert!((m.eye[0]-25.79).hypot(m.eye[2]+26.76) >= 0.56);
		}
		assert!(g.eye[2] < -29.8, "from {x} {z} stopped at {:?}", g.eye);
	}
}
