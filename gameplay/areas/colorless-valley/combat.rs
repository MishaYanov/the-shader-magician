//! Valley encounter state is speculative until the statue is restored.
use crate::{NULL, PALETTE, garden::DEER, motor::Motion};
use engine_script_sdk::Game;
// Player rejects requests for the current scene. A one-tick handoff
// reinstalls the original camera, colliders, puzzle materials and actors.
pub const RETRY: &str = "eb1807d4-af54-40c6-99ec-f51b928bdb55";
const PARK: [f32; 3] = [0., -120., 0.];
const LAMP: &str = "f39b2d18-0001-5fac-9ac6-17bcb1933649";
const COIL: &str = "cloud-coil";
const WAKE: &str = "cloud-wake";
const THIN: &str = "cloud-thin";
const TRACE: &str = "cloud-trace";
const BLOOD: &str = "deer-blood";
const VIOLET: [f32; 3] = [0.39, 0.063, 1.];

fn set(g: &mut Game<'_>, k: &str, v: i32) {
	if g.get(k) != v {
		g.set(k, v);
	}
}
pub fn prepare(g: &mut Game<'_>) -> bool {
	// A fresh scene owns fresh contact sensors, including old cleared saves.
	let restored_arrival = g.get("valley_solved") == 1
		&& g.local_position(crate::WAVE)
			.is_some_and(|p| p[0] == 0. && p[1] < 0.);
	if g.get("garden.ready") == 0 || restored_arrival {
		crate::garden::arrive(g);
		set(g, "garden.ready", 1);
	}
	if g.get("player.hp") == 0 {
		g.set("player.hp", 100);
		g.set("player.mana", 100);
		g.set("deer.hp", if g.get("deer.dead") == 1 { 0 } else { 30 });
	}
	if g.get("player.hp") < 0 {
		// Reset only this attempt. Discovered paint swatches survive.
		for k in [
			"chroma_unlocked",
			"chroma.sample",
			"chroma.aim",
			"chroma.lift",
			"garden.ready",
			"garden.departure",
			"garden.pose",
			"garden.wait",
			"garden.tick",
			"garden.watch",
			"deer.provoked",
			"deer.dead",
			"deer.x",
			"tutorial.book",
			"deer.z",
			"deer.stun",
			"deer.struck",
			"player.invuln",
			"player.regen",
			"fps.pose",
			"fps.left",
			"fx.phase",
			"fx.shot",
			"stream.active",
			"stream.hit",
			"stream.clock",
			"stream.splash",
			"deer.contact",
			"fps.page",
			"motor.vy",
			"motor.jump",
			"motor.glide",
			"motor.stance",
			"audio.distance",
			"motor.x",
			"motor.z",
		] {
			set(g, k, 0);
		}
		g.set("player.hp", 100);
		g.set("player.mana", 100);
		g.set("deer.hp", 30);
		crate::inventory::retry(g);
		g.travel(RETRY);
		return false;
	}
	let mana = g.get("player.mana");
	if mana < 100 && g.get("stream.active") == 0 {
		let timer = g.get("player.regen") + 1;
		if timer >= if g.get("chapel.visited") == 1 { 17 } else { 30 } {
			g.set("player.mana", mana + 1);
			g.set("player.regen", 0);
		} else {
			g.set("player.regen", timer);
		}
	}
	let guard = g.get("player.invuln");
	if guard > 0 {
		g.set("player.invuln", guard - 1);
		if guard >= 30 && g.get("fps.pose") != 11 {
			let u = (48 - guard) as f32 / 18.;
			let kick = (1. - u) * (u * 10.).sin();
			g.position(
				crate::hands::HANDS,
				[0.033 * kick, -0.024 - 0.048 * kick, -0.043 + 0.023 * kick],
			);
		}
		if guard == 35 {
			let c = g.get("chroma.sample");
			g.tint(
				"chroma-marker",
				if c > 0 {
					PALETTE[(c - 1) as usize]
				} else {
					[1.; 4]
				},
			);
		}
	}
	true
}

