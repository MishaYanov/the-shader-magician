//! Forgotten Forest. All coordinates are in metres on the XZ plane.
use crate::{
	encounter_ai::{self, Mode},
	forest_map2::{CABIN, FORKS, HORSE, PATH, SHORTCUT, SIGILS, TREE},
	hands, inventory, motor, paint_fx,
};
use engine_script_sdk::Game;

const MARKS: [&str; 3] = ["forest-mark-0", "forest-mark-1", "forest-mark-2"];
const STAINS: [&str; 3] = ["forest-paint-0", "forest-paint-1", "forest-paint-2"];
const GLYPHS: [&str; 3] = ["forest-sigil-0", "forest-sigil-1", "forest-sigil-2"];
const DROPS: [&str; 2] = ["forest-hp", "forest-mana"];
const BAG: [&str; 2] = ["inventory.health", "inventory.mana"];

// Piece IDs 1, 2, 3 are triangle, circle, diamond. Zero means empty.
// The three fixed stand sensors remain addressable while pieces move.
const PIECES: [&str; 3] = ["forest-piece-1", "forest-piece-2", "forest-piece-3"];
const STANDS: [&str; 3] = ["forest-stand-1", "forest-stand-2", "forest-stand-3"];
const SOCKETS: [&str; 3] = ["forest.bottom", "forest.middle", "forest.top"];
const ORIGINAL: [i32; 3] = [1, 2, 3];

fn display_branches(g: &mut Game<'_>, slots: [i32; 3], held: i32) {
	for (i, key) in PIECES.into_iter().enumerate() {
		let id = i as i32 + 1;
		if held == id {
			g.visible(key, false);
			continue;
		}
		let pos = if let Some(socket) = slots.iter().position(|&v| v == id) {
			let mut p = SIGILS[socket];
			p[2] += 0.025;
			p
		} else {
			g.local_position(STANDS[i]).unwrap()
		};
		// Keep placement stable on transitions even when the socket is hidden.
		g.position(key, pos);
		g.visible(key, true);
	}
}

#[derive(Clone, Copy)]
enum BranchAction {
	Take(i32),
	Return,
	Socket(usize),
}

impl BranchAction {
	fn prompt(self, slots: [i32; 3], held: i32) -> i32 {
		match self {
			Self::Take(_) => 4,
			Self::Return => 6,
			Self::Socket(i) if slots[i] == 0 => 2,
			Self::Socket(_) if held == 0 => 5,
			Self::Socket(_) => 7,
		}
	}

	fn apply(self, slots: &mut [i32; 3], held: &mut i32) {
		match self {
			Self::Take(id) => *held = id,
			Self::Return => *held = 0,
			Self::Socket(i) => std::mem::swap(held, &mut slots[i]),
		}
	}
}

// Bit 6 is reserved for the horse. A carried piece returns only to its
// own stand. Exchanging two pieces is always reversible before completion.
fn branch_action(mask: i32, slots: [i32; 3], held: i32) -> Option<BranchAction> {
	let stands = (mask >> 7) & 7;
	if stands.count_ones() == 1 {
		let id = stands.trailing_zeros() as i32 + 1;
		if held == id {
			return Some(BranchAction::Return);
		}
		if held == 0 && !slots.contains(&id) {
			return Some(BranchAction::Take(id));
		}
	}
	let sockets = (mask >> 3) & 7;
	if sockets.count_ones() == 1 {
		let i = sockets.trailing_zeros() as usize;
		if held != 0 || slots[i] != 0 {
			return Some(BranchAction::Socket(i));
		}
	}
	None
}

fn set(g: &mut Game<'_>, key: &str, n: i32) {
	if g.get(key) != n {
		g.set(key, n);
	}
}

fn on_path(path: &[[f32; 4]], x: f32, z: f32, width: f32) -> bool {
	path.iter().any(|&[a, b, c, d]| {
		if x < a.min(c) - width || x > a.max(c) + width || z < b.min(d) - width || z > b.max(d) + width
		{
			return false;
		}
		let (dx, dz) = (c - a, d - b);
		let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz).max(0.0001)).clamp(0., 1.);
		(x - a - t * dx).hypot(z - b - t * dz) <= width
	})
}

pub fn contact_surface(x: f32, z: f32, solved: bool) -> crate::movement_audio::Surface {
	use crate::movement_audio::Surface;
	let dist = |[a, b]: [f32; 2]| (x - a).hypot(z - b);
	if (solved && (x + 7.8).abs() <= 1.9 && (-53.0..=-44.0).contains(&z))
		|| dist(TREE) <= 5.
		|| dist(CABIN) <= 1.7
		|| FORKS.iter().any(|&p| dist(p) < 3.)
		|| on_path(PATH, x, z, 1.76)
		|| (solved && on_path(SHORTCUT, x, z, 1.76))
	{
		Surface::Dirt
	} else {
		Surface::Grass
	}
}

