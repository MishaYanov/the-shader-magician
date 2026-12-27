//! Garden patrol and the peaceful departure along the north woodland road.
use crate::{
	combat,
	encounter_ai::{self, Mode},
	motor::Motion,
};
use engine_script_sdk::Game;
pub const DEER: &str = "1157fcff-355f-5dc2-98d9-b43c23e7b758";
const LAMP: &str = "f39b2d18-0001-5fac-9ac6-17bcb1933649";
const CLIPS: [&str; 7] = [
	"alert",
	"forward",
	"returning",
	"warn",
	"rush",
	"graze",
	"fallen",
];
const X: f32 = 5.81;
const FAR: f32 = -5.65;
const BED: f32 = -1.65;
// First clear the narrow red-bucket lane, then turn around the statue and
// follow the authored forest road through the opened gate.
const DEPARTURE: [[f32; 2]; 8] = [
	[4.35, -4.48],
	[3.0, -4.9],
	[1.65, -5.98],
	[0.85, -7.25],
	[0.65, -10.75],
	[0.38, -14.6],
	[-0.25, -18.0],
	[-0.65, -21.1],
];
const ARRIVED: i32 = DEPARTURE.len() as i32 + 1;
fn pose(g: &mut Game<'_>, next: i32) {
	let old = g.get("garden.pose").clamp(0, 6);
	if old != next {
		g.animate(DEER, CLIPS[old as usize], false);
		g.animate(DEER, CLIPS[next as usize], true);
		g.set("garden.pose", next);
	}
}
pub fn fallen(g: &mut Game<'_>) {
	pose(g, 6);
}
fn feedback(g: &mut Game<'_>) {
	// Keep legacy animation and HUD values as readouts of the shared brain.
	for (key, source) in [
		("deer.provoked", "deer.ai.aggro"),
		("garden.wait", "deer.ai.timer"),
		("garden.watch", "deer.ai.alert"),
	] {
		let value = g.get(source);
		if g.get(key) != value {
			g.set(key, value);
		}
	}
}

pub fn arrive(g: &mut Game<'_>) {
	let active = g.get("valley_solved") == 0 && g.get("deer.dead") == 0;
	encounter_ai::reset(g, &encounter_ai::DEER, active);
	g.collision(DEER, active);
	// A cleared save reconstructs a living deer in the woodland. Its walk is
	// a presentation of the first restoration; a corpse keeps its death site.
	if g.get("valley_solved") == 1 && g.get("deer.dead") == 0 {
		let [x, z] = DEPARTURE[DEPARTURE.len() - 1];
		g.position(DEER, [x, 0.035, z]);
		g.set("garden.departure", ARRIVED);
		g.set("deer.ai.yaw", -3142);
	} else {
		g.set("garden.departure", 0);
	}
	feedback(g);
}

// The caller pays Lumina's cost and saves the resulting life state.
pub fn revive(g: &mut Game<'_>) {
	if g.get("valley_solved") != 1 || g.get("deer.dead") != 1 {
		return;
	}
	g.set("deer.dead", 0);
	g.set("deer.hp", 30);
	g.set("deer.stun", 0);
	g.set("garden.departure", 0);
	g.position("deer-blood", [0., -120., 0.]);
	g.visible(DEER, true);
	pose(g, 0);
}

pub fn deactivate(g: &mut Game<'_>) {
	encounter_ai::deactivate(g, &encounter_ai::DEER);
	g.collision(DEER, false);
	feedback(g);
}

// Never leave the garden for the statue, even when the player shoots
// through a long sightline. Leave the bucket itself clear on both sides.
fn clear(x: f32, z: f32) -> bool {
	let west = if z <= -3.6 { 2.85 } else { 5.4 };
	(west..=7.03).contains(&x) && (FAR..=BED).contains(&z) && !crate::motor::covered(x, z)
}