// The pails are close interactions. The seals use the same 15 m line
// as the visible stream, so a shot beside the statue can paint the gate.
fn visible_seal(g: &Game<'_>, [x, y, z]: [f32; 3], i: usize) -> bool {
	let Some([a, h, b]) = g.local_position(crate::SEALS[i]) else { return false };
	let (dx, dz) = (a - x, b - z);
	let d2 = dx * dx + dz * dz;
	let t = (-(x * dx + z * dz) / d2.max(0.001)).clamp(0., 1.);
	// Test the tall statue, not low planters or the player's collision margin.
	d2 + (h - y).powi(2) <= 15. * 15. && (x + t * dx).hypot(z + t * dz) > 1.12
}
pub fn target(g: &Game<'_>, m: &Motion, mask: i32) -> i32 {
	// A close pail can be in front of a distant seal in the same frame.
	let puzzles = if mask & 7 != 0 { mask & 7 } else { mask & 56 };
	let puzzle = if puzzles.count_ones() == 1 {
		puzzles.trailing_zeros() as i32
	} else {
		-1
	};
	if (3..6).contains(&puzzle) && !visible_seal(g, m.eye, (puzzle - 3) as usize) {
		return -1;
	}
	if mask & 64 == 0 || g.get("deer.dead") == 1 || g.get("valley_solved") == 1 {
		return puzzle;
	}
	let [x, _, z] = m.eye;
	let [dx, _, dz] = g.local_position(DEER).unwrap();
	let distance = (dx - x).hypot(dz - z);
	if puzzles != 0 {
		// Harmless interception. A target behind the bucket cannot steal its shot.
		if puzzle == 2 && distance + 0.25 < (x - 6.42).hypot(z + 0.142) && distance > 0.9 {
			return -1;
		}
		return puzzle;
	}
	if distance > 15. {
		return -1;
	}
	let steps = (distance * 12.).ceil() as i32;
	for i in 1..steps {
		let t = i as f32 / steps as f32;
		if crate::motor::covered(x + t * (dx - x), z + t * (dz - z)) {
			return -1;
		}
	}
	6
}
pub fn charge(g: &mut Game<'_>, m: &Motion, dx: f32, dz: f32) {
	let [x, y, z] = m.eye;
	if g.get("deer.struck") != 0
		|| g.get("player.invuln") > 0
		|| (x - dx).hypot(z - dz) > crate::encounter_ai::reach(&crate::encounter_ai::DEER)
		|| y > 3.1
	{
		return;
	}
	g.set("deer.struck", 1);
	let hp = g.get("player.hp") - 15;
	g.set("player.hp", if hp <= 0 { -1 } else { hp });
	g.set("player.invuln", 48);
	g.tint("chroma-marker", [1., 0.01, 0.01, 1.]);
}

pub fn clear_cloud(g: &mut Game<'_>) {
	for k in [NULL[0], NULL[1], THIN, TRACE, COIL, WAKE] {
		g.position(k, PARK);
	}
	g.light(LAMP, false, 0., VIOLET);
	if g.get("deer.dead") == 1 {
		let z = g.get("deer.z") as f32 / 1000.;
		let x = g.get("deer.x") as f32 / 1000.;
		let x = if x == 0. { 5.81 } else { x };
		g.position(DEER, [x, 0.035, z]);
		g.visible(DEER, true);
		g.position(BLOOD, [x - 0.19, 0.012, z + 0.09]);
	}
}