// Solid props inside the widened grassy verge. The route has three
// bends near the pool where trunks stand closer than the other rows.
// Keep the old trail open through each curve and stop at the bark.
const VERGE: &[[f32; 3]] = &[
	[-33.04,-9.03,0.62], [-33.52,-12.05,0.75], [-27.34,-9.98,0.77],
	[-27.21,-0.71,0.52], [-20.37,-12.48,0.62], [-2.47,-12.2,0.69],
	[3.18,-8.02,0.72], [14.93,-18.5,0.53], [23.61,-17.78,0.57],
	[30.12,-21.07,0.53], [20.02,-12.57,0.64], [9.70,14.37,0.66],
	[5.99,27.29,0.66],
];

pub fn walkable(x: f32, z: f32, solved: bool) -> bool {
	let dist = |[a, b]: [f32; 2]| (x - a).hypot(z - b);
	if crate::forest_map2::LANDMARKS
		.iter()
		.any(|&p| dist(p) < 0.73)
		// The carved face projects 2.07 m toward the clearing. Leave a
		// metre for the hands without narrowing the way behind the oak.
		|| dist(TREE) < 2.38 + 0.69 * (z - TREE[1] - 1.).clamp(0., 1.)
		|| FORKS.iter().any(|&p| dist(p) < 1.0)
		|| VERGE.iter().any(|&[a,b,r]| (x-a).abs() < r && (x-a).hypot(z-b) < r)
		|| dist([33.1,-28.1]) < 5.70
	{
		return false;
	}
	dist(TREE) <= 5.42
		|| dist(CABIN) <= 1.7
		|| FORKS.iter().any(|&p| dist(p) < 3.42)
		// Step off the third loop onto the grassy bank. The water itself
		// stays beyond the walking surface, even at the shallowest point.
		|| dist([28.2, -23.72]) < 1.55
		|| ((x - HORSE[0]).abs() <= 1.35 && (z - HORSE[1]).abs() < 3.0)
		|| on_path(PATH, x, z, 2.38)
		|| (solved && on_path(SHORTCUT, x, z, 2.38))
		|| (solved
			&& crate::chapters::MOUNTAINS
			&& (x + 7.8).abs() <= 1.9
			&& (-53.0..=-44.0).contains(&z))
}

fn checkpoint(g: &mut Game<'_>) {
	let bag = g.get(BAG[0]) | g.get(BAG[1]) << 2 | g.get("forest.taken") << 4;
	set(g, "forest.bag", bag);
	g.save();
}

pub fn enter(g: &mut Game<'_>) -> Result<(), String> {
	g.position("forest-book", [-0.075, 0.015, -0.38]);
	g.visible("forest-book", false);
	Ok(())
}

// The entrance save contains no camera timer. Re-entry always starts in control.
fn opening(g: &mut Game<'_>, remaining: i32) {
	let t = 1. - remaining as f32 / 420.;
	let u = t * t * (3. - 2. * t);
	g.position(
		"walker",
		[1.5 - 6. * u * u, 1.64 + 2.45 * (1. - u), 24. + 15.35 * u],
	);
	g.set("forest.intro", remaining);
	if remaining == 0 || remaining == 420 {
		g.visible(hands::HANDS, remaining == 0);
		g.visible("chroma-marker", remaining == 0);
	}
}

