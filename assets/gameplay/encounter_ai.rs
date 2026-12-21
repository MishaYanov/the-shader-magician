//! Shared, gameplay-owned perception and pursuit for the three mortal Nullborn.
//! The awareness and chase colliders follow their animal. Local navigation
//! callbacks constrain every movement to the encounter's authored ground.
use crate::motor::Motion;
use engine_script_sdk::Game;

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
			_ => Self::Idle,
		}
	}
}

pub struct Profile {
	name: &'static str,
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

pub const DEER: Profile = Profile {
	name: "deer",
	home: [5.81, -3.42],
	patrol: &[[5.81, -5.65], [3.15, -5.3], [3.15, -4.0], [5.81, -3.42]],
	awareness: 4.4,
	chase: 8.5,
	territory: 5.5,
	patrol_speed: 1.2,
	approach_speed: 4.3,
	attack_speed: 7.,
	attack_range: 4.5,
	windup_range: 3.1,
	alert_ticks: 48,
	warning_ticks: 54,
	recovery_ticks: 120,
};
pub const HORSE: Profile = Profile {
	name: "horse",
	home: [-23.5, -4.9],
	patrol: &[[-23.5, -7.4], [-23.5, -4.9]],
	awareness: 7.,
	chase: 10.,
	territory: 6.,
	patrol_speed: 1.3,
	approach_speed: 5.2,
	attack_speed: 7.2,
	attack_range: 6.,
	windup_range: 3.8,
	alert_ticks: 42,
	warning_ticks: 72,
	recovery_ticks: 132,
};
pub const GOAT: Profile = Profile {
	name: "goat",
	home: [-37.25, -0.7],
	patrol: &[[-37.25, -2.1], [-37.25, -0.7]],
	awareness: 6.,
	chase: 9.,
	territory: 4.2,
	patrol_speed: 1.1,
	approach_speed: 4.1,
	attack_speed: 6.2,
	attack_range: 3.5,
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

const PROBE: &str = "player-awareness-probe";
const LOST_LIMIT: i32 = 60;
const SEARCH_TICKS: i32 = 85;
const TURN_SPEED: f32 = 9.0;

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
		"mode", "timer", "contacts", "sense", "aggro", "alert", "lost", "patrol", "blocked", "yaw",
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
			"mode", "timer", "contacts", "sense", "aggro", "alert", "lost", "blocked",
		] {
			set(g, p, field, 0);
		}
		g.collision(&sphere(p, false), false);
		g.collision(&sphere(p, true), false);
	}
}

