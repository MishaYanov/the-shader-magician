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
// Cut across the north apron, keeping south of the lamp at (4.52, -6.51).
// The diagonal across the doorway shows the deer in profile before the
// path bends back towards the woodland. The last point is the saved view.
const DEPARTURE: [[f32; 2]; 8] = [
	[3.40, -5.18],
	[1.72, -7.04],
	[0.56, -7.63],
	[-0.47, -8.22],
	[-0.59, -10.75],
	[-0.22, -14.6],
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

// The bed remains the guard post. Once provoked, the stag can pursue around
// the planter and onto the gate apron, but never enter the sanctuary or shop.
fn garden(x: f32, z: f32) -> bool {
	let west = if z <= -3.6 { 2.85 } else { 5.4 };
	(west..=7.03).contains(&x) && (FAR..=BED).contains(&z)
}

fn clear(x: f32, z: f32) -> bool {
	let apron = (-1.1..=7.06).contains(&x) && (-7.24..=-3.04).contains(&z);
	// The stone walk runs between the statue and the planter all the way
	// to the easel. Stopping at the back of the statue strands the stag a
	// muzzle's length from a stationary player without an attack lane.
	let west = (1.78..=3.05).contains(&x) && (-3.32..=2.65).contains(&z);
	let east = (5.51..=7.06).contains(&x) && (-3.68..=-0.95).contains(&z);
	(garden(x,z) || apron || west || east) && !crate::motor::covered(x, z)
		&& (x - 4.52).hypot(z + 6.51) >= 0.66
		&& (x - 6.42).hypot(z + 0.142) > 0.98
}

// During the warning or recovery a sprint can overtake the backstep.
// Keep the antlers clear by giving ground and edging around the runner.
// Resolve after sweeping the charge, so separation cannot cancel a hit.
fn make_room(pos: [f32;2], next: [f32;2], m: &Motion, dt: f32) -> [f32;2] {
	let [px,py,pz] = m.eye;
	let gap = |[x,z]: [f32;2]| (x-px).hypot(z-pz);
	if !m.moving || py > 3.1 || gap(next) >= 1.68 {
		return next;
	}
	let range = gap(pos);
	let (dx,dz) = if range > 0.001 {
		((pos[0]-px)/range, (pos[1]-pz)/range)
	} else {
		(0.,-1.)
	};
	let step = (1.7-range).clamp(0.,7.6*dt);
	// Anticipate the edge of the bed. A tangent around the planter
	// is preferable to being pinned while the player passes.
	let side = if pos[1] < -3.6 { -1. } else { 1. };
	let mut result = pos;
	let mut best = range;
	for (back,across) in [(0.86,0.51*side),(0.86,-0.51*side),(1.,0.),
		(0.44,0.89*side),(0.44,-0.89*side),(0.,side),(0.,-side)] {
		let x = pos[0]+step*(dx*back-dz*across);
		let z = pos[1]+step*(dz*back+dx*across);
		if !clear(x,z) { continue; }
		let d = gap([x,z]);
		if d >= 1.64 { return [x,z]; }
		if d > best {
			best = d;
			result = [x,z];
		}
	}
	result
}

fn can_see(g: &Game<'_>, x: f32, z: f32, m: &Motion) -> bool {
	let [px, _, pz] = m.eye;
	if g.get("deer.ai.aggro") == 0 && g.get("stream.hit") == 0 {
		// Crossing the courtyard stays safe. Stance is handled by perception.
		let approach = (px - X).abs() < 1.95 && (-4.3..0.5).contains(&pz);
		// Cover the full patrol loop, including the rear of the flower bed.
		let behind_bed = garden(px, pz) && clear(px, pz);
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
	// A deer on the west end of the patrol can reach the sill before
	// the hinges finish opening. Wait clear of the leaves in that case.
	if index >= 3 && g.get("valley.gate") == 0 {
		encounter_ai::travel(g, &encounter_ai::DEER, 0.);
		pose(g, 0);
		return;
	}
	let goal = match index {
		// From the bucket lane pass the end of the planted bed first.
		0 if z > -3.6 && x < 3.1 => [2.38, -4.45],
		0 if z > -3.6 => [x.clamp(5.75, 6.6), -4.45],
		0 => [x, z],
		1 => [x.min(DEPARTURE[0][0]), DEPARTURE[0][1]],
		_ => DEPARTURE[index as usize - 1],
	};
	let distance = (goal[0] - x).hypot(goal[1] - z);
	// A quick trot out of the garden settles into a walk across the
	// open doorway. A later Lumina revival has no wave to follow.
	let speed = if index <= 2 && g.get("forest.visited") == 0 {
		3.35
	} else {
		1.65
	};
	let step = speed * g.step_seconds();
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
		if g.get("deer.dead") == 1 {
			return;
		}
		// Start as soon as the colour front has actually cleared the
		// animal. A silent checkpoint sweep never starts another walk.
		if g.get("valley.gate") == 0
			&& !g.local_position(crate::WAVE).is_some_and(|[radius, phase, _]| {
				phase >= 0. && radius >= x.hypot(z)
			})
		{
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
	let [nx, nz] = make_room([x,z],action.pos,m,g.step_seconds());
	let clip = match action.mode {
		Mode::Idle if g.get("deer.ai.alert") == 0 => 5,
		Mode::Threat => 0,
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
		let [cx, cz] = encounter_ai::strike_contact(&encounter_ai::DEER, [x,z], action.pos, m.eye);
		combat::charge(g, m, cx, cz);
	}
	if [nx,nz] != [x, z] {
		g.position(DEER, [nx, 0.035, nz]);
		g.position(LAMP, [nx, 1.56, nz + 0.38]);
	}
	combat::clouds(g, nx, nz);
}