fn arrive(g: &mut Game<'_>) {
	let solved = g.get("forest.solved") == 1;
	for key in [
		"chapter.end",
		"audio.distance",
		"motor.x",
		"motor.z",
		"motor.vy",
		"motor.jump",
		"motor.glide",
		"motor.stance",
		"fps.pose",
		"fps.left",
		"fps.page",
		"player.regen",
		"player.invuln",
		"chroma.sample",
		"chroma.aim",
		"chroma.lift",
		"fx.shot",
		"fx.phase",
		"stream.active",
		"stream.clock",
		"stream.hit",
		"stream.splash",
		"hud.movement",
		"forest.aim",
		"forest.defend",
		"forest.reject",
		"forest.fit",
		"forest.lesson",
		"forest.memory",
		"forest.call",
		"forest.guide",
		"forest.focus",
		"forest.imprint",
		"forest.marked",
		"forest.compare",
		"forest.reveal",
		"forest.book",
		"forest.consulted",
		"forest.tick",
		"forest.root",
		"horse.hit",
	] {
		set(g, key, 0);
	}
	// Preserve completed forests from earlier saves. Unfinished assemblies
	// restart from the level entrance on death, just like Textura.
	set(g, "forest.held", 0);
	let slots = if solved { ORIGINAL } else { [0; 3] };
	for (key, piece) in SOCKETS.into_iter().zip(slots) {
		set(g, key, piece);
	}
	// Each fork has its own page slot. Keep non-contiguous discoveries on retry.
	let traced = if solved { 7 } else { g.get("forest.tracings") & 7 };
	set(g, "forest.tracings", traced);
	set(g, "forest.read", traced);
	display_branches(g, slots, 0);
	encounter_ai::reset(g, &encounter_ai::HORSE, !solved);
	inventory::clear_feedback(g);
	set(g, "chroma_unlocked", 1);
	set(g, "valley_solved", 1);
	// Until the first clear the only committed entrance is the full first arrival.
	if !solved || g.get("player.hp") <= 0 {
		g.set("player.hp", 100);
		g.set("player.mana", 100);
	}
	if !solved {
		set(g, "textura_unlocked", 0);
		set(g, "horse.dead", 0);
		set(g, "horse.hp", 40);
		set(g, "forest.taken", 0);
		if g.get("forest.visited") == 1 {
			let bag = g.get("forest.bag");
			set(g, BAG[0], bag & 3);
			set(g, BAG[1], (bag >> 2) & 3);
			set(g, "forest.taken", bag >> 4);
		}
	}
	for key in MARKS.into_iter().chain(GLYPHS).chain(["forest-book"]) {
		g.visible(key, false);
	}
	for key in STAINS {
		g.visible(key, false);
	}
	g.visible("forest-whistle", true);
	g.visible("forest-relief", !solved);
	g.visible("forest-roots", !solved);
	g.visible("forest-detail", solved);
	g.visible("forest-shortcut", solved);
	g.visible("forest-pass", solved && crate::chapters::MOUNTAINS);
	set(g, "mountain.active", 0);
	set(g, "mountain.exit", 0);
	g.visible("chroma-marker", true);
	show_horse(g);
	for (i, key) in DROPS.into_iter().enumerate() {
		g.position(
			key,
			if g.get("forest.taken") & (1 << i) == 0 {
				drop_position(g, i)
			} else {
				[0., -120., 0.]
			},
		);
	}
}

fn drop_position(g: &Game<'_>, i: usize) -> [f32; 3] {
	let pair = (g.get("journey.seed").rem_euclid(6) as usize + 2) % 6;
	let spots = [
		[CABIN[0] + 1.25, 0.68, CABIN[1]],
		[FORKS[0][0] + 1., 0.68, FORKS[0][1] + 1.3],
		// The workbench on the outer bend. Keep the seeded slot and taken
		// bit unchanged, including when loading an older checkpoint.
		[10., 0.68, 20.],
	];
	spots[(pair % 3 + i * (1 + pair / 3)) % 3]
}

fn resources(g: &mut Game<'_>, m: &motor::Motion) {
	if g.get("player.mana") < 100 && g.get("stream.active") == 0 {
		let t = g.get("player.regen") + 1;
		if t >= if g.get("chapel.visited")==1 {17} else {24} {
			g.set("player.mana", g.get("player.mana") + 1);
			g.set("player.regen", 0);
		} else {
			g.set("player.regen", t);
		}
	}
	if !inventory::use_potions(g) || !m.grounded {
		return;
	}
	let [x, _, z] = m.eye;
	let mut near = 0;
	for (i, key) in DROPS.into_iter().enumerate() {
		let [a, _, b] = drop_position(g, i);
		let d = (a - x).hypot(b - z);
		if d > 1.35 || g.get("forest.taken") & (1 << i) != 0 {
			continue;
		}
		let count = g.get(BAG[i]);
		if d <= 0.76 && count < 3 {
			g.set(BAG[i], count + 1);
			g.set("forest.taken", g.get("forest.taken") | (1 << i));
			g.position(key, [0., -120., 0.]);
			g.set("inventory.notice", i as i32 + 1);
			g.set("inventory.ticks", 60);
		} else {
			near = i as i32 + if count < 3 { 1 } else { 3 };
		}
	}
	set(g, "inventory.near", near);
}

// Separate a protected clue from open air and a paintable trail marker.
pub const CLUE: i32 = 7;

