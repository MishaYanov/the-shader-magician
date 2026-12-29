//! Run with rustc --edition 2024 --test tests/encounters.rs.
//! Replay the real encounter controller at the gameplay clock.
#![allow(dead_code)]
extern crate self as engine_script_sdk;
#[path = "../../Coding/Game Engine/crates/script-sdk/src/behavior.rs"]
pub mod behavior;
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
fn deer_flanks_a_visible_player_when_the_bed_blocks_its_hooves() {
	let mut g = Game::default();
	let mut actor = [5.81, 0., -5.15];
	let player = Motion { eye: [5.81, 1.64, -2.55], ..Default::default() };
	let safe = |x: f32, z: f32| (5.28..=7.03).contains(&x)
		&& (-5.65..=-1.65).contains(&z)
		&& !(x < 6.10 && (-4.45..=-4.02).contains(&z));
	for tick in 0..100 {
		let step = update(&mut g, &DEER, actor, &player, true, tick == 0, safe);
		assert!(safe(step.pos[0], step.pos[1]));
		if tick == 0 {
			assert_eq!(step.mode, Mode::Chase);
			assert!(step.pos[0] > actor[0]);
		}
		actor = [step.pos[0], 0., step.pos[1]];
		if step.attack_active && step.mode == Mode::Recover {
			assert!((actor[0] - player.eye[0]).hypot(actor[2] - player.eye[2]) <= 1.56);
			return;
		}
	}
	panic!("deer did not reach an open lane");
}

#[test]
fn horse_leads_a_crossing_before_the_tell_locks() {
	let mut g = Game::default();
	let actor = [-23.5, 0., -4.9];
	let mut player = Motion { eye: [-23.5, 1.64, -1.9], moving: true, sprinting: false };
	for _ in 0..10 {
		let step = update(&mut g, &HORSE, actor, &player, true, true, |_,_| true);
		assert_eq!(step.mode, Mode::Warn);
		player.eye[0] += 0.04;
	}
	let yaw = g.get("horse.ai.yaw") as f32 / 1000.;
	assert!(actor[0] + yaw.tan() * 3. > player.eye[0] + 0.35);
	// Losing sight freezes the intended line. Hidden movement cannot redirect it.
	let aim = g.get("horse.ai.target_x");
	player.eye[0] -= 2.;
	for _ in 0..8 {
		update(&mut g, &HORSE, actor, &player, false, false, |_,_| true);
		assert_eq!(g.get("horse.ai.target_x"), aim);
	}
}

#[test]
fn goat_takes_the_high_side_of_an_open_shelf_before_striking() {
	let mut g = Game::default();
	let mut actor = [-37.25, 0., -0.7];
	let player = Motion { eye: [-35.25, 1.64, -0.7], ..Default::default() };
	for _ in 0..18 {
		let step = update(&mut g, &GOAT, actor, &player, true, true, |_,_| true);
		assert_eq!(step.mode, Mode::Warn);
		actor = [step.pos[0], 0., step.pos[1]];
	}
	assert!(actor[2] < -0.94);
}

#[test]
fn goat_scrapes_into_the_open_shoulder_then_plants() {
	for side in [-1., 1.] {
		let mut g = Game::default();
		let mut actor = [-37.25, 0., -0.7];
		let player = Motion { eye: [-37.25, 1.64, 1.3], ..Default::default() };
		let safe = |x: f32, _: f32| (x + 37.25) * side > -0.44;
		for tick in 0..60 {
			let step = update(&mut g, &GOAT, actor, &player, true, true, safe);
			assert_eq!(step.mode, Mode::Warn);
			if tick > 18 {
				assert_eq!(step.pos, [actor[0], actor[2]]);
				assert!((actor[0] + 37.25) * side > 0.19);
			}
			actor = [step.pos[0], 0., step.pos[1]];
		}
	}
}

#[test]
fn heard_footsteps_move_the_search_point_without_renewing_line_of_sight() {
	let mut g = Game::default();
	let actor = [5.81, 0., -3.42];
	let mut player = Motion { eye: [5.81, 1.64, 0.58], ..Default::default() };
	update(&mut g, &DEER, actor, &player, true, true, |_,_| true);
	player.moving = true;
	player.sprinting = true;
	player.eye[0] = 5.4;
	update(&mut g, &DEER, actor, &player, false, false, |_,_| true);
	assert_eq!(g.get("deer.ai.last_x"), 5400);
	assert_eq!(g.get("deer.ai.lost"), 1);
	player.eye[0] = 6.2;
	player.moving = false;
	for _ in 1..60 {
		update(&mut g, &DEER, actor, &player, false, false, |_,_| true);
	}
	assert_eq!(g.get("deer.ai.last_x"), 5400);
	assert_eq!(g.get("deer.ai.mode"), Mode::Search as i32);
}

