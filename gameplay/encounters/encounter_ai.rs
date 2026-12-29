//! Shared, gameplay-owned perception and pursuit for the three mortal Nullborn.
//! The awareness and chase colliders follow their animal. Local navigation
//! callbacks constrain every movement to the encounter's authored ground.
use crate::motor::Motion;
use engine_script_sdk::{Game, behavior::{Awareness, Blueprint, Intent, Sphere, reachable, route}};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Mode {
	Idle = 0,
	Patrol = 1,
	Investigate = 2,
	Chase = 3,
	Warn = 4,
	Attack = 5,
	Recover = 6,
	Search = 7,
	Return = 8,
	Stagger = 9,
	Threat = 10,
}

impl Mode {
	fn from_value(value: i32) -> Self {
		match value {
			1 => Self::Patrol,
			2 => Self::Investigate,
			3 => Self::Chase,
			4 => Self::Warn,
			5 => Self::Attack,
			6 => Self::Recover,
			7 => Self::Search,
			8 => Self::Return,
			9 => Self::Stagger,
			10 => Self::Threat,
			_ => Self::Idle,
		}
	}
}

pub struct Profile {
	name: &'static str,
	tactic: Tactic,
	home: [f32; 2],
	patrol: &'static [[f32; 2]],
	awareness: f32,
	chase: f32,
	territory: f32,
	patrol_speed: f32,
	approach_speed: f32,
	attack_speed: f32,
	attack_range: f32,
	windup_range: f32,
	alert_ticks: i32,
	warning_ticks: i32,
	recovery_ticks: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum Tactic {
	GuardBed,
	Intercept,
	Headbutt,
}

pub const DEER: Profile = Profile {
	name: "deer",
	tactic: Tactic::GuardBed,
	home: [5.81, -3.42],
	patrol: &[[5.81, -5.65], [3.15, -5.3], [3.15, -4.0], [5.81, -3.42]],
	awareness: 4.4,
	chase: 8.5,
	territory: 7.3,
	patrol_speed: 1.2,
	approach_speed: 5.4,
	attack_speed: 8.6,
	attack_range: 4.,
	windup_range: 3.1,
	alert_ticks: 48,
	warning_ticks: 60,
	recovery_ticks: 120,
};
pub const HORSE: Profile = Profile {
	name: "horse",
	tactic: Tactic::Intercept,
	home: [-23.5, -4.9],
	patrol: &[[-23.5, -7.4], [-23.5, 0.65]],
	awareness: 7.,
	chase: 10.,
	territory: 7.6,
	patrol_speed: 1.3,
	approach_speed: 6.9,
	attack_speed: 9.4,
	attack_range: 6.,
	windup_range: 3.8,
	alert_ticks: 42,
	warning_ticks: 72,
	recovery_ticks: 120,
};
pub const GOAT: Profile = Profile {
	name: "goat",
	tactic: Tactic::Headbutt,
	home: [-37.25, -0.7],
	patrol: &[
		[-38.65, -2.8],
		[-37.35, -2.85],
		[-37.25, -0.7],
		[-38.1, 0.15],
	],
	awareness: 6.,
	chase: 9.,
	territory: 4.2,
	patrol_speed: 1.1,
	approach_speed: 4.6,
	attack_speed: 7.8,
	attack_range: 2.75,
	windup_range: 2.6,
	alert_ticks: 36,
	warning_ticks: 66,
	recovery_ticks: 120,
};

pub struct Step {
	pub pos: [f32; 2],
	pub mode: Mode,
	pub attack_started: bool,
	pub attack_active: bool,
}

impl Profile {
	fn senses(&self) -> Blueprint {
		Blueprint {
			// The engine sensor radii touch the 30 cm player probe at their edge.
			awareness: self.awareness + 0.34,
			chase: self.chase + 0.34,
			near: 1.8,
			view_cos: 0.642788,
			memory: LOST_LIMIT as u32,
		}
	}

	fn corners(&self) -> &'static [[f32; 2]] {
		match self.tactic {
			// Wide passing places at either end of the bed and behind the statue.
			Tactic::GuardBed => &[
				[5.81, -5.65], [3.15, -5.3], [3.15, -4.0], [5.81, -3.42],
				[2.2, -3.35], [1.45, -5.9], [5.8, -2.1], [6.95, -1.25],
				[2.32, -1.62], [0.1, -2.3], [3.75, -5.98], [5.3, -5.92],
			],
			Tactic::Intercept => &[
				[-23.5,-7.4], [-23.5,0.65], [-23.5,-4.9], [-23.1,-5.9],
				[-21.7,-7.2], [-21.7,-4.35], [-20.34,-5.8],
			],
			Tactic::Headbutt => self.patrol,
		}
	}
}

const PROBE: &str = "player-awareness-probe";
const LOST_LIMIT: i32 = 60;
const SEARCH_TICKS: i32 = 150;
const LOCK_TICKS: i32 = 30; // A half-second at the 60 Hz gameplay clock.
const TURN_SPEED: f32 = 9.0;
const WARD_TICKS: i32 = 18;

fn clearance(p: &Profile) -> f32 {
	if p.tactic == Tactic::Intercept { 2.18 } else { 1.82 }
}

// Damage checks must use the same radius as the transition to recovery.
pub fn reach(p: &Profile) -> f32 {
	match p.tactic {
		Tactic::GuardBed => 1.08,
		Tactic::Intercept => 1.35,
		Tactic::Headbutt => 1.32,
	}
}

fn key(profile: &Profile, field: &str) -> String {
	format!("{}.ai.{field}", profile.name)
}
fn get(g: &Game<'_>, p: &Profile, field: &str) -> i32 {
	g.get(&key(p, field))
}
fn set(g: &mut Game<'_>, p: &Profile, field: &str, value: i32) {
	let k = key(p, field);
	if g.get(&k) != value {
		g.set(&k, value);
	}
}
fn point(g: &Game<'_>, p: &Profile, x: &str, z: &str) -> [f32; 2] {
	[get(g, p, x) as f32 / 1000., get(g, p, z) as f32 / 1000.]
}
fn store_point(g: &mut Game<'_>, p: &Profile, x: &str, z: &str, value: [f32; 2]) {
	set(g, p, x, (value[0] * 1000.).round() as i32);
	set(g, p, z, (value[1] * 1000.).round() as i32);
}
fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
	(a[0] - b[0]).hypot(a[1] - b[1])
}
fn sphere(p: &Profile, chase: bool) -> String {
	format!("{}-{}", p.name, if chase { "chase" } else { "awareness" })
}