pub fn target(g: &mut Game<'_>) -> i32 {
	let offset = if g.get("forest.tick") % 2 == 0 {
		0.
	} else {
		0.0001
	};
	g.position("chroma-aim", [0., 0., -3.10 - offset]);
	g.position("combat-aim", [0., 0., -7.51 - offset]);
	let mut mask = g.get("forest.aim");
	for (i, key) in MARKS
		.into_iter()
		.chain(GLYPHS)
		.chain(["forest-horse"])
		.chain(STANDS)
		.enumerate()
	{
		let aim = if i == 6 { "combat-aim" } else { "chroma-aim" };
		if g.exited(key, aim) {
			mask &= !(1 << i);
		}
		if g.entered(key, aim) {
			mask |= 1 << i;
		}
	}
	set(g, "forest.aim", mask);
	// Invisible glyphs retain their sensors. Only a mark already on screen
	// and still held open by Textura can receive a cosmetic paint stroke.
	let mark = (mask & g.get("forest.reveal") & 7).trailing_zeros() as usize;
	if mark < 3 && hands::defending(g) && facing_post(g, mark) {
		0
	} else if mask & 63 != 0 {
		// The first tick of a reveal and the final tree belong to the
		// puzzle. Never pay for a stream or hit a horse behind a clue.
		CLUE
	} else if mask & 64 != 0
		&& g.get("horse.dead") == 0
		&& g.get("forest.solved") == 0
		&& sight(
			g.local_position("forest-horse").unwrap(),
			g.local_position("walker").unwrap(),
		) {
		6
	} else {
		-1
	}
}

// The sensor can overlap through wood. Only the marked face accepts paint.
fn facing_post(g: &Game<'_>, i: usize) -> bool {
	let [x, _, z] = g.local_position("walker").unwrap();
	let [a, _, b] = g.local_position(MARKS[i]).unwrap();
	let [u, v] = FORKS[i];
	(x - a) * (a - u) + (z - b) * (b - v) > 0.
}

pub fn paint(g: &mut Game<'_>) {
	let i = (g.get("forest.aim") & g.get("forest.reveal") & 7).trailing_zeros() as usize;
	if i < 3 {
		g.visible(STAINS[i], true);
		g.tint(STAINS[i], crate::PALETTE[i]);
		g.set("forest.marked", 72);
	}
}

pub(crate) fn show_horse(g: &mut Game<'_>) {
	let dead = g.get("horse.dead") == 1;
	let solved = g.get("forest.solved") == 1;
	if dead || solved {
		encounter_ai::deactivate(g, &encounter_ai::HORSE);
	}
	g.visible("forest-horse", !dead);
	g.visible("forest-cloud", !dead && !solved);
	g.visible("forest-fallen", dead);
	g.visible("forest-blood", dead && solved);
	if dead {
		// Older saves only recorded the longitudinal coordinate of the charge.
		let x = if g.get("horse.fell_x") == 0 {
			HORSE[0]
		} else {
			g.get("horse.fell_x") as f32 / 1000.
		};
		let z = g.get("horse.fell") as f32 / 1000.;
		g.position("forest-fallen", [x, 0.46, z]);
		g.position("forest-blood", [x, 0.025, z]);
	}
}

// The logging track joins the trail at the second fork. Keep the horse
// clear of the trunk even when it pursues a player heading around it.
fn on_track(x: f32, z: f32) -> bool {
	let [a, b] = FORKS[1];
	// Include the turn around the fork. Let a pursuing horse cut across
	// the player’s trail while retaining clearance at both ends of the lane.
	let crossing = (x - a).hypot(z - b) <= 2.68;
	let lane = (HORSE[1] - 3.0..=2.2).contains(&z) && (x - HORSE[0]).abs() <= 1.15;
	// The fork clearing and the patrol strip already have continuous floor.
	// Do not rescan the whole forest trail for every candidate edge.
	let strip = (z - HORSE[1]).abs() < 3.;
	(crossing || lane) && (x - a).hypot(z - b) >= 1.02
		&& if crossing || strip {
			crate::forest_map2::LANDMARKS.iter().all(|&[u,v]| (x-u).hypot(z-v) >= 0.73)
		} else { walkable(x, z, false) }
}

// Occlusion at the post and the wooded edges of the winding approach.
// The perception profile separately handles facing, awareness and hearing.
fn sight([a, _, b]: [f32; 3], [x, _, z]: [f32; 3]) -> bool {
	let length = (a - x).hypot(b - z);
	if length > 15. {
		return false;
	}
	let samples = (length / 0.15).ceil() as i32;
	(1..samples).all(|i| {
		let t = i as f32 / samples as f32;
		walkable(a + t * (x - a), b + t * (z - b), false)
	})
}

// A held tracing remembers the whistle even if the player missed the sill.
// Positive ticks mean the animal is listening. The negative tail prevents
// another call for six seconds, then -1 remembers the answer at the last fork.
const LISTEN: i32 = 300;
const RESTLESS: i32 = -360;