fn can_see(g: &Game<'_>, x: f32, z: f32, m: &Motion) -> bool {
	let [px, _, pz] = m.eye;
	if g.get("deer.ai.aggro") == 0 && g.get("stream.hit") == 0 {
		// Crossing the courtyard stays safe. Stance is handled by perception.
		let approach = (px - X).abs() < 1.95 && (-4.3..0.5).contains(&pz);
		// Cover the full patrol loop, including the rear of the flower bed.
		let behind_bed = clear(px, pz);
		if !approach && !behind_bed && (px-x).hypot(pz-z) >= 1.8 {
			return false;
		}
	}
	(1..16).all(|i| {
		let t = i as f32 / 16.;
		!crate::motor::covered(x + (px - x) * t, z + (pz - z) * t)
	})
}

fn depart(g: &mut Game<'_>, x: f32, z: f32) {
	let index = g.get("garden.departure").clamp(0, ARRIVED);
	if index == ARRIVED {
		encounter_ai::travel(g, &encounter_ai::DEER, 0.);
		pose(g, 5);
		return;
	}
	let goal = if index == 0 {
		// Align the body with the gap before turning across the apron. A
		// deer already patrolling the apron can head to the exit directly.
		[if z > -3.6 { x.clamp(5.75, 6.6) } else { x }, -4.45]
	} else {
		DEPARTURE[index as usize - 1]
	};
	let distance = (goal[0] - x).hypot(goal[1] - z);
	let step = 1.65 * g.step_seconds();
	encounter_ai::travel(g, &encounter_ai::DEER, distance.min(step));
	if distance <= step {
		g.position(DEER, [goal[0], 0.035, goal[1]]);
		g.set("garden.departure", index + 1);
		if index + 1 == ARRIVED {
			pose(g, 5);
		}
		return;
	}
	let t = step / distance;
	let nx = x + (goal[0] - x) * t;
	let nz = z + (goal[1] - z) * t;
	encounter_ai::face(g, &encounter_ai::DEER, [x, z], goal);
	pose(g, if nz > z { 1 } else { 2 });
	g.position(DEER, [nx, 0.035, nz]);
}

pub fn step(g: &mut Game<'_>, m: &Motion) {
	if g.get("chroma_unlocked") == 0 && g.get("valley_solved") == 0 {
		if m.eye[2] < 22. {
			let [x, _, z] = g.local_position(DEER).unwrap();
			combat::clouds(g, x, z);
		}
		return;
	}
	let [x, _, z] = g.local_position(DEER).unwrap();
	if g.get("valley_solved") == 1 {
		if g.get("deer.dead") == 1 || g.get("valley.gate") == 0 {
			return;
		}
		depart(g, x, z);
		return;
	}
	if combat::strike(g, x, z) {
		fallen(g);
		return;
	}
	let stun = g.get("deer.stun");
	if stun > 0 {
		g.set("deer.stun", stun - 1);
	}
	let hit = g.get("stream.hit") == 1;
	let sight = can_see(g, x, z, m);
	let action = encounter_ai::update(g, &encounter_ai::DEER, [x, 0.035, z], m, sight, hit, clear);
	feedback(g);
	let [nx, nz] = action.pos;
	let clip = match action.mode {
		Mode::Idle if g.get("deer.ai.alert") == 0 => 5,
		Mode::Warn => 3,
		Mode::Attack => 4,
		// Back away with the face still on the player. A crossfade to the
		// half-turned return clip would flip the torso during recoil.
		Mode::Recover if (nx - x).hypot(nz - z) > 0.0005 => 1,
		// GardenReturn faces -Z in Editor Play. The native renderer offsets
		// its baked half-turn when it applies the brain's continuous heading.
		Mode::Patrol | Mode::Investigate | Mode::Chase | Mode::Search | Mode::Return
			if (nx - x).hypot(nz - z) > 0.0005 =>
		{
			if nz > z {
				1
			} else {
				2
			}
		}
		_ => 0,
	};
	pose(g, clip);
	if action.attack_started {
		g.set("deer.struck", 0);
	}
	if action.attack_active {
		let [cx, cz] = encounter_ai::contact([x,z], action.pos, m.eye);
		combat::charge(g, m, cx, cz);
	}
	if action.pos != [x, z] {
		g.position(DEER, [nx, 0.035, nz]);
		g.position(LAMP, [nx, 1.56, nz + 0.38]);
	}
	combat::clouds(g, nx, nz);
}