pub fn reset(g: &mut Game<'_>, p: &Profile, active: bool) {
	for field in [
		"mode", "timer", "speed", "stride", "contacts", "sense", "aggro", "alert", "lost", "via",
		"via2", "patrol", "blocked", "yaw", "slip",
	] {
		set(g, p, field, 0);
	}
	store_point(g, p, "last_x", "last_z", p.home);
	store_point(g, p, "target_x", "target_z", p.home);
	set(g, p, "enabled", if active { 1 } else { -1 });
	g.collision(&sphere(p, false), active);
	g.collision(&sphere(p, true), active);
}

pub fn deactivate(g: &mut Game<'_>, p: &Profile) {
	if get(g, p, "enabled") != -1 {
		set(g, p, "enabled", -1);
		for field in [
			"mode", "timer", "speed", "stride", "contacts", "sense", "aggro", "alert", "lost",
			"blocked", "slip",
		] {
			set(g, p, field, 0);
		}
		g.collision(&sphere(p, false), false);
		g.collision(&sphere(p, true), false);
	}
}

pub fn stagger(g: &mut Game<'_>, p: &Profile, ticks: i32) {
	set(g, p, "slip", 0);
	set(g, p, "mode", Mode::Stagger as i32);
	set(g, p, "timer", ticks.max(1));
	set(g, p, "aggro", 1);
	set(g, p, "lost", 0);
}

// A paid ward turns the impact into a short recoil before normal recovery.
// Only the contact tick can trigger it. Holding the ward cannot renew the stun.
pub fn deflect(g: &mut Game<'_>, p: &Profile) {
	if get(g, p, "mode") == Mode::Recover as i32 && get(g, p, "timer") == p.recovery_ticks {
		stagger(g, p, WARD_TICKS);
		travel(g, p, 0.);
	}
}

// The sensor events are committed by the engine before this script step.
// Reconcile against the exact current sphere volumes as the motor and animal
// each submit their next positions; this removes a one-step overlap lag and
// safely initializes an overlap at an entrance checkpoint.
fn sense(g: &mut Game<'_>, p: &Profile, actor: [f32; 3], m: &Motion) -> i32 {
	let mut contacts = get(g, p, "contacts") & 3;
	for (index, chase) in [false, true].into_iter().enumerate() {
		let sensor = sphere(p, chase);
		if g.exited(&sensor, PROBE) {
			contacts &= !(1 << index);
		}
		if g.entered(&sensor, PROBE) {
			contacts |= 1 << index;
		}
	}
	set(g, p, "contacts", contacts);
	let center = [actor[0], actor[1] + 0.9, actor[2]];
	let probe = Sphere { center: [m.eye[0], m.eye[1] - 0.7, m.eye[2]], radius: 0.30 };
	let mut current = 0;
	for (i, radius) in [p.awareness, p.chase].into_iter().enumerate() {
		// Player probe radius 0.3m. A tiny tolerance near an exact contact
		// keeps the state coherent with the discrete collision packet.
		let touching = contacts & (1 << i) != 0;
		let sensor = Sphere { center, radius: radius + if touching { 0.04 } else { 0. } };
		if sensor.overlaps(probe) {
			current |= 1 << i;
		}
	}
	set(g, p, "sense", current);
	current
}

fn move_to(
	pos: [f32; 2],
	goal: [f32; 2],
	speed: f32,
	dt: f32,
	allowed: &impl Fn(f32, f32) -> bool,
	slide: bool,
) -> [f32; 2] {
	let d = distance(pos, goal);
	if d <= 0.001 {
		return pos;
	}
	let t = (speed * dt / d).min(1.);
	let next = [
		pos[0] + (goal[0] - pos[0]) * t,
		pos[1] + (goal[1] - pos[1]) * t,
	];
	if allowed(next[0], next[1]) {
		return next;
	}
	if slide {
		let dx = [next[0], pos[1]];
		let dz = [pos[0], next[1]];
		for candidate in if (goal[0] - pos[0]).abs() > (goal[1] - pos[1]).abs() {
			[dx, dz]
		} else {
			[dz, dx]
		} {
			if allowed(candidate[0], candidate[1]) && distance(candidate, goal) < d {
				return candidate;
			}
		}
	}
	pos
}

fn lock_target(g: &mut Game<'_>, p: &Profile, pos: [f32; 2], player: [f32; 2]) {
	// Commit only the line the player can see. A last-instant crossing
	// must not swivel the animal after the second stamp.
	let heading = turn_toward(g, p, pos, player);
	let target = [
		pos[0] + heading.sin() * p.attack_range,
		pos[1] + heading.cos() * p.attack_range,
	];
	store_point(g, p, "target_x", "target_z", target);
}

// Closest point on this tick's charge, so a grazing contact between frames
// counts exactly once under the per-animal strike latch.
pub fn contact(start: [f32; 2], end: [f32; 2], eye: [f32; 3]) -> [f32; 2] {
	let dx = end[0] - start[0];
	let dz = end[1] - start[1];
	let t = (((eye[0] - start[0]) * dx + (eye[2] - start[1]) * dz) / (dx * dx + dz * dz).max(1e-8))
		.clamp(0., 1.);
	[start[0] + dx * t, start[1] + dz * t]
}

// The animated antlers and muzzle reach ahead of the root along the
// locked charge. Sweep that last stretch too, without widening a charge
// sideways, steering at the player, or inflating the patrol radius.
pub fn strike_contact(p: &Profile, start: [f32; 2], end: [f32; 2], eye: [f32; 3]) -> [f32; 2] {
	let extension = match p.tactic {
		Tactic::GuardBed => 0.48,
		Tactic::Intercept => 0.35,
		Tactic::Headbutt => 0.,
	};
	let advance = extension / distance(start, end).max(0.001);
	let front = [end[0] + (end[0] - start[0]) * advance, end[1] + (end[1] - start[1]) * advance];
	contact(start, front, eye)
}