fn can_call(g: &Game<'_>) -> bool {
	let mode = g.get("horse.ai.mode");
	matches!(g.get("forest.call"), 0 | -1)
		&& g.get("horse.dead") == 0
		&& g.get("stream.hit") == 0
		&& mode != Mode::Attack as i32
		&& mode != Mode::Stagger as i32
		&& !(mode == Mode::Warn as i32 && g.get("horse.ai.timer") <= 30)
}

// Clear remembered targets and charge contacts at either end of the truce,
// but never restart a stride or snap the horse to its patrol heading.
fn release_target(g: &mut Game<'_>) {
	let yaw = g.get("horse.ai.yaw");
	let stride = g.get("horse.ai.stride");
	encounter_ai::reset(g, &encounter_ai::HORSE, true);
	set(g, "horse.ai.yaw", yaw);
	set(g, "horse.ai.stride", stride);
	set(g, "horse.hit", 0);
}

fn listen(g: &mut Game<'_>, [a, b]: [f32; 2], player: [f32; 2], left: i32) {
	// Turn toward the glade first. Step off the walking line, soften to a
	// halt, then turn back toward the sound. The same terrain test applies.
	let target = [-24.31, -5.45];
	let distance = (target[0] - a).hypot(target[1] - b);
	let age = LISTEN - left;
	let stride = 0.062 * ((age - 18) as f32 / 21.).clamp(0., 1.)
		* (distance / 0.92).clamp(0., 1.);
	let t = stride / distance.max(0.005);
	let x = a + (target[0] - a) * t;
	let z = b + (target[1] - b) * t;
	let face = if distance < 0.055 { player } else { target };
	encounter_ai::face(g, &encounter_ai::HORSE, [a,b], face);
	let [x,z] = if on_track(x,z) { [x,z] } else { [a,b] };
	let moved = (x-a).hypot(z-b);
	encounter_ai::travel(g, &encounter_ai::HORSE, moved);
	let lift = 0.51 * moved * (age as f32 * 0.15).sin().abs();
	g.position("forest-horse", [x, lift, z]);
	g.position("forest-cloud", [0., 0.92 + lift, 0.]);
	let quiet = (left.min(age) as f32 / 42.).min(1.);
	let hp = g.get("horse.hp") as f32 / 40.;
	g.tint("forest-cloud", [0.34, 0.07 + 0.29 * quiet, 0.57,
		(0.1 + 0.9 * hp) * (1. - 0.56 * quiet)]);
}