#[test]
fn horse_carries_through_a_clean_jump_instead_of_braking_for_a_hit() {
	let mut g = Game::default();
	let mut actor = [-23.5, 0., -4.9];
	let mut player = Motion { eye: [-23.5, 1.64, -2.9], ..Default::default() };
	for tick in 0..123 {
		if tick == 72 {
			player.eye[1] += 0.94;
		}
		let step = update(&mut g, &HORSE, actor, &player, true, true, |_,_| true);
		actor = [step.pos[0], 0., step.pos[1]];
	}
	assert!(actor[2] > player.eye[2] + 3.);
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
const SEALS: [&str; 3] = ["crown", "cloak", "flower"];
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
fn valley_crosshair_respects_the_statue_and_nearby_buckets_before_distant_seals() {
	let mut g = Game::default();
	g.position(SEALS[1], [0., 2.13, -8.82]);
	g.position(SEALS[2], [1.23, 2.13, -8.78]);
	let mut walker = Motion { eye: [2.4, 1.64, 0.2], ..Default::default() };
	assert_eq!(combat::target(&g, &walker, 1<<4), 4);
	assert_eq!(combat::target(&g, &walker, (1<<4) | 1), 0);
	walker.eye = [0., 1.64, 3.5];
	assert_eq!(combat::target(&g, &walker, 1<<4), -1);
	walker.eye = [0., 1.64, 7.];
	assert_eq!(combat::target(&g, &walker, 1<<5), -1);
}

#[test]
fn casting_behind_patrol_draws_attention_only_in_clear_view() {
	for (sight, expected) in [(false, Mode::Patrol), (true, Mode::Investigate)] {
		let mut g = Game::default();
		g.set("stream.active", 1);
		let m = Motion {
			eye: [5.81, 1.64, -6.0],
			..Default::default()
		};
		let step = update(
			&mut g,
			&DEER,
			[5.81, 0., -3.42],
			&m,
			sight,
			false,
			|_, _| true,
		);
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
		(&DEER, 5.81, -3.42, 1.56, 1.8),
		(&HORSE, -23.5, -4.9, 1.70, 2.15),
		(&GOAT, -37.25, -0.7, 1.32, 1.8),
	] {
		let mut g = Game::default();
		let mut actor = [x, 0., z];
		let player = Motion {
			eye: [x, 1.64, z + 2.],
			..Default::default()
		};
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

#[test]
fn ward_deflects_once_then_leaves_a_full_counter_window() {
	for (profile, name, x, z, absorbed) in [
		(&HORSE, "horse", -23.5, -4.9, 12),
		(&GOAT, "goat", -37.25, -0.7, 15),
	] {
		let mut g = Game::default();
		let mut actor = [x, 0., z];
		let player = Motion {
			eye: [x, 1.64, z + 2.],
			..Default::default()
		};
		let mut blocked = false;
		for _ in 0..110 {
			let step = update(&mut g, profile, actor, &player, true, true, |_, _| true);
			actor = [step.pos[0], 0., step.pos[1]];
			if step.attack_active && step.mode == Mode::Recover {
				g.set("ward.absorbed", absorbed);
				encounter_ai::deflect(&mut g, profile);
				g.set("player.invuln", 48);
				blocked = true;
				break;
			}
		}
		assert!(blocked);
		assert_eq!(g.get(&format!("{name}.ai.mode")), Mode::Stagger as i32);
		for tick in 1..=138 {
			g.set("player.invuln", (48_i32 - tick).max(0));
			let step = update(&mut g, profile, actor, &player, true, true, |_, _| false);
			assert!(!step.attack_active && !step.attack_started);
			assert_eq!(step.pos, [actor[0], actor[2]]);
			assert_eq!(
				step.mode,
				match tick {
					1..=17 => Mode::Stagger,
					18..=137 => Mode::Recover,
					_ => Mode::Chase,
				}
			);
			if tick == 6 {
				encounter_ai::deflect(&mut g, profile);
			}
		}
		assert_eq!(
			update(&mut g, profile, actor, &player, true, true, |_, _| true).mode,
			Mode::Warn
		);
	}
}

#[test]
fn ward_immediately_opens_space_and_keeps_the_attacker_facing_the_player() {
	for (profile, name, x, z, absorbed, clearance) in [
		(&HORSE, "horse", -23.5, -4.9, 12, 2.18),
		(&GOAT, "goat", -37.25, -0.7, 15, 1.82),
	] {
		for wall in [false, true] {
			let mut g = Game::default();
			let mut actor = [x, 0., z];
			let player = Motion {
				eye: [x, 1.64, z + 1.25],
				..Default::default()
			};
			encounter_ai::reset(&mut g, profile, true);
			g.set(&format!("{name}.ai.mode"), Mode::Recover as i32);
			g.set(&format!("{name}.ai.timer"), 120);
			g.set("ward.absorbed", absorbed);
			encounter_ai::deflect(&mut g, profile);
			let mut last_speed = 0.12;
			for tick in 1..=18 {
				g.set("player.invuln", 48 - tick);
				let step = update(&mut g, profile, actor, &player, true, false, |_, nz| {
					!wall || nz >= z - 0.30
				});
				let retreat = actor[2] - step.pos[1];
				assert!(retreat >= 0. && retreat <= last_speed + 0.0001);
				if tick == 1 {
					assert!(retreat > 0.05, "no initial recoil for {name}");
				}
				last_speed = retreat;
				assert!(!step.attack_active && !step.attack_started);
				assert_eq!(g.get(&format!("{name}.ai.yaw")), 0);
				assert!(!wall || step.pos[1] >= z - 0.30);
				actor = [step.pos[0], 0., step.pos[1]];
			}
			if wall {
				assert!(actor[2] < z - 0.15);
			} else {
				assert!((player.eye[2] - actor[2] - clearance).abs() < 0.002);
				assert!(last_speed < 0.01);
			}
			assert_eq!(g.get(&format!("{name}.ai.timer")), 120);
		}
	}
}

#[test]
fn terra_keeps_its_own_timing_after_an_earlier_block() {
	let mut g = Game::default();
	encounter_ai::reset(&mut g, &GOAT, true);
	g.set("ward.absorbed", 15);
	encounter_ai::stagger(&mut g, &GOAT, 60);
	let actor = [-37.25, 0., -0.7];
	let player = Motion {
		eye: [-37.25, 1.64, 0.55],
		..Default::default()
	};
	for tick in 1..=120 {
		g.set("player.invuln", (48_i32 - tick).max(0));
		let step = update(&mut g, &GOAT, actor, &player, true, true, |_, _| true);
		if tick <= 60 {
			assert_eq!(step.pos, [actor[0], actor[2]]);
		}
		assert_eq!(
			step.mode,
			match tick {
				1..=59 => Mode::Stagger,
				60..=119 => Mode::Recover,
				_ => Mode::Chase,
			}
		);
	}
}

#[test]
fn visible_stream_breaks_concealment_only_if_sustained_nearby() {
	for (profile, name, x, z) in [
		(&DEER, "deer", 5.81, -3.42),
		(&HORSE, "horse", -23.5, -4.9),
		(&GOAT, "goat", -37.25, -0.7),
	] {
		for (duration, sight, height, distance, expected) in [
			(5, true, 1.02, 4.1, false),
			(24, false, 1.02, 4.1, false),
			(24, true, 4.5, 4.1, false),
			(24, true, 1.02, 6.3, false),
			(24, true, 1.02, 4.1, true),
		] {
			let mut g = Game {
				button: "crouch",
				..Default::default()
			};
			let mut actor = [x, 0., z];
			let player = Motion {
				eye: [x, height, z - distance],
				..Default::default()
			};
			for tick in 0..24 {
				g.set("stream.active", i32::from(tick < duration));
				let step = update(&mut g, profile, actor, &player, sight, false, |_, _| true);
				actor = [step.pos[0], 0., step.pos[1]];
				assert!(!step.attack_started && !step.attack_active);
			}
			assert_eq!(
				g.get(&format!("{name}.ai.aggro")) == 1,
				expected,
				"{name} {duration} ticks at {distance} m"
			);
		}
	}
}

#[test]
fn late_crossing_cannot_redirect_a_charge_behind_the_animals_back() {
	let mut g = Game::default();
	let actor = [5.81, 0., -3.42];
	let mut player = Motion {
		eye: [5.81, 1.64, -1.42],
		..Default::default()
	};
	let tick = |g: &mut Game<'_>, m: &Motion| update(g, &DEER, actor, m, true, true, |_, _| true);
	for _ in 0..30 {
		assert_eq!(tick(&mut g, &player).mode, Mode::Warn);
	}
	player.eye[2] = -5.42;
	tick(&mut g, &player);
	let locked_yaw = g.get("deer.ai.yaw") as f32 / 1000.;
	for _ in 0..30 {
		tick(&mut g, &player);
	}
	assert_eq!(g.get("deer.ai.yaw"), (locked_yaw * 1000.).round() as i32);
	let launch = tick(&mut g, &player);
	assert!(launch.attack_active && launch.pos[1] > actor[2]);
	let heading = (launch.pos[0] - actor[0]).atan2(launch.pos[1] - actor[2]);
	assert!((heading - locked_yaw).abs() < 0.002);
}

#[test]
fn a_dodged_charge_plants_then_turns_without_running_straight_back() {
	let mut g = Game::default();
	let mut actor = [5.81, 0., -3.42];
	let mut player = Motion {
		eye: [5.81, 1.64, -1.42],
		..Default::default()
	};
	let mut missed = false;
	for tick in 0..100 {
		if tick == 31 {
			player.eye[0] += 1.6;
		}
		let step = update(&mut g, &DEER, actor, &player, true, tick == 0, |_, _| true);
		actor = [step.pos[0], 0., step.pos[1]];
		if step.mode == Mode::Recover {
			missed = true;
			break;
		}
	}
	assert!(missed && actor[2] > 0.5);
	// Graze the flank during the skid, then move to sampling distance.
	player.eye[2] = actor[2];
	for tick in 0..90 {
		if tick == 12 {
			player.eye[2] -= 4.;
		}
		let step = update(&mut g, &DEER, actor, &player, true, false, |_, _| true);
		assert_eq!(step.mode, Mode::Recover);
		assert!(!step.attack_active);
		if tick < 18 {
			assert_eq!(step.pos, [actor[0], actor[2]]);
		} else {
			let gap = |x: f32, z: f32| (x - player.eye[0]).hypot(z - player.eye[2]);
			assert!(gap(step.pos[0], step.pos[1]) >= gap(actor[0], actor[2]) - 0.0001);
		}
		actor = [step.pos[0], 0., step.pos[1]];
	}
	assert!((actor[0] - 5.81).abs() > 0.6);
	assert!(g.get("deer.ai.yaw").abs() > 2000);
	// Slip behind cover just as the animal finishes recovering.
	for tick in 0..30 {
		let step = update(&mut g, &DEER, actor, &player, tick < 28, false, |_, _| true);
		actor = [step.pos[0], 0., step.pos[1]];
		assert!(!step.attack_active);
	}
	assert_eq!(g.get("deer.ai.mode"), Mode::Search as i32);
	assert_eq!(g.get("deer.ai.aggro"), 0);
}

#[test]
fn backing_off_after_contact_never_switches_to_the_baked_half_turn() {
	let mut g = Game::default();
	g.position(garden::DEER, [5.81, 0.035, -3.42]);
	g.set("deer.hp", 30);
	g.set("player.hp", 100);
	g.set("chroma_unlocked", 1);
	g.set("deer.struck", 1);
	g.set("deer.ai.mode", Mode::Recover as i32);
	g.set("deer.ai.timer", 118);
	g.set("deer.ai.enabled", 1);
	let player = Motion { eye: [5.81, 1.64, -2.32], ..Default::default() };
	garden::step(&mut g, &player);
	assert!(g.local_position(garden::DEER).unwrap()[2] < -3.42);
	assert_eq!(g.get("garden.pose"), 1);
}

#[test]
fn stream_breaks_the_cloud_but_cannot_pin_the_deer() {
	let mut g = Game::default();
	g.position(garden::DEER, [5.81, 0.035, -3.42]);
	g.set("deer.hp", 30);
	g.set("player.hp", 100);
	g.set("chroma_unlocked", 1);
	g.set("stream.active", 1);
	g.set("stream.hit", 1);
	let player = Motion {
		eye: [5.81, 1.64, -1.42],
		..Default::default()
	};
	for tick in 1..=180 {
		garden::step(&mut g, &player);
		if tick == 60 || tick == 120 {
			assert_eq!(g.get("deer.hp"), 30 - tick / 6);
			assert!(g.get("deer.stun") > 0);
		}
	}
	assert_eq!(g.get("player.hp"), 85);
	assert_eq!(g.get("deer.dead"), 1);
	assert_eq!(g.get("deer.ai.enabled"), -1);
	assert_eq!(g.get("garden.pose"), 6);
}

#[test]
fn worn_down_animal_holds_back_then_can_still_retaliate() {
	for (profile, name, x, z, low_hp) in [
		(&DEER, "deer", 5.81, -3.42, 10),
		(&HORSE, "horse", -23.5, -4.9, 13),
		(&GOAT, "goat", -37.25, -0.7, 16),
	] {
		let mut g = Game::default();
		g.set(&format!("{name}.hp"), low_hp);
		let mut actor = [x, 0., z];
		let mut player = Motion {
			eye: [x, 1.64, z + 2.],
			..Default::default()
		};
		let mut openings = 0;
		let mut attacks = 0;
		for _ in 0..400 {
			let step = update(&mut g, profile, actor, &player, true, true, |_, _| true);
			if step.attack_started {
				attacks += 1;
			}
			if step.mode == Mode::Recover {
				if openings == 0 {
					player.eye[2] = step.pos[1] + 4.;
				} else if attacks == 1 {
					assert_eq!(step.pos, [actor[0], actor[2]]);
				}
				openings += 1;
			}
			actor = [step.pos[0], 0., step.pos[1]];
		}
		assert_eq!(attacks, 2, "{name}");
		assert!(openings >= 120);
	}
}


// Turning a corner early should buy a real escape. Brief concealment and
// late sidesteps must not cancel or redirect an already committed charge.
#[test]
fn quiet_cover_breaks_the_windup_only_before_commitment() {
	for (profile, name, x, z, windup) in [
		(&DEER, "deer", 5.81, -3.42, 60),
		(&HORSE, "horse", -23.5, -4.9, 72),
		(&GOAT, "goat", -37.25, -0.7, 66),
	] {
		for (covered, noisy) in [(12, false), (11, false), (12, true), (0, false)] {
			let mut g = Game::default();
			let mut player = Motion { eye: [x, 1.64, z + 2.], ..Default::default() };
			let actor = [x, 0., z];
			for tick in 0..=windup - 30 {
				let visible = tick <= windup - 30 - covered;
				player.moving = !visible && noisy;
				let s = update(&mut g, profile, actor, &player, visible, tick == 0, |_, _| true);
				assert!(!s.attack_active);
			}
			if covered == 12 && !noisy {
				assert_eq!(g.get(&format!("{name}.ai.mode")), Mode::Search as i32);
				assert_eq!(g.get(&format!("{name}.ai.aggro")), 0);
				assert_eq!(g.get(&format!("{name}.ai.alert")), 0);
			} else {
				let target = g.get(&format!("{name}.ai.target_x"));
				player.eye[0] += 2.;
				for _ in 0..30 {
					update(&mut g, profile, actor, &player, false, false, |_, _| true);
				}
				assert_eq!(g.get(&format!("{name}.ai.mode")), Mode::Attack as i32);
				assert_eq!(g.get(&format!("{name}.ai.target_x")), target);
			}
		}
	}
}

#[test]
fn a_clean_miss_changes_the_next_run_in_without_stealing_counter_time() {
	for (profile, name, x, z, windup) in [
		(&DEER, "deer", 5.81, -3.42, 60),
		(&HORSE, "horse", -23.5, -4.9, 72),
		(&GOAT, "goat", -37.25, -0.7, 66),
	] {
		for side in [-1., 1.] {
			let mut g = Game::default();
			let mut actor = [x, 0., z];
			let mut player = Motion { eye: [x, 1.64, z + 2.], ..Default::default() };
			for tick in 0..=windup + 60 {
				if tick == windup - 20 {
					player.eye[0] += side * 2.4;
				}
				let s = update(&mut g, profile, actor, &player, true, tick == 0, |_, _| true);
				actor = [s.pos[0], 0., s.pos[1]];
				if s.mode == Mode::Recover {
					break;
				}
			}
			assert_eq!(g.get(&format!("{name}.ai.slip")), side as i32);
			let pivot = actor;
			let mut bend = 0_f32;
			for tick in 1..=120 {
				let safe = |px: f32, _: f32| (px - x) * side > -0.3;
				let s = update(&mut g, profile, actor, &player, true, false, safe);
				assert!(safe(s.pos[0],s.pos[1]));
				assert!(!s.attack_active && !s.attack_started);
				assert_eq!(s.mode, if tick < 120 { Mode::Recover } else { Mode::Chase });
				if tick <= 18 { assert_eq!(s.pos, [pivot[0], pivot[2]]); }
				if tick <= 90 {
					let gap = |x: f32, z: f32| (x - player.eye[0]).hypot(z - player.eye[2]);
					assert!(gap(s.pos[0], s.pos[1]) >= gap(pivot[0], pivot[2]) - 0.0001);
				}
				let transverse = (s.pos[0]-pivot[0])*(player.eye[2]-pivot[2])
					- (s.pos[1]-pivot[2])*(player.eye[0]-pivot[0]);
				bend = bend.max(transverse.abs());
				actor = [s.pos[0], 0., s.pos[1]];
			}
			assert!(bend > 0.22, "straight back along the player line for {name}");
			encounter_ai::deactivate(&mut g, profile);
			assert_eq!(g.get(&format!("{name}.ai.slip")), 0);
		}
	}
}

#[test]
fn horse_can_turn_off_the_north_edge_of_the_logging_track_after_a_dodge() {
	// Native Forest feint replay. The player doubled back to the left.
	let mut actor = [-22.388235, 0., 0.97597915];
	let player = Motion { eye: [-23.985, 1.64, 0.168], ..Default::default() };
	let mut g = Game::default();
	encounter_ai::reset(&mut g, &HORSE, true);
	g.set("horse.ai.mode", Mode::Recover as i32);
	g.set("horse.ai.timer", 30);
	g.set("horse.ai.aggro", 1);
	g.set("horse.ai.slip", -1);
	for _ in 0..30 {
		let step = update(&mut g, &HORSE, actor, &player, true, false, |x, z| {
			(x + 23.5).abs() <= 1.15 && (-7.9..=2.2).contains(&z)
		});
		assert!(!step.attack_active);
		assert!((step.pos[0] + 23.5).hypot(step.pos[1] + 4.9) <= 6.);
		assert!((step.pos[0] + 23.985).hypot(step.pos[1] - 0.168) > 1.49);
		actor = [step.pos[0], 0., step.pos[1]];
	}
	assert!(actor[2] < 0.52, "horse pinned to track edge at {actor:?}");
}

#[test]
fn retry_clears_pending_jump_and_vertical_speed() {
	let mut g = Game::default();
	g.set("garden.ready", 1);
	g.set("player.hp", -1);
	g.set("motor.jump", 4);
	g.set("motor.vy", 400);
	assert!(!combat::prepare(&mut g));
	assert_eq!(g.get("motor.jump"), 0);
	assert_eq!(g.get("motor.vy"), 0);
}

#[test]
fn spared_deer_crosses_the_opening_in_view_of_the_last_paint_shot() {
	// Native solution replay. At the third impact the player looks north.
	let mut g = Game::default();
	g.set("valley_solved", 1);
	g.set("player.hp", 100);
	g.position(garden::DEER, [5.179, 0.035, -3.746]);
	garden::deactivate(&mut g);
	let m = Motion { eye: [0.237, 1.64, -5.33], ..Default::default() };
	let mut previous = g.world[garden::DEER];
	let mut crossed = false;
	let mut on_screen = 0;
	for tick in 1..=860 {
		// Thirty ticks of brushwork, then ten metres of colour per second.
		let radius = ((tick - 31) as f32 / 6.).clamp(0., 40.);
		g.position(WAVE, [radius, 0., 1.]);
		if radius > 22. {
			g.set("valley.gate", 1);
		}
		garden::step(&mut g, &m);
		let [x, _, z] = g.world[garden::DEER];
		assert!((x - previous[0]).hypot(z - previous[2]) < 0.07, "jump at {tick}");
		if radius < 6.5 {
			assert_eq!(g.world[garden::DEER], previous);
		}
		if g.get("valley.gate") == 0 {
			assert!(z > -8.15, "walked through a shut gate");
		}
		if tick < 280 && z < -7. && (x - m.eye[0]).abs() < 1.45 {
			on_screen += 1;
			if previous[0] > m.eye[0] && x <= m.eye[0] && z > -8.8 {
				crossed = true;
			}
		}
		previous = [x, 0.035, z];
	}
	assert!(crossed && on_screen > 55, "deer missed the gate view for the live solve");
	assert_eq!(g.get("player.hp"), 100);
	assert_eq!(g.get("garden.pose"), 5);
	assert_eq!(g.world[garden::DEER], [-0.65, 0.035, -21.1]);
}

#[test]
fn a_hit_leaves_an_opening_that_changes_with_the_players_response() {
	for (profile, name, x, z, hit) in [
		(&DEER, "deer", 5.81, -3.42, "deer.struck"),
		(&HORSE, "horse", -23.5, -4.9, "horse.hit"),
		(&GOAT, "goat", -37.25, -0.7, "goat.hit"),
	] {
		let play = |beam: bool, landed: bool, hidden: bool| {
			let mut g = Game::default();
			encounter_ai::reset(&mut g, profile, true);
			g.set(&format!("{name}.ai.mode"), Mode::Recover as i32);
			g.set(&format!("{name}.ai.timer"), 120);
			g.set(&format!("{name}.ai.aggro"), 1);
			g.set(hit, 1);
			let mut actor = [x, 0., z];
			let player = Motion { eye: [x, 1.64, z + 1.05], ..Default::default() };
			for tick in 1..=120 {
				g.set("stream.active", i32::from(beam && tick > 36));
				let shot = landed && tick > 36;
				let step = update(&mut g, profile, actor, &player, !hidden || tick <= 36, shot,
					|a, b| (a - x).abs() <= 1.15 && (b - z).abs() <= 2.7);
				assert!(!step.attack_active && !step.attack_started);
				assert!((actor[0] - step.pos[0]).hypot(actor[2] - step.pos[1]) < 0.05);
				assert!((step.pos[0] - x).abs() <= 1.15);
				actor = [step.pos[0], 0., step.pos[1]];
			}
			[actor[0] - x, actor[2] - z]
		};
		let held = play(false, false, false);
		let hit = play(true, true, false);
		let missed = play(true, false, false);
		let hidden = play(false, false, true);
		assert!(hit[1] < hidden[1] - 0.28, "{name} ignored a counter hit");
		assert!(hit[0].abs() < 0.01 && hidden[0].abs() < 0.01);
		if name == "horse" {
			assert!(held[1] < hit[1] - 0.3, "horse needs a longer runway");
		} else {
			assert!(held[0].abs() > 0.52, "{name} should change angle");
		}
		assert!(missed[0].abs() > 0.52, "{name} should cut off the missed beam");
		assert!((missed[0] - held[0]).hypot(missed[1] - held[1]) > 0.35);
	}
}

#[test]
fn doubling_back_before_the_animal_sets_its_feet_changes_the_next_angle() {
	for (profile, name, x, z, hit) in [
		(&DEER, "deer", 5.81, -3.42, "deer.struck"),
		(&HORSE, "horse", -23.5, -4.9, "horse.hit"),
		(&GOAT, "goat", -37.25, -0.7, "goat.hit"),
	] {
		for side in [-1., 1.] {
			for cover in [false, true] {
				let mut g = Game::default();
				encounter_ai::reset(&mut g, profile, true);
				g.set(&format!("{name}.ai.mode"), Mode::Recover as i32);
				g.set(&format!("{name}.ai.timer"), 80);
				g.set(&format!("{name}.ai.aggro"), 1);
				g.set(hit, 1);
				let mut actor = [x, 0., z];
				let mut player = Motion { eye: [x, 1.64, z + 2.28], ..Default::default() };
				for tick in 0..80 {
					player.moving = tick <= 16;
					if player.moving {
						player.eye[0] += if tick < 5 { -0.045 * side } else { 0.045 * side };
					}
					let step = update(&mut g, profile, actor, &player, !cover || tick < 5, false,
						|_, _| true);
					assert!(!step.attack_active && !step.attack_started);
					assert!((step.pos[0] - actor[0]).hypot(step.pos[1] - actor[2]) < 0.05);
					actor = [step.pos[0], 0., step.pos[1]];
				}
				if cover {
					assert_eq!(actor, [x, 0., z]);
				} else {
					assert!((actor[0] - x) * side > 0.55, "{name} ignored the change of direction");
				}
			}
		}
	}
}

#[test]
fn advancing_tell_commits_then_a_dodge_counter_buys_half_a_second_once() {
	for (profile, name, x, z) in [
		(&DEER, "deer", 5.81, -3.42),
		(&HORSE, "horse", -23.5, -4.9),
		(&GOAT, "goat", -37.25, -0.7),
	] {
		for (fire_at, expected) in [(0, 120), (16, 150), (88, 120)] {
			let mut actor = [x, 0., z];
			let mut g = Game::default();
			let mut player = Motion { eye: [x, 1.64, z + 4.4], ..Default::default() };
			let mut footwork = 0.;
			let mut opening = 0;
			for tick in 0..370 {
				let warn = g.get(&format!("{name}.ai.mode")) == Mode::Warn as i32;
				let locked = warn && g.get(&format!("{name}.ai.timer")) <= 30;
				if locked { player.eye[0] += 0.053; }
				let fire = fire_at > 0 && opening >= fire_at;
				g.set("stream.active", i32::from(fire));
				let s = update(&mut g, profile, actor, &player, true, tick == 0 || fire, |_, _| true);
				let step = (s.pos[0] - actor[0]).hypot(s.pos[1] - actor[2]);
				if warn {
					assert!(step < 0.035);
					if locked { assert_eq!(step, 0.); }
					footwork += step;
				}
				if opening > 0 {
					assert!(!s.attack_active && !s.attack_started);
					if s.mode == Mode::Chase { break; }
				}
				if s.mode == Mode::Recover {
					if opening == 0 { assert_ne!(g.get(&format!("{name}.ai.slip")), 0); }
					opening += 1;
				}
				actor = [s.pos[0], 0., s.pos[1]];
			}
			assert!(footwork > 0.18, "{name} did not gather");
			assert_eq!(opening, expected, "{name} counter at {fire_at}");
		}
	}
}

#[test]
fn a_wounded_goat_holds_the_ramp_shoulder_under_sustained_fire() {
	// Headless lethal approach. The first headbutt landed seven ticks ago.
	let mut actor = [-36.565, 10.23, 1.263];
	let player = Motion { eye: [-35.989906, 11.0331135, 2.7572722], ..Default::default() };
	let mut g = Game::default();
	encounter_ai::reset(&mut g, &GOAT, true);
	g.set("goat.ai.mode", Mode::Recover as i32);
	g.set("goat.ai.timer", 113);
	g.set("goat.hit", 1);
	g.set("stream.active", 1);
	let ramp = |x: f32, z: f32| z <= 0.56 || (x + 38. - 0.65 * z).abs() <= 1.4;
	for tick in 119..300 {
		g.set("goat.hp", 50 - tick / 6);
		let s = update(&mut g, &GOAT, actor, &player, true, true, ramp);
		actor = [s.pos[0], actor[1], s.pos[1]];
		assert!(ramp(actor[0], actor[2]));
		assert!(actor[2] > 0.56, "retreated onto the deck at {tick}: {actor:?}");
	}
	let offset = (actor[0] + 38. - 0.65 * actor[2]).abs();
	assert!(offset > 0.55, "goat blocked the centre of the approach");
	assert_eq!(g.get("goat.ai.mode"), Mode::Attack as i32);
}

#[test]
fn impact_without_sight_turns_the_stag_to_the_bucket_only() {
	let mut g = Game::default();
	g.set("fps.left", 30);
	g.set("fx.shot", 16);
	let walker = Motion { eye: [1., 1.64, -3.], ..Default::default() };
	let step = update(&mut g, &DEER, [5.81, 0., -3.42], &walker, false, false, |_,_| true);
	assert_eq!(step.mode, Mode::Investigate);
	assert_eq!(g.get("deer.ai.last_x"), 6420);
	assert_eq!(g.get("deer.ai.aggro"), 0);
}

#[test]
fn contact_lost_at_a_boundary_reengages_only_on_a_clear_lane() {
	let mut g = Game::default();
	let mut actor = [5.81, 0., -3.42];
	let mut walker = Motion { eye: [1., 1.64, -3.42], ..Default::default() };
	let mut edge = false;
	for tick in 0..75 {
		let step = update(&mut g, &DEER, actor, &walker, true, tick == 0, |x,_| x >= 4.);
		assert!(step.pos[0] >= 4.);
		assert!(!step.attack_active);
		edge |= step.mode == Mode::Threat;
		actor = [step.pos[0],0.,step.pos[1]];
	}
	assert!(edge);
	walker.eye[0] = 4.5;
	for _ in 0..10 {
		let step = update(&mut g, &DEER, actor, &walker, true, false, |x,_| x >= 4.);
		if step.mode == Mode::Warn { return; }
		actor = [step.pos[0],0.,step.pos[1]];
	}
	panic!("no new warning after returning to the lane");
}

#[test]
fn provocation_at_the_gate_draws_the_stag_across_the_apron() {
	let mut g = Game::default();
	g.position(garden::DEER,[5.81,0.035,-3.42]);
	g.set("chroma_unlocked",1);
	g.set("player.hp",100);
	g.set("deer.hp",30);
	let walker = Motion { eye:[0.42,1.64,-5.9], ..Default::default() };
	for t in 0..260 {
		g.set("stream.hit",i32::from(t==0));
		garden::step(&mut g,&walker);
	}
	assert!(g.world[garden::DEER][0] < 2.85);
	assert!(g.get("player.hp") < 100, "{:?}", g.values);
}

#[test]
fn crowding_triggers_a_rapid_decision_but_the_full_warning() {
	for (profile,x,z,ticks) in [
		(&DEER,5.81,-3.42,60), (&GOAT,-37.25,-0.7,66), (&HORSE,-23.5,-4.9,72)
	] {
		let mut g = Game::default();
		let walker = Motion { eye:[x,1.64,z+1.5], ..Default::default() };
		let mut actor = [x,0.,z];
		let mut warnings = 0;
		for t in 0..90 {
			let step = update(&mut g, profile, actor, &walker, true, false, |_,_| true);
			if step.mode == Mode::Warn { warnings += 1; }
			if t == 8 { assert!(warnings > 0); }
			if step.attack_started { break; }
			actor = [step.pos[0],0.,step.pos[1]];
		}
		assert_eq!(warnings, ticks);
	}
}

#[test]
fn provoked_stag_can_respond_beside_the_statue_instead_of_freezing() {
	let mut g = Game::default();
	g.position(garden::DEER,[3.15,0.035,-4.0]);
	g.set("chroma_unlocked",1);
	g.set("player.hp",100);
	g.set("deer.hp",30);
	let walker = Motion { eye:[2.2,1.64,1.65], ..Default::default() };
	let mut hits = 0;
	let mut last = 100;
	for tick in 0..420 {
		g.set("stream.hit",i32::from(tick==0));
		g.set("player.invuln",(g.get("player.invuln")-1).max(0));
		garden::step(&mut g,&walker);
		let [x,_,z] = g.world[garden::DEER];
		assert!(!(x>3.15 && z> -2.55), "clipped planter {x} {z}");
		if g.get("player.hp") < last {
			assert!(g.get("deer.ai.mode")==Mode::Recover as i32);
			last = g.get("player.hp");
			hits += 1;
		}
	}
	assert!(hits >= 2,"expected repeatable contact, got {hits} hits");
}

#[test]
fn sprinting_back_from_the_red_pail_cannot_put_the_camera_inside_the_stag() {
    let mut g = Game::default();
    g.position(garden::DEER, [5.81, 0.035, -3.42]);
    for (key, value) in [("deer.hp",30),("player.hp",85),("chroma_unlocked",1),
        ("deer.struck",1),("deer.ai.mode",Mode::Recover as i32),
        ("deer.ai.timer",118),("deer.ai.enabled",1)] {
        g.set(key,value);
    }
    for i in 0..33 {
        let player = Motion { eye: [5.81,1.64,-1.82-i as f32*0.08], moving:true, sprinting:true };
        let before = g.world[garden::DEER];
        garden::step(&mut g,&player);
        let [x,_,z] = g.world[garden::DEER];
        let gap = (player.eye[0]-x).hypot(player.eye[2]-z);
        assert!(gap > 1.45,"step {i} leaves only {gap} m");
        assert!((x-before[0]).hypot(z-before[2]) <= 0.135,"teleport");
        assert_eq!(g.get("player.hp"),85);
    }
}