pub fn strike(g: &mut Game<'_>, x: f32, z: f32) -> bool {
	if g.get("stream.hit") == 1 && g.get("deer.dead") == 0 {
		let contact = (g.get("deer.contact") + 1) % 6;
		g.set("deer.contact", contact);
		if contact != 0 {
			return false;
		}
		let hp = g.get("deer.hp") - 1;
		g.set("deer.hp", hp);
		// The light fades on every point of damage. Peel off moving fog
		// layers between the large breaks at 20 and 10 HP.
		g.light(LAMP, hp > 0, 1.38 * (hp as f32 / 30.).powi(2), VIOLET);
		match hp {
			25 => g.position(WAKE, PARK),
			20 => {
				for k in NULL {
					g.position(k, PARK);
				}
			}
			15 => g.position(COIL, PARK),
			10 => g.position(THIN, PARK),
			_ => {}
		}
		if hp % 10 != 0 {
			return false;
		}
		if hp == 0 {
			g.set("deer.dead", 1);
			crate::garden::deactivate(g);
			g.set("deer.x", (x * 1000.).round() as i32);
			g.set("deer.z", (z * 1000.).round() as i32);
			g.set("deer.stun", 60);
		} else {
			g.set("deer.stun", 12);
		}
	}
	if g.get("deer.dead") == 1 {
		let left = g.get("deer.stun");
		if left > 0 {
			let u = ((60 - left) as f32 / 35.).min(1.);
			g.position(TRACE, [x, 1.0 - 1.12 * u * u, z]);
			if left == 1 {
				g.visible(DEER, false);
			}
			g.set("deer.stun", left - 1);
		}
		return true;
	}
	false
}

pub fn clouds(g: &mut Game<'_>, x: f32, z: f32) {
	let t = g.get("garden.tick") % 240 + 1;
	g.set("garden.tick", t);
	let a = t as f32 * std::f32::consts::TAU / 240.;
	let hit = g.get("deer.stun");
	let shake = hit as f32 * 0.024 * (a * 22.).sin();
	let h = 1.08 + 0.14 * (3. * a).sin();
	let sway = 0.18 * (2. * a).cos();
	let surge = 0.21 * (2. * a).sin();
	// Draw the fragments in during the windup. A bright pulse marks
	// the moment the direction locks, then the cloud snaps back on launch.
	let warning = g.get("garden.pose") == 3;
	let remaining = g.get("deer.ai.timer");
	let lock = if warning { (1. - (remaining - 30).abs() as f32 / 12.).max(0.) } else { 0. };
	let flare = if warning { 0.17 + 0.19 * lock } else { 0. };
	let hp = g.get("deer.hp");
	if warning && (18..=42).contains(&remaining) {
		let level = (hp as f32 / 30.).powi(2);
		g.light(LAMP, true, (1.38 + 1.1 * lock) * level, [0.39 + 0.5 * lock, 0.063, 1.]);
	}
	if hp > 25 {
		g.position(
			WAKE,
			[
				x + 0.49 * a.sin(),
				h + 0.42 * (2. * a).cos(),
				z - 0.58 * a.cos(),
			],
		);
	}
	if hp > 15 {
		g.position(
			COIL,
			[
				x - 0.36 * (3. * a).sin(),
				h + 0.29 * a.sin(),
				z + 0.44 * (3. * a).cos(),
			],
		);
	}
	let orbit = [
		-0.31 * (2. * a).cos() * (1. - 0.55 * lock),
		0.28 * (4. * a).sin(),
		-0.35 * (2. * a).sin() * (1. - 0.55 * lock),
	];
	if hp > 20 {
		g.position(NULL[0], [x - 0.08 + sway, h + flare, z + surge]);
		g.position(
			NULL[1],
			[x + orbit[0], 1.12 + flare + orbit[1], z + orbit[2]],
		);
	} else {
		let (fog, shards) = if hp > 10 {
			(THIN, "cloud-thin-shards")
		} else {
			(TRACE, "cloud-trace-shards")
		};
		g.position(fog, [x + sway + shake, h + flare, z + surge]);
		// These shards are children of their scaled fog layer.
		g.position(shards, orbit);
	}
}