fn horse(g: &mut Game<'_>, m: &motor::Motion) {
	if g.get("horse.dead") == 1 {
		return;
	}
	let actor = g.local_position("forest-horse").unwrap();
	let [a, _, b] = actor;
	let [x, y, z] = m.eye;
	let phase = g.get("forest.tick") as f32 * 0.08;
	if g.get("forest.solved") == 1 {
		// The revival teleport is queued until the end of this tick. Do not
		// overwrite it from the old patrol position or slide while standing up.
		if g.get("lumina.bloom") > 0 {
			return;
		}
		// A freed horse can trot alongside on the open lane, with no contact damage.
		let follow = (x - HORSE[0]).abs() < 3. && (z - HORSE[1]).abs() < 7.;
		let goal = if follow {
			(z - 2.85).clamp(HORSE[1] - 2.5, 1.6)
		} else {
			HORSE[1]
		};
		let dz = (goal - b).clamp(-0.045, 0.045);
		let dx = (HORSE[0] - a).clamp(-0.035, 0.035);
		let clear = on_track(a + dx, b + dz);
		encounter_ai::travel(g, &encounter_ai::HORSE, if clear {dx.hypot(dz)} else {0.});
		if clear {
			encounter_ai::face(g, &encounter_ai::HORSE,[a,b],[a+dx,b+dz]);
			let bob = if dz.abs() > 0.01 {
				0.016 * (phase * 2.).sin().abs()
			} else {
				0.
			};
			g.position("forest-horse", [a + dx, bob, b + dz]);
		}
		return;
	}
	let visible = sight(actor, m.eye);
	let provoked = g.get("stream.hit") == 1 && visible;
	let left = g.get("forest.call");
	if left > 0 {
		if provoked || left == 1 {
			release_target(g);
			g.set("forest.call", RESTLESS);
		} else {
			listen(g, [a,b], [x,z], left);
			return;
		}
	}
	let mut hp = g.get("horse.hp");
	if provoked && g.get("stream.clock") % 6 == 0 {
		hp -= 1;
		g.set("horse.hp", hp);
		if hp <= 0 {
			g.set("horse.fell_x", (a * 1000.).round() as i32);
			g.set("horse.fell", (b * 1000.).round() as i32);
			g.set("horse.dead", 1);
			show_horse(g);
			return;
		}
	}
	let step = encounter_ai::update(
		g,
		&encounter_ai::HORSE,
		actor,
		m,
		visible,
		provoked,
		on_track,
	);
	let [hx, hz] = step.pos;
	if step.attack_started {
		set(g, "horse.hit", 0);
	}
	let distance = (x - hx).hypot(z - hz);
	let warning = matches!(step.mode, Mode::Warn);
	let moving = (a - hx).hypot(b - hz) > 0.0001;
	let lift = if warning {
		let progress = 1. - (g.get("horse.ai.timer") as f32 / 72.).clamp(0., 1.);
		0.024 * (std::f32::consts::PI * progress).sin().powi(2)
	} else if moving {
		let speed = if step.attack_active { 3.4 } else { 1.7 };
		0.019 * (phase * speed).sin().abs()
	} else {
		0.
	};
	if [hx, lift, hz] != actor {
		g.position("forest-horse", [hx, lift, hz]);
	}
	if distance <= 17. {
		let strength = hp as f32 / 40.;
		let radius = 0.2 * strength;
		g.position(
			"forest-cloud",
			[
				radius * phase.cos(),
				1. + 0.1 * phase.sin() + lift,
				0.8 * radius * phase.sin(),
			],
		);
		let rgb = if warning {
			[0.68, 0.15, 0.8]
		} else {
			[0.34, 0.07, 0.57]
		};
		g.tint(
			"forest-cloud",
			[rgb[0], rgb[1], rgb[2], 0.1 + 0.9 * strength],
		);
	}
	let stance = g.get("motor.stance").clamp(0, 1000) as f32 / 1000.;
	let feet = y - (1.64 - 0.62 * stance);
	if step.attack_active
		&& visible
		&& {
			let [cx,cz] = encounter_ai::strike_contact(&encounter_ai::HORSE, [a,b],step.pos,m.eye);
			(x-cx).hypot(z-cz) < encounter_ai::reach(&encounter_ai::HORSE)
		}
		&& feet.abs() < 0.8
		&& g.get("horse.hit") == 0
		&& g.get("player.invuln") == 0
	{
		let block = g.get("forest.defend") == 1 && g.get("player.mana") >= 15;
		if block {
			g.set("ward.absorbed", 12);
			encounter_ai::deflect(g, &encounter_ai::HORSE);
			g.set("player.mana", g.get("player.mana") - 15);
			g.set("player.regen", -60);
		}
		g.set("player.hp", g.get("player.hp") - if block { 8 } else { 20 });
		g.set("player.invuln", 48);
		g.set("horse.hit", 1);
	}
}
// The exit stones lie past the split. The two wrong turns at the horse
// must stay available even after the player has read its sideways carving.
const EXITS: [[f32; 2]; 3] = [[-5., 15.], [-18., -8.6], [20., -27.7]];

fn read_trail(g: &mut Game<'_>, shown: i32, near: impl Fn([f32; 2]) -> f32) -> bool {
	let imprint = g.get("forest.imprint");
	if imprint > 0 {
		// Upper bits select the journal drawing. Low seven bits are its lifetime.
		g.set("forest.imprint", if imprint & 127 > 1 { imprint - 1 } else { 0 });
	}
	let read = g.get("forest.read");
	let traced = g.get("forest.tracings");
	// Use the same aiming volume and carved face as the brush. A short
	// glance works while walking, but peripheral reveals and flicks do not.
	let aim = shown & g.get("forest.aim") & !read & 7;
	// A cast copies one mark. Keep the armor up as long as needed to
	// cross safely. Releasing anywhere prepares the next rubbing.
	let focus = g.get("forest.focus");
	let next = if !g.held("defend") {
		0
	} else if focus < 0 {
		-1
	} else if aim != 0 && facing_post(g, aim.trailing_zeros() as usize) {
		if focus >= 4 {
			g.set("forest.read", read | aim);
			-1
		} else {
			focus + 1
		}
	} else {
		0
	};
	set(g, "forest.focus", next);
	for (i, exit) in EXITS.into_iter().enumerate() {
		let bit = 1 << i;
		if traced & bit == 0 && read & bit != 0 && near(exit) < 2.2 {
			g.set("forest.tracings", traced | bit);
			g.set("forest.imprint", (i as i32) << 7 | 116);
			return true;
		}
	}
	false
}