pub fn stagger(g: &mut Game<'_>, p: &Profile, ticks: i32) {
	set(g, p, "mode", Mode::Stagger as i32);
	set(g, p, "timer", ticks.max(1));
	set(g, p, "aggro", 1);
	set(g, p, "lost", 0);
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
	let d = (actor[0] - m.eye[0])
		.hypot(actor[2] - m.eye[2])
		.hypot(actor[1] + 0.9 - (m.eye[1] - 0.7));
	let mut current = 0;
	for (i, radius) in [p.awareness, p.chase].into_iter().enumerate() {
		// Player probe radius 0.3m. A tiny tolerance near an exact contact
		// keeps the state coherent with the discrete collision packet.
		let touching = contacts & (1 << i) != 0;
		if d <= radius + 0.3 || (touching && d <= radius + 0.34) {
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
	let d = distance(pos, player);
	let t = ((d + 0.55).min(p.attack_range)) / d.max(0.001);
	let target = [
		pos[0] + (player[0] - pos[0]) * t,
		pos[1] + (player[1] - pos[1]) * t,
	];
	store_point(g, p, "target_x", "target_z", target);
}

pub fn face(g: &mut Game<'_>, p: &Profile, pos: [f32; 2], goal: [f32; 2]) {
	if distance(goal, pos) < 0.001 {
		return;
	}
	let desired = (goal[0] - pos[0]).atan2(goal[1] - pos[1]);
	let current = get(g, p, "yaw") as f32 / 1000.;
	let delta = (desired - current + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
		- std::f32::consts::PI;
	let limit = TURN_SPEED * g.step_seconds();
	let yaw = (current + delta.clamp(-limit, limit) + std::f32::consts::PI)
		.rem_euclid(std::f32::consts::TAU)
		- std::f32::consts::PI;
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
	let visible = awareness && sight && same_level && (!crouched || range < 1.8);
	let hearing = awareness
		&& same_level
		&& m.moving
		&& !crouched
		&& (m.sprinting || range < p.awareness * 0.65);
	let mut mode = Mode::from_value(get(g, p, "mode"));
	let mut timer = get(g, p, "timer").max(0);
	let mut aggro = get(g, p, "aggro") != 0;
	let mut lost = get(g, p, "lost").max(0);
	// A noisy sprint draws attention faster. Brief occlusion should not
	// restart the whole detection delay when crossing broken cover.
	let alert = if visible {
		// The garden approach shares the courtyard. Allow time to crouch after arriving.
		let rate = if m.sprinting && p.name != "deer" { 3 } else { 1 };
		(get(g, p, "alert") + rate).min(p.alert_ticks)
	} else if awareness && !crouched {
		(get(g, p, "alert") - 2).max(0)
	} else {
		0
	};
	set(g, p, "alert", alert);
	if provoked || alert >= p.alert_ticks {
		aggro = true;
	}
	if provoked || (aggro && sight && chase && same_level) {
		lost = 0;
		store_point(g, p, "last_x", "last_z", player);
	} else if aggro {
		lost = if !chase || !same_level {
			LOST_LIMIT
		} else {
			(lost + 1).min(LOST_LIMIT)
		};
		if lost >= LOST_LIMIT {
			aggro = false;
		}
	} else if hearing || visible {
		store_point(g, p, "last_x", "last_z", player);
	}
	set(g, p, "lost", lost);
	set(g, p, "aggro", aggro as i32);

	if !matches!(
		mode,
		Mode::Warn | Mode::Attack | Mode::Recover | Mode::Stagger
	) {
		if aggro && mode != Mode::Chase {
			mode = Mode::Chase;
			timer = 0;
			set(g, p, "blocked", 0);
		} else if !aggro && mode == Mode::Chase {
			mode = Mode::Search;
			timer = SEARCH_TICKS;
		} else if !aggro
			&& (hearing || visible)
			&& matches!(mode, Mode::Idle | Mode::Patrol | Mode::Return)
		{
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
			next = move_to(pos, goal, p.patrol_speed, dt, &allowed, true);
			if distance(next, goal) < 0.07 || distance(next, pos) < 0.0005 {
				set(g, p, "patrol", ((index + 1) % p.patrol.len()) as i32);
				mode = Mode::Idle;
				timer = 35;
			}
		}
		Mode::Investigate => {
			let goal = point(g, p, "last_x", "last_z");
			facing = Some(goal);
			next = move_to(pos, goal, p.patrol_speed * 1.5, dt, &allowed, true);
			timer -= 1;
			if timer <= 0 || distance(next, goal) < 0.9 {
				mode = Mode::Search;
				timer = 40;
			}
		}
		Mode::Chase => {
			let goal = point(g, p, "last_x", "last_z");
			facing = Some(goal);
			if range <= p.windup_range && same_level && sight {
				lock_target(g, p, pos, player);
				mode = Mode::Warn;
				timer = p.warning_ticks;
				set(g, p, "blocked", 0);
			} else {
				next = move_to(pos, goal, p.approach_speed, dt, &allowed, true);
				let blocked = if distance(next, pos) < 0.001 {
					get(g, p, "blocked") + 1
				} else {
					0
				};
				set(g, p, "blocked", blocked.min(90));
				if blocked >= 45 {
					mode = Mode::Search;
					timer = SEARCH_TICKS;
					set(g, p, "aggro", 0);
					set(g, p, "alert", 0);
				}
			}
		}
		Mode::Warn => {
			if timer > 18 && sight && same_level && (chase || provoked) {
				// Track a retreating target while winding up, but leave
				// the final lock and the actual lunge dodgeable.
				if range > p.windup_range {
					next = move_to(pos, player, p.patrol_speed, dt, &allowed, true);
				}
				lock_target(g, p, next, player);
			}
			facing = Some(point(g, p, "target_x", "target_z"));
			timer -= 1;
			if timer <= 0 {
				mode = Mode::Attack;
				timer = (p.attack_range / p.attack_speed / dt.max(0.001)).ceil() as i32 + 3;
				attack_started = true;
			}
		}
		Mode::Attack => {
			attack_active = true;
			let goal = point(g, p, "target_x", "target_z");
			facing = Some(goal);
			next = move_to(pos, goal, p.attack_speed, dt, &allowed, false);
			timer -= 1;
			if timer <= 0 || distance(next, goal) < 0.06 || distance(next, pos) < 0.001 {
				mode = Mode::Recover;
				timer = p.recovery_ticks;
			}
		}
		Mode::Recover => {
			// Let a miss carry weight, then turn and close the gap. The
			// full recovery is still safe for crossing or counter-casting.
			if aggro && sight && same_level && chase && timer < p.recovery_ticks - 18 {
				facing = Some(player);
				if range > p.windup_range && timer < p.recovery_ticks / 2 {
					next = move_to(pos, player, p.patrol_speed * 1.5, dt, &allowed, true);
				}
			}
			timer -= 1;
			if timer <= 0 {
				mode = if aggro { Mode::Chase } else { Mode::Search };
				timer = if aggro { 0 } else { SEARCH_TICKS };
				set(g, p, "blocked", 0);
			}
		}
		Mode::Search => {
			let goal = point(g, p, "last_x", "last_z");
			facing = Some(goal);
			next = move_to(pos, goal, p.patrol_speed, dt, &allowed, true);
			timer -= 1;
			if timer <= 0 {
				mode = Mode::Return;
				timer = 0;
			}
		}
		Mode::Return => {
			next = move_to(pos, p.home, p.patrol_speed * 1.35, dt, &allowed, true);
			if distance(next, p.home) < 0.07 {
				mode = Mode::Idle;
				timer = 35;
			}
		}
		Mode::Stagger => {
			timer -= 1;
			if timer <= 0 {
				mode = Mode::Recover;
				timer = p.recovery_ticks / 2;
			}
		}
	}
	let look = if distance(next, pos) > 0.001 {
		Some(next)
	} else {
		facing
	};
	if let Some(goal) = look {
		face(g, p, pos, goal);
	}
	set(g, p, "mode", mode as i32);
	set(g, p, "timer", timer.max(0));
	Step {
		pos: next,
		mode,
		attack_started,
		attack_active,
	}
}
