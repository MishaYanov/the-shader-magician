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
		(&DEER, 5.81, -3.42, 1.08, 1.8),
		(&HORSE, -23.5, -4.9, 1.35, 2.15),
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
		assert_eq!(step.pos, [actor[0], actor[2]]);
	}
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