fn puzzle(g: &mut Game<'_>, m: &motor::Motion) -> bool {
	let mut discovery = false;
	let [x, _, z] = m.eye;
	let near = |[a, b]: [f32; 2]| (x - a).hypot(z - b);
	let solved = g.get("forest.solved") == 1;
	let ready = !m.sprinting && !hands::reading(g);
	let known = g.get("textura_unlocked") == 1;
	let shield = known && ready && hands::defending(g) && !crate::chapel::holding(g);
	// A buried socket still has a sensor on the far side of the oak.
	let clearing = near(TREE) <= 8.;
	let tree = known && !solved && clearing && z > SIGILS[1][2];
	let memory = g.get("forest.memory");
	if memory > 0 {
		g.set("forest.memory", memory - 1);
	}
	let call = g.get("forest.call");
	if solved || g.get("horse.dead") != 0 {
		set(g, "forest.call", 0);
	} else if call > 1 {
		g.set("forest.call", call - 1);
	} else if call < -1 {
		g.set("forest.call", call + 1);
	}
	let lesson = g.get("forest.lesson");
	if lesson > 0 {
		g.set(
			"forest.lesson",
			if shield || hands::reading(g) {
				0
			} else {
				lesson - 1
			},
		);
	}
	if tree && g.get("fps.pose") == 7 {
		set(g, "fps.page", 0);
	}
	let compare = g.get("forest.compare");
	if tree && compare == 0 && g.get("forest.consulted") == 0 {
		g.set("forest.compare", 300);
	} else if compare > 0 {
		g.set(
			"forest.compare",
			if !tree || hands::reading(g) || compare == 1 {
				-1
			} else {
				compare - 1
			},
		);
	}
	if g.get("forest.marked") > 0 {
		g.set("forest.marked", g.get("forest.marked") - 1);
	}
	set(g, "forest.defend", shield as i32);
	let book = known && g.get("fps.pose") == 8 && g.get("fps.page") == 0;
	if book {
		set(g, "forest.consulted", 1);
	}
	if book != (g.get("forest.book") == 1) {
		// The native journal draws the full carving above the page mesh.
		g.set("forest.book", book as i32);
	}
	let mut shown = if solved { 56 } else { 0 };
	if shield && !solved {
		for (i, p) in FORKS.into_iter().enumerate() {
			if near(p) <= 8. {
				shown |= 1 << i;
			}
		}
		if tree {
			shown |= 56;
		}
	}
	let changed = shown ^ g.get("forest.reveal");
	if changed & 56 != 0 {
		for socket in SOCKETS {
			let id = g.get(socket);
			if (1..=3).contains(&id) {
				g.visible(PIECES[(id - 1) as usize], shown & 56 != 0);
			}
		}
	}
	if changed != 0 {
		for (i, key) in MARKS.into_iter().chain(GLYPHS).enumerate() {
			if changed & (1 << i) != 0 {
				g.visible(key, shown & (1 << i) != 0);
			}
		}
		g.set("forest.reveal", shown);
	}
	if known && !solved {
		discovery = read_trail(g, shown, near);
	}
	let traced = g.get("forest.tracings");
	let read = g.get("forest.read");
	let guide = if solved && crate::chapters::MOUNTAINS && clearing {
		3
	} else if tree {
		2
	} else if known && !solved && clearing {
		4 // approach the stands before offering to restore the carving
	} else if known && !solved {
		FORKS.into_iter().enumerate().find_map(|(i, p)| {
			let bit = 1 << i;
			if traced & bit != 0 {
				None
			} else if read & bit == 0 && near(EXITS[i]) < 4.6 && near(p) > 3.5 {
				// Catch a missed reading at this fork, before a long walk to the oak.
				Some(-(i as i32 + 1))
			} else if near(p) <= 8. {
				Some(if read & bit != 0 {
					5
				} else if g.get("forest.focus") < 0 {
					6
				} else {
					1
				})
			} else {
				None
			}
		}).unwrap_or(0)
	} else {
		0
	};
	set(g, "forest.guide", guide);
	let rejected = g.get("forest.reject");
	// The low five bits count down a brief trace on the last occupied socket.
	// Keep this independent of whether the placement matches the journal.
	let fit = g.get("forest.fit");
	if fit > 0 {
		g.set("forest.fit", if fit & 31 > 1 { fit - 1 } else { 0 });
	}
	if rejected > 0 {
		g.set("forest.reject", rejected - 1);
		if rejected == 1 {
			for key in GLYPHS {
				g.tint(key, [1.; 4]);
			}
		}
	}
	let mut slots = SOCKETS.map(|key| g.get(key));
	let mut held = g.get("forest.held");
	let action = if tree && shield && traced == 7 && shown & 56 != 0 {
		branch_action(g.get("forest.aim"), slots, held)
	} else {
		None
	};
	// The hitching rail on the outer loop carries the whistle through the
	// trees. It uses the same truce and cooldown and cannot copy a mark.
	let at_rail = near([-31.35, -2.]) < 2.35;
	let prompt = if !ready {
		0
	} else if !known && near(CABIN) < 2.2 {
		1
	} else if let Some(a) = action {
		a.prompt(slots, held)
	} else if (shown & 2 != 0 || at_rail) && shield && !solved && can_call(g) {
		8
	} else if near([-5., 34.]) < 2.14 {
		3
	} else {
		0
	};
	set(g, "hud.interact", prompt);
	if prompt != 0 && g.pressed("interact") {
		set(g, "hud.interact", 0);
		if prompt == 1 {
			g.visible("forest-relief", false);
			g.set("textura_unlocked", 1);
			g.set("forest.lesson", 240);
			set(g, "fps.page", 0);
			g.set("forest.original", 1);
			discovery = true;
		} else if prompt == 3 {
			// Keep the whistle on the sill, even on a return visit.
			if memory == 0 {
				g.set("forest.memory", 165);
				discovery = g.get("forest.whistle") == 0;
				set(g, "forest.whistle", 1);
			}
		} else if prompt == 8 {
			release_target(g);
			g.set("horse.ai.mode", Mode::Patrol as i32);
			g.set("forest.call", LISTEN);
		} else if let Some(a) = action {
			a.apply(&mut slots, &mut held);
			if let BranchAction::Socket(i) = a {
				let trace = if slots[i] != 0 && slots.contains(&0) {
					(i as i32) << 5 | 24
				} else {
					0
				};
				set(g, "forest.fit", trace);
			}
			set(g, "forest.held", held);
			for (key, id) in SOCKETS.into_iter().zip(slots) {
				set(g, key, id);
			}
			display_branches(g, slots, held);
			if rejected > 0 {
				set(g, "forest.reject", 0);
				for key in GLYPHS {
					g.tint(key, [1.; 4]);
				}
			}
			if slots == ORIGINAL {
				set(g, "forest.call", 0);
				g.set("forest.solved", 1);
				set(g, "forest.compare", -1);
				g.visible("forest-detail", true);
				g.visible("forest-shortcut", true);
				g.visible("forest-pass", crate::chapters::MOUNTAINS);
				g.set("forest.root", 100);
				show_horse(g);
				discovery = false;
				checkpoint(g);
			} else if !slots.contains(&0) {
				// Reject the arrangement without identifying individual errors.
				g.set("forest.reject", 96);
				for key in GLYPHS {
					g.tint(key, [1., 0.11, 0.05, 1.]);
				}
			}
		}
	}
	let left = g.get("forest.root");
	if left > 0 {
		// Let the sap reach the root diamond before the last roots sink.
		// Keep the same 100-tick restoration and immediate control.
		let t = (1. - left as f32 / 65.).max(0.);
		g.position(
			"forest-roots",
			[TREE[0], -3. * t * t * (3. - 2. * t), TREE[1] + 6.4],
		);
		if left == 1 {
			g.visible("forest-roots", false);
		}
		g.set("forest.root", left - 1);
	}
	discovery
}