fn open(a: [f32; 2], b: [f32; 2], allowed: &impl Fn(f32, f32) -> bool) -> bool {
	let n = (distance(a, b) / 0.18).ceil() as i32;
	(1..=n).all(|i| {
		let t = i as f32 / n as f32;
		allowed(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
	})
}

// A clear view over a low bed or through a gap does not mean four hooves
// can get there. Test only the part of the run needed to make contact:
// the animal can reach past a kerb without stepping off its ground.
fn run_in(
	p: &Profile,
	pos: [f32; 2],
	goal: [f32; 2],
	allowed: &impl Fn(f32, f32) -> bool,
) -> bool {
	let range = distance(pos, goal);
	let fraction = 1. - (reach(p) - 0.04) / range.max(0.001);
	fraction <= 0. || open(pos, [
		pos[0] + (goal[0] - pos[0]) * fraction,
		pos[1] + (goal[1] - pos[1]) * fraction,
	], allowed)
}

// Choose a reachable shoulder with its own clear run-in. The deer
// favours an angle back toward its bed, the horse keeps to the timber
// lane, and the goat takes the shortest opening beside a boulder.
fn flank(
	p: &Profile,
	pos: [f32; 2],
	goal: [f32; 2],
	allowed: &impl Fn(f32, f32) -> bool,
) -> Option<[f32; 2]> {
	let range = distance(pos, goal).max(0.001);
	let dx = (goal[0] - pos[0]) / range;
	let dz = (goal[1] - pos[1]) / range;
	let mut best = None;
	let mut cost = f32::INFINITY;
	for advance in [0.55, 0., -0.35] {
		for side in [0.64, -0.64, 1.22, -1.22, 1.86, -1.86] {
			let at = [pos[0] + dx * advance + dz * side, pos[1] + dz * advance - dx * side];
			let bias = match p.tactic {
				Tactic::GuardBed => distance(at, p.home) * 0.32,
				Tactic::Intercept => (at[0] - p.home[0]).abs() * 0.7,
				Tactic::Headbutt => 0.,
			};
			let score = advance.hypot(side) + distance(at, goal) + bias;
			if score < cost && allowed(at[0], at[1]) && open(pos, at, allowed)
				&& run_in(p, at, goal, allowed)
			{
				best = Some(at);
				cost = score;
			}
		}
	}
	best
}

// A negative via is a short flank, stored in the two existing destination
// slots until the warning takes them over. Positive values are patrol nodes.
fn approach(
	g: &mut Game<'_>,
	p: &Profile,
	pos: [f32; 2],
	goal: [f32; 2],
	entry: bool,
	allowed: &impl Fn(f32, f32) -> bool,
) -> [f32; 2] {
	let route = get(g, p, "via");
	if route == -1 {
		let corner = point(g, p, "target_x", "target_z");
		if distance(pos, corner) > 0.06 {
			let next = move_to(pos, corner, p.approach_speed, g.step_seconds(), allowed, false);
			if next != pos {
				return next;
			}
		}
		set(g, p, "via", 0);
	} else if route == 0 && (entry || get(g, p, "blocked") == 1)
		&& !run_in(p, pos, goal, allowed)
	{
		if let Some(corner) = flank(p, pos, goal, allowed) {
			store_point(g, p, "target_x", "target_z", corner);
			set(g, p, "via", -1);
			return move_to(pos, corner, p.approach_speed, g.step_seconds(), allowed, false);
		}
	}
	navigate(g, p, pos, goal, p.approach_speed, allowed)
}

// Route between authored clearances. Reconsider a corner once the direct line
// opens. Never slide a charging body through the inside edge of a turn.
fn navigate(
	g: &mut Game<'_>,
	p: &Profile,
	pos: [f32; 2],
	goal: [f32; 2],
	speed: f32,
	allowed: &impl Fn(f32, f32) -> bool,
) -> [f32; 2] {
	let goal = reachable(pos, goal, allowed);
	let dt = g.step_seconds();
	let blocked = get(g, p, "blocked");
	let corners = p.corners();
	let via = get(g, p, "via");
	let mut target = goal;
	if open(pos, goal, allowed) {
		if via > 0 { set(g, p, "via", 0); }
	} else if let Some(&corner) = via.checked_sub(1).and_then(|i| corners.get(i as usize))
		.filter(|&&at| distance(pos, at) > 0.07 && allowed(at[0], at[1])) {
		target = corner;
	} else if blocked % 10 == 0 {
		if let Some(next) = route(pos, goal, corners, |a,b| allowed(a[0],a[1]) && open(a,b,allowed)) {
			target = next;
			if let Some(i) = corners.iter().position(|&at| at == next) {
				set(g, p, "via", i as i32 + 1);
			}
		}
	}
	let next = move_to(pos, target, speed, dt, allowed, target == goal);
	let stuck = distance(pos, next) < speed * dt * 0.10 && distance(pos, goal) > 0.08;
	if stuck { set(g, p, "via", 0); }
	set(g, p, "blocked", if stuck { (blocked + 1).min(90) } else { 0 });
	next
}

// Lead a crossing player from two consecutive observations, never from a
// hidden position, a teleport or the first tick after recovering sight.
fn anticipate(p: &Profile, player: [f32; 2], previous: [f32; 2], dt: f32) -> [f32; 2] {
	if distance(player, previous) > dt * 5.1 {
		return player;
	}
	let seconds = match p.tactic {
		Tactic::GuardBed => 0.07,
		// A crossing horse leads the open trail. When the player stops,
		// the second observation clears the lead before the hoof lock.
		Tactic::Intercept => 0.31,
		Tactic::Headbutt => 0.04,
	};
	let lead = seconds / dt.max(0.001);
	[player[0] + (player[0] - previous[0]) * lead, player[1] + (player[1] - previous[1]) * lead]
}

// The goat makes room to swing its horns beside a rock. Only the first
// part of the scrape can move the hooves, well before the final lock.
fn sidestep(
	pos: [f32; 2],
	goal: [f32; 2],
	dt: f32,
	allowed: &impl Fn(f32, f32) -> bool,
) -> [f32; 2] {
	let length = distance(pos, goal).max(0.001);
	let x = (goal[1] - pos[1]) / length;
	let z = (pos[0] - goal[0]) / length;
	let shoulder = |s: f32| [pos[0] + x * s, pos[1] + z * s];
	let left = shoulder(-0.65);
	let right = shoulder(0.65);
	let side = match (allowed(left[0], left[1]), allowed(right[0], right[1])) {
		(true, false) => left,
		(false, true) => right,
		// On open shelf the goat holds the uphill shoulder. Never sidestep
		// into the narrowing ramp. A player who reads the scrape can pass below.
		(true, true) if pos[1] <= 0.56 && (right[1] - left[1]).abs() > 0.2 => {
			if left[1] < right[1] { left } else { right }
		}
		_ => return pos,
	};
	move_to(pos, side, 1.35, dt, allowed, false)
}

// The last stamp still fixes an immovable attack line. Before it, the
// deer steps into the first stamp, the horse rocks onto its hocks then
// strides up to the line and the goat closes a short gap between scrapes.
fn gather(
	p: &Profile,
	pos: [f32; 2],
	player: [f32; 2],
	age: i32,
	dt: f32,
	allowed: &impl Fn(f32, f32) -> bool,
) -> [f32; 2] {
	let range = distance(pos, player);
	if range < 0.01 {
		return pos;
	}
	let (duration, pace) = match p.tactic {
		Tactic::GuardBed => (22, 1.25),
		Tactic::Intercept => (32, 1.75),
		Tactic::Headbutt => (18, 1.1),
	};
	if age >= duration {
		return pos;
	}
	let phase = (age as f32 + 0.5) / duration as f32;
	let speed = if p.tactic == Tactic::Intercept {
		-pace * (std::f32::consts::TAU * phase).sin()
	} else {
		pace * (std::f32::consts::PI * phase).sin()
	};
	let margin = if p.tactic == Tactic::Intercept { reach(p) + 0.38 } else { clearance(p) };
	let stride = (speed * dt).min((range - margin).max(0.));
	let goal = [
		pos[0] + (player[0] - pos[0]) * stride / range,
		pos[1] + (player[1] - pos[1]) * stride / range,
	];
	if allowed(goal[0], goal[1]) && run_in(p, goal, player, allowed) { goal } else { pos }
}

// After a sidestep, carry the turn out around the player before closing
// the gap. A tangent step can never cut into the safe crossing space.
fn wheel(
	p: &Profile,
	pos: [f32; 2],
	player: [f32; 2],
	side: i32,
	timer: i32,
	dt: f32,
	allowed: &impl Fn(f32, f32) -> bool,
) -> [f32; 2] {
	let range = distance(pos, player);
	let pace = match p.tactic {
		Tactic::GuardBed => 1.6,
		Tactic::Intercept => 2.25,
		Tactic::Headbutt => 1.25,
	};
	let u = (102 - timer) as f32 / (102 - LOCK_TICKS) as f32;
	let stride = pace * (std::f32::consts::PI * u).sin() * dt;
	let x = (player[1] - pos[1]) * side as f32 / range;
	let z = (pos[0] - player[0]) * side as f32 / range;
	let goal = [pos[0] + x * stride, pos[1] + z * stride];
	if allowed(goal[0], goal[1]) { goal } else { pos }
}

// Leave the last 0.4 s to plant before another pursuit or warning.
const TURN_START: i32 = 72;
const TURN_END: i32 = 24;

// Once the impact has settled, choose a new line from the player's
// response. Commit to a single step instead of mirroring every twitch.
fn reset_line(
	p: &Profile,
	pos: [f32; 2],
	player: [f32; 2],
	aim: [f32; 2],
	missed_cast: bool,
	allowed: &impl Fn(f32, f32) -> bool,
) -> Option<[f32; 2]> {
	let range = distance(pos, player);
	let dx = (player[0] - pos[0]) / range;
	let dz = (player[1] - pos[1]) / range;
	// Guard the garden side, open a longer runway down the track, or
	// pivot up the shelf. A missed cast draws a wider, quicker cut across.
	let home_side = (p.home[0] - pos[0]) * dz - (p.home[1] - pos[1]) * dx;
	let (across, back, preferred) = match p.tactic {
		Tactic::GuardBed => (0.72, 0.12, home_side),
		Tactic::Intercept => (0., 1.12, (p.home[0] - pos[0]) * dz),
		Tactic::Headbutt => (0.64, 0.04, if dx.abs() > 0.1 { dx } else { home_side }),
	};
	let sign = if preferred < 0. { -1. } else { 1. };
	// Only two consecutive visible observations can supply a crossing lead.
	let crossing = (aim[0] - player[0]) * dz - (aim[1] - player[1]) * dx;
	let (across, back) = if crossing.abs() > 0.03 {
		(0.82 * crossing.signum(), 0.12)
	} else if missed_cast {
		(-sign * 1.04, 0.)
	} else {
		(sign * across, back)
	};
	for side in [across, -across] {
		let goal = [pos[0] + dz * side - dx * back, pos[1] - dx * side - dz * back];
		if distance(goal, player) <= p.windup_range && open(pos, goal, allowed)
			&& run_in(p, goal, player, allowed)
		{
			return Some(goal);
		}
	}
	None
}

// A miss leaves a memory of which shoulder the player escaped around.
// The last half second of recovery is still safe. Use it to change angle
// before the next tell, never to turn a committed rush or start damage early.
fn regroup(
	p: &Profile,
	pos: [f32; 2],
	player: [f32; 2],
	side: i32,
	timer: i32,
	dt: f32,
	allowed: &impl Fn(f32, f32) -> bool,
) -> [f32; 2] {
	let range = distance(pos, player);
	let forward = [(player[0] - pos[0]) / range, (player[1] - pos[1]) / range];
	let u = (LOCK_TICKS - timer) as f32 / LOCK_TICKS as f32;
	// Deer double back across the escape lane. The horse swings wide
	// before straightening onto the logging track. A goat steps out,
	// checks its momentum and cuts back in with the other shoulder.
	let (across, close, speed) = match p.tactic {
		Tactic::GuardBed => (0.74, 0.80, 3.25),
		Tactic::Intercept => (1.25 - u, 0.98, 4.8),
		Tactic::Headbutt => (1. - 1.96 * u, 0.21, 2.6),
	};
	let surge = (std::f32::consts::PI * u).sin().max(0.);
	// At the patrol boundary there may be no backwards room. Turn on a
	// shorter radius while keeping the player outside the actual reach.
	let radius = if range < clearance(p) { reach(p) + 0.16 } else { clearance(p) };
	let close = close * ((range - radius) / 0.25).clamp(0., 1.);
	for sign in [side as f32, -(side as f32)] {
		let heading = [
			pos[0] + close * forward[0] + sign * across * forward[1],
			pos[1] + close * forward[1] - sign * across * forward[0],
		];
		// Check a short arc ahead to avoid oscillating at beds and cliffs.
		let step = move_to(pos, heading, speed * surge, dt, allowed, false);
		let look = move_to(pos, heading, 0.21, 1., allowed, false);
		if look != pos && distance(step, player) >= radius {
			return step;
		}
	}
	pos
}

// Phase follows actual travel, including turns and wall slides.
pub fn travel(g: &mut Game<'_>, p: &Profile, meters: f32) {
	let speed = (meters * 1000.).round() as i32;
	set(g, p, "speed", speed);
	if speed > 0 {
		set(g, p, "stride", (get(g, p, "stride") + speed) % 120000);
	}
}

fn turn_toward(g: &Game<'_>, p: &Profile, pos: [f32; 2], goal: [f32; 2]) -> f32 {
	let current = get(g, p, "yaw") as f32 / 1000.;
	if distance(goal, pos) < 0.001 {
		return current;
	}
	let desired = (goal[0] - pos[0]).atan2(goal[1] - pos[1]);
	let delta = (desired - current + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
		- std::f32::consts::PI;
	let limit = TURN_SPEED * g.step_seconds();
	(current + delta.clamp(-limit, limit) + std::f32::consts::PI)
		.rem_euclid(std::f32::consts::TAU)
		- std::f32::consts::PI
}

pub fn face(g: &mut Game<'_>, p: &Profile, pos: [f32; 2], goal: [f32; 2]) {
	let yaw = turn_toward(g, p, pos, goal);
	set(g, p, "yaw", (yaw * 1000.).round() as i32);
}

pub fn update(
	g: &mut Game<'_>,
	p: &Profile,
	actor: [f32; 3],
	m: &Motion,
	sight: bool,
	provoked: bool,
	clear: impl Fn(f32, f32) -> bool,
) -> Step {
	if get(g, p, "enabled") != 1 {
		reset(g, p, true);
	}
	let pos = [actor[0], actor[2]];
	let player = [m.eye[0], m.eye[2]];
	let range = distance(pos, player);
	let dt = g.step_seconds();
	let allowed = |x: f32, z: f32| distance([x, z], p.home) <= p.territory && clear(x, z);
	let contacts = sense(g, p, actor, m);
	let awareness = contacts & 1 != 0;
	let chase = contacts & 2 != 0;
	let crouched = g.get("motor.stance") > 350 || g.held("crouch");
	let same_level = (actor[1] + 0.9 - (m.eye[1] - 0.7)).abs() < 2.25;
	// A quiet player can pass behind a patrol. Footsteps turn the animal
	// to investigate, and a landed shot still overrides its field of view.
	let yaw = get(g, p, "yaw") as f32 / 1000.;
	let forward = (player[0] - pos[0]) * yaw.sin() + (player[1] - pos[1]) * yaw.cos();
	let blueprint = p.senses();
	let mut memory = Awareness {
		tracking: get(g, p, "aggro") != 0,
		lost: get(g, p, "lost").max(0) as u32,
	};
	let observer = [actor[0], actor[1] + 0.9, actor[2]];
	let body = [m.eye[0], m.eye[1] - 0.7, m.eye[2]];
	let in_view = blueprint.visible(observer, yaw, body, memory.tracking, sight && same_level);
	let visible = awareness
		&& in_view && (range < 1.8 || !crouched || range < p.awareness * 0.55);
	let noise: f32 = if crouched {
		1.
	} else if m.sprinting {
		7.
	} else {
		3.
	};
	// A visible cast draws a look even from behind. Only an actual hit
	// bypasses the ordinary alert delay.
	let casting = awareness && same_level && sight && g.get("stream.active") == 1
		&& range <= 6.0;
	let footsteps = awareness
		&& same_level
		&& m.moving
		&& !(m.sprinting && g.get("velora.unlocked") == 1)
		&& range <= noise.min(p.territory);
	// A paint impact is a local, one-shot sound, not a report of the caster.
	let impact = if p.tactic == Tactic::GuardBed && g.get("fps.left") == 30 {
		match g.get("fx.shot") / 4 - 2 {
			0 => Some([0.806, 3.666]),
			1 => Some([-6.19, 0.529]),
			2 => Some([6.42, -0.142]),
			_ => None,
		}.filter(|&at| distance(at, pos) <= 6.)
	} else { None };
	let hearing = casting || footsteps || impact.is_some();
	let mut mode = Mode::from_value(get(g, p, "mode"));
	let previous = mode;
	let mut timer = get(g, p, "timer").max(0);
	// During a miss a horse can finish its whole stride facing away.
	// Looking back can reacquire a visible target, never one behind cover.
	let looking_back = mode == Mode::Recover && get(g, p, "slip") != 0;
	let confirmed = provoked || ((memory.tracking || looking_back) && in_view && chase);
	let aim = if memory.tracking && memory.lost == 0 && m.moving && confirmed {
		anticipate(p, player, point(g, p, "last_x", "last_z"), dt)
	} else { player };
	// A noisy sprint draws attention faster. Brief occlusion should not
	// restart the whole detection delay when crossing broken cover.
	let alert = if visible || casting {
		// A flash invites investigation, but a sustained nearby beam gives
		// away even a crouched caster. Free pigment sampling has no stream.
		// Crowding a guard triggers a much faster decision than loitering
		// at the edge of its view. Preserve the entire warning after that.
		let rate = if visible && range < 1.8 && !crouched {
			6
		} else if casting {
			2
		} else if m.sprinting && g.get("velora.unlocked") == 0 {
			3
		} else {
			1
		};
		(get(g, p, "alert") + rate).min(p.alert_ticks)
	} else if awareness && !crouched {
		(get(g, p, "alert") - 2).max(0)
	} else {
		0
	};
	set(g, p, "alert", alert);
	let was_tracking = memory.tracking;
	let intent = blueprint.decide(&mut memory, confirmed || alert >= p.alert_ticks, hearing,
		provoked, chase && same_level);
	let mut aggro = matches!(intent, Intent::Pursue);
	let lost = if was_tracking && !aggro { LOST_LIMIT } else { memory.lost as i32 };
	if confirmed || visible || hearing {
		let at = if confirmed || visible { player } else { impact.unwrap_or(player) };
		store_point(g, p, "last_x", "last_z", at);
	}
	set(g, p, "lost", lost);
	set(g, p, "aggro", aggro as i32);
	let tracking = aggro && lost == 0;
	let last = point(g, p, "last_x", "last_z");
	let can_hit = tracking && sight && same_level && range <= p.windup_range
		&& run_in(p, pos, player, &allowed);
	if !matches!(mode, Mode::Warn | Mode::Attack | Mode::Recover | Mode::Stagger) {
		if aggro && !matches!(mode, Mode::Chase | Mode::Threat) {
			mode = Mode::Chase;
			timer = 0;
			set(g, p, "via", 0);
			set(g, p, "blocked", 0);
		} else if !aggro && matches!(mode, Mode::Chase | Mode::Threat) {
			mode = Mode::Search;
			timer = SEARCH_TICKS;
		} else if !aggro && (hearing || visible)
			&& (matches!(mode, Mode::Idle | Mode::Patrol | Mode::Return)
				|| mode == Mode::Search && impact.is_some()) {
			mode = Mode::Investigate;
			timer = SEARCH_TICKS;
		}
	}

	let mut next = pos;
	let mut attack_started = false;
	let mut attack_active = false;
	let mut facing = None;
	match mode {
		Mode::Idle => {
			if timer > 0 {
				timer -= 1;
			} else {
				mode = Mode::Patrol;
			}
		}
		Mode::Patrol => {
			let index = get(g, p, "patrol").max(0) as usize % p.patrol.len();
			let goal = p.patrol[index];
			facing = Some(goal);
			let dot = (goal[0] - pos[0]) * yaw.sin() + (goal[1] - pos[1]) * yaw.cos();
			if dot > 0.65 * distance(pos, goal) || get(g, p, "via") != 0 {
				next = navigate(g, p, pos, goal, p.patrol_speed, &allowed);
			}
			if distance(next, goal) < 0.07 || get(g, p, "blocked") >= 45 {
				set(g, p, "patrol", ((index + 1) % p.patrol.len()) as i32);
				mode = Mode::Idle;
				timer = 35;
			}
		}
		Mode::Investigate => {
			let goal = point(g, p, "last_x", "last_z");
			facing = Some(goal);
			if timer <= SEARCH_TICKS - 12 && distance(pos, goal) > 0.9 {
				next = navigate(g, p, pos, goal, p.patrol_speed, &allowed);
			}
			timer -= 1;
			if timer <= 0 || distance(next, goal) < 0.9 {
				mode = Mode::Search;
				timer = 40;
			}
		}
		Mode::Chase => {
			let goal = if tracking { aim } else { last };
			facing = Some(goal);
			if can_hit {
				lock_target(g, p, pos, aim);
				mode = Mode::Warn;
				set(g, p, "slip", 0);
				timer = p.warning_ticks;
				set(g, p, "blocked", 0);
			} else {
				let edge = reachable(pos, goal, &allowed);
				// Stay at the last seen point instead of guessing behind cover.
				let arrived = distance(pos, edge) < 0.12;
				if !arrived || get(g,p,"via") == -1 {
					next = approach(g, p, pos, goal, previous != Mode::Chase, &allowed);
				}
				if (arrived && next == pos) || get(g, p, "blocked") >= 12 {
					mode = Mode::Threat;
					timer = 72;
				}
			}
		}
		Mode::Threat => {
			// Challenge at the edge. Keep the shoulder facing the last cue;
			// moving back onto the trail immediately exposes a new intercept.
			let edge = reachable(pos, last, &allowed);
			facing = Some(last);
			timer -= 1;
			if can_hit || distance(pos, edge) > 0.82 && open(pos,edge,&allowed) {
				mode = Mode::Chase;
				timer = 0;
			} else if timer >= 51 && tracking && range < clearance(p) + 0.8 {
				// At an unreachable lip, give ground to line up a new rush.
				// Do not plant the head in the camera while the player waits.
				let away = [pos[0]*2.-last[0], pos[1]*2.-last[1]];
				next = move_to(pos, away, 1.72, dt, &allowed, false);
			} else if timer <= 0 {
				let corner = p.corners().iter().copied().filter(|&at| {
					distance(pos, at) > 0.42 && distance(at,last) + 0.24 < distance(pos,last)
						&& open(pos, at, &allowed)
				}).min_by(|a,b| distance(*a,last).total_cmp(&distance(*b,last)));
				if let Some(at) = corner {
					store_point(g,p,"target_x","target_z",at);
					set(g,p,"via",-1);
					mode = Mode::Chase;
				} else {
					timer = 72;
				}
			}
		}
		Mode::Warn => {
			// The stag plants earlier than the two other animals. Once the
			// second stamp starts it must follow that line, even if we dodge.
			let plant = if p.tactic == Tactic::GuardBed { LOCK_TICKS + 8 } else { LOCK_TICKS };
			if timer > plant && tracking && sight && same_level && (chase || provoked) {
				// Track a retreating target while winding up, but leave
				// the final lock and the actual lunge dodgeable.
				if p.tactic == Tactic::Headbutt && timer > p.warning_ticks - 18 {
					next = sidestep(pos, player, dt, &allowed);
				}
				let age = p.warning_ticks - timer;
				let on_track = p.tactic == Tactic::Intercept && age < 32;
				if range < clearance(p) && range > 0.001 {
					let away = [pos[0]*2.-player[0], pos[1]*2.-player[1]];
					next = move_to(pos, away, 1.9, dt, &allowed, false);
				}
				if next == pos && (range <= p.windup_range || on_track) && forward > 0.8 * range {
					next = gather(p, pos, player, age, dt, &allowed);
				}
				if next == pos && range > p.windup_range {
					let pace = if p.tactic == Tactic::Intercept { 1.5 } else { 1. };
					next = move_to(pos, player, p.patrol_speed * pace, dt, &allowed, true);
				}
				let target = if run_in(p, next, aim, &allowed) { aim } else { player };
				lock_target(g, p, next, target);
			}
			facing = Some(point(g, p, "target_x", "target_z"));
			timer -= 1;
			// Give a player who gets behind cover before the final stamp
			// a chance to break pursuit. A noisy sprint still gives them away.
			if timer == LOCK_TICKS && lost >= 12 && !hearing && !provoked {
				mode = Mode::Search;
				timer = SEARCH_TICKS;
				set(g, p, "alert", 0);
				set(g, p, "aggro", 0);
			} else if timer <= 0 {
				mode = Mode::Attack;
				timer = (p.attack_range / p.attack_speed / dt.max(0.001)).ceil() as i32 + 3;
				attack_started = true;
			}
		}
		Mode::Attack => {
			// Finish the lunge on its original line even if the player
			// slipped behind cover. Only an unobstructed contact can hurt.
			attack_active = sight && same_level;
			let goal = point(g, p, "target_x", "target_z");
			facing = Some(goal);
			next = move_to(pos, goal, p.attack_speed, dt, &allowed, false);
			timer -= 1;
			// A direct hit must not carry the body through the first-person camera.
			// A miss still travels to the locked end of the lane.
			let separation = distance(strike_contact(p, pos, next, m.eye), player);
			let feet = m.eye[1] - 1.64 + 0.00062 * g.get("motor.stance") as f32;
			let hit = attack_active && match p.tactic {
				Tactic::Intercept => separation < reach(p) && feet.abs() < 0.8,
				Tactic::Headbutt => separation < reach(p) && (feet - actor[1]).abs() <= 0.95,
				Tactic::GuardBed => separation <= reach(p) && m.eye[1] <= 3.1,
			};
			if hit || timer <= 0 || distance(next, goal) < 0.06 || distance(next, pos) < 0.001 {
				let lateral = (player[0] - pos[0]) * yaw.cos() - (player[1] - pos[1]) * yaw.sin();
				let slip = if hit || !attack_active || lateral.abs() < 0.12 {
					0
				} else {
					lateral.signum() as i32
				};
				set(g, p, "slip", slip);
				mode = Mode::Recover;
				timer = p.recovery_ticks;
			}
		}
		Mode::Recover => {
			// Let a miss carry weight, then turn and close the gap. The
			// full recovery is still safe for crossing or counter-casting.
			let (health, third, struck) = match p.name {
				"horse" => (g.get("horse.hp"), 13, g.get("horse.hit")),
				"goat" => (g.get("goat.hp"), 16, g.get("goat.hit")),
				_ => (g.get("deer.hp"), 10, g.get("deer.struck")),
			};
			let weak = (1..=third).contains(&health);
			// Plant the feet after a miss. On contact back off immediately
			// to leave space around the camera. Wounded animals stay back
			// until the next pursuit instead of stuttering under the stream.
			let planted = struck == 0 && timer > p.recovery_ticks - 12;
			if aggro && !tracking && !planted {
				facing = Some(last);
			}
			let under_fire = casting && provoked;
			// The goat keeps a shorter stance on the quarry ramp. Losing
			// another layer during a counter-cast must not trigger a second
			// withdrawal up onto the deck before its next scrape.
			let clearance = clearance(p) + match (p.tactic, weak, under_fire) {
				(Tactic::Headbutt, true, _) => 0.4,
				(_, true, _) => 0.65,
				(_, _, true) => 0.4,
				_ => 0.,
			};
			let mut side = get(g, p, "slip");
			// Follow through with the head on the side of the miss. Sweep
			// past the last point until the target comes back into view.
			if !tracking && side != 0 && timer > p.recovery_ticks - 34 {
				facing = Some([pos[0] + side as f32 * yaw.cos(), pos[1] - side as f32 * yaw.sin()]);
			}
			// Catch the exposed flank as it turns after a clean dodge.
			// Spend the miss once. Holding Chroma cannot renew the opening.
			if side != 0 && under_fire && (46..=90).contains(&timer) {
				timer += 30;
				side = 0;
				set(g, p, "slip", 0);
				// Give ground away from the counter. Freeze this destination
				// so the animal cannot track the caster through cover.
				let factor = 0.65 / range.max(0.001);
				let away = [pos[0] + (pos[0] - player[0]) * factor,
					pos[1] + (pos[1] - player[1]) * factor];
				store_point(g, p, "target_x", "target_z", away);
				set(g, p, "via", -2);
			}
			// Use the old charge slots as a one-shot flanking destination.
			// The 60-tick Terra recovery cannot start this manoeuvre.
			let can_turn = !weak && tracking && sight && same_level && chase && !under_fire
				&& range >= clearance && range <= p.windup_range;
			if timer == TURN_START && struck != 0 && can_turn {
				if let Some(goal) = reset_line(p, pos, player, aim, casting, &allowed) {
					store_point(g, p, "target_x", "target_z", goal);
					set(g, p, "via", -1);
				}
			}
			if get(g, p, "via") == -1 && (!can_turn || timer <= TURN_END) {
				set(g, p, "via", 0);
			}
			if !weak && !under_fire && side != 0 && timer <= LOCK_TICKS && tracking && sight && same_level
				&& chase && range > reach(p) + 0.16
			{
				facing = Some(player);
				next = regroup(p, pos, player, side, timer, dt, &allowed);
			} else if !planted && range < clearance && range > 0.001 && sight && same_level {
				let away = [2. * pos[0] - player[0], 2. * pos[1] - player[1]];
				next = move_to(pos, away, 2.8, dt, &allowed, false);
				facing = Some(player);
			} else if get(g, p, "via") == -2 {
				let goal = point(g, p, "target_x", "target_z");
				let gap = distance(pos, goal);
				let step = move_to(pos, goal, (gap * 6.).min(2.6), dt, &allowed, false);
				if step != pos && sight && same_level && distance(step, player) >= range {
					facing = Some(player);
					next = step;
				} else {
					set(g, p, "via", 0);
				}
			} else if !weak && side != 0 && !under_fire && tracking && sight && same_level
				&& chase && (LOCK_TICKS + 1..=102).contains(&timer) && range >= clearance
			{
				facing = Some(player);
				next = wheel(p, pos, player, side, timer, dt, &allowed);
			} else if get(g, p, "via") == -1 {
				facing = Some(player);
				let goal = point(g, p, "target_x", "target_z");
				let phase = (TURN_START - timer) as f32 / (TURN_START - TURN_END) as f32;
				let speed = (2.4 * (std::f32::consts::PI * phase).sin())
					.min(distance(pos, goal) * 12.);
				let step = move_to(pos, goal, speed, dt, &allowed, false);
				if distance(step, player) >= clearance {
					next = step;
				}
			} else if tracking && sight && same_level && chase && timer < p.recovery_ticks - 18 {
				facing = Some(player);
				let close_ticks = if struck == 0 { 30 } else { 78 };
				if !weak && range > p.windup_range && timer <= close_ticks {
					// Spend the safe tail closing distance, never dealing damage.
					next = navigate(g, p, pos, last, p.approach_speed * 0.78, &allowed);
				}
			}
			timer -= 1;
			if timer <= 0 {
				if aggro && !provoked && !(sight && chase && same_level) {
					aggro = false;
					set(g, p, "aggro", 0);
					set(g, p, "alert", 0);
				}
				set(g, p, "slip", 0);
				mode = if aggro { Mode::Chase } else { Mode::Search };
				timer = if aggro { 0 } else { SEARCH_TICKS };
				set(g, p, "blocked", 0);
			}
		}
		Mode::Search => {
			let goal = point(g, p, "last_x", "last_z");
			if distance(pos, goal) < 0.18 || get(g, p, "blocked") > 20 {
				// Sweep the remembered approach, not the hidden player's
				// current position. Return on the existing search deadline.
				let axis = (goal[0] - p.home[0]).atan2(goal[1] - p.home[1]);
				let heading = axis + 1.12 * (timer as f32 * 0.064).sin();
				facing = Some([pos[0] + heading.sin(), pos[1] + heading.cos()]);
			} else {
				facing = Some(goal);
				next = navigate(g, p, pos, goal, p.patrol_speed, &allowed);
			}
			timer -= 1;
			if timer <= 0 {
				mode = Mode::Return;
				timer = 0;
			}
		}
		Mode::Return => {
			next = navigate(g, p, pos, p.home, p.patrol_speed * 1.35, &allowed);
			if distance(next, p.home) < 0.07 {
				mode = Mode::Idle;
				timer = 35;
			}
		}
		Mode::Stagger => {
			// The paid ward's 48-tick guard outlasts its recoil. A subsequent
			// 60-tick Terra shove always outlasts any residual guard instead.
			let guarded = (1..=WARD_TICKS).contains(&timer)
				&& g.get("ward.absorbed") > 0 && g.get("player.invuln") > timer;
			if guarded && sight && same_level {
				facing = Some(player);
				let gap = clearance(p) - range;
				if gap > 0. {
					// Leave a quadratically shrinking gap, capping each retreat
					// at the normal rush speed if the player advances.
					let t = timer as f32;
					let recoil = gap * (2. * t - 1.) / (t * t);
					let back = if range > 0.001 {
						[(pos[0] - player[0]) / range, (pos[1] - player[1]) / range]
					} else {
						[-yaw.sin(), -yaw.cos()]
					};
					let goal = [pos[0] + recoil * back[0], pos[1] + recoil * back[1]];
					next = move_to(pos, goal, p.attack_speed, dt, &allowed, true);
				}
			}
			timer -= 1;
			if timer <= 0 {
				mode = Mode::Recover;
				timer = if guarded { p.recovery_ticks } else { p.recovery_ticks / 2 };
			}
		}
	}
	if previous != mode && !(mode == Mode::Chase && get(g, p, "via") == -1) {
		set(g, p, "via", 0);
		set(g, p, "via2", 0);
		set(g, p, "blocked", 0);
	}
	let look = if !matches!(mode, Mode::Warn | Mode::Recover | Mode::Stagger | Mode::Threat)
		&& distance(next, pos) > 0.001
	{
		Some(next)
	} else {
		facing
	};
	if let Some(goal) = look {
		face(g, p, pos, goal);
	}
	// Push off progressively. Plant to turn at a switchback instead of
	// translating at a gallop while the body still faces the other way.
	// A committed strike and its follow-through have their own speeds.
	if matches!(mode, Mode::Chase | Mode::Return | Mode::Search | Mode::Investigate) {
		let stride = distance(pos, next);
		if stride > 0.001 {
			let dot = (next[0]-pos[0])*yaw.sin() + (next[1]-pos[1])*yaw.cos();
			let facing = (dot/stride).clamp(0.,1.);
			let old = get(g, p, "speed") as f32 * 0.001;
			let push = match p.tactic {
				Tactic::Intercept => 21.,
				Tactic::GuardBed => 18.,
				Tactic::Headbutt => 16.,
			};
			let step = stride.min(old + push*dt*dt).min(stride*(0.16 + 0.84*facing));
			let t = step/stride;
			let eased = [pos[0]+t*(next[0]-pos[0]), pos[1]+t*(next[1]-pos[1])];
			next = if allowed(eased[0],eased[1]) { eased } else { pos };
		}
	}
	travel(g, p, distance(pos, next));
	set(g, p, "mode", mode as i32);
	set(g, p, "timer", timer.max(0));
	Step {
		pos: next,
		mode,
		attack_started,
		attack_active,
	}
}