pub fn step(g: &mut Game<'_>) -> Result<(), String> {
	if g.local_position("forest-book")
		.ok_or("Missing original tracing")?[2]
		> -0.38005
	{
		g.position("forest-book", [-0.075, 0.015, -0.3801]);
		let first = g.get("forest.visited") == 0;
		arrive(g);
		if first && !g.held("reduce_motion") {
			opening(g, 420);
		} else {
			set(g, "forest.intro", 0);
		}
		set(g, "forest.active", 1);
		set(g, "forest.visited", 1);
		checkpoint(g);
		return Ok(());
	}
	let remaining = g.get("forest.intro");
	if remaining > 0 {
		opening(
			g,
			if g.pressed("skip_intro") {
				0
			} else {
				remaining - 1
			},
		);
		return Ok(());
	}
	g.set("forest.tick", 1 + g.get("forest.tick") % 36000);
	let m = motor::update(g)?;
	hands::update(g, &m);
	paint_fx::update(g);
	resources(g, &m);
	let discovery = puzzle(g, &m);
	let guard = g.get("player.invuln");
	if guard > 0 {
		g.set("player.invuln", guard - 1);
	}
	horse(g, &m);
	if g.get("player.hp") <= 0 {
		g.travel(crate::FOREST_RETRY);
	} else if discovery {
		g.save();
	}
	Ok(())
}
