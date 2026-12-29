//! The stone crossings share one signed, fixed-width displacement rule.
//! The authored column tops are the support surfaces for the script motor.
use crate::encounter_ai::{self, Mode};
use crate::{hands, inventory, motor, mountain_map::*, paint_fx};
use engine_script_sdk::Game;

const START: [i32; 14] = [-1, -1, -1, -1, 0, 0, 1, -1, 0, 0, 0, 0, 0, 1];
const SPANS: [(usize, usize); 3] = [(0, 3), (3, 7), (7, 14)];
const LIFT: f32 = 1.4;
const VOID: f32 = -100.;
const STOCK: [&str; 2] = ["inventory.health", "inventory.mana"];
const BOTTLES: [&str; 2] = ["mountain-hp", "mountain-mana"];
fn set(g: &mut Game<'_>, k: &str, n: i32) {
	if g.get(k) != n {
		g.set(k, n);
	}
}
fn id(i: usize) -> String {
	format!("mountain-column-{i}")
}
fn ghost(i: usize) -> String {
	format!("mountain-ghost-{i}")
}
fn top(g: &Game<'_>, i: usize) -> f32 {
	g.local_position(&id(i)).unwrap()[1]
}
fn offset(g: &Game<'_>, i: usize) -> i32 {
	((top(g, i) - COLUMNS[i][4]) / LIFT).round() as i32
}
fn bank(_g: &Game<'_>, x: f32, z: f32) -> Option<usize> {
	COLUMNS
		.iter()
		.position(|&[a, b, w, d, _]| (x - a).abs() <= w + 0.16 && (z - b).abs() <= d + 0.06)
}
fn path(x: f32, z: f32) -> f32 {
	let mut highest = VOID;
	// Blender trail strips taper and rotate at joints. A partial footprint
	// supports the player's feet without raising the centre of slopes.
	let mut shoulder = VOID;
	// At the fork the baked trail extends about 1.1 m beyond its strips
	// over the lower lantern landing. At the summit the approach meets
	// the first treads diagonally. Blend support only *on* existing ground.
	let fork = (x + 19.).abs() <= 4.4 && (z + 10.8).abs() <= 4.05;
	let stairs = (x - GATE[0]).abs() < 4.5 && z < -23.;
	let mut approach = VOID;
	for &[a, b, w, d, h, yaw, grade] in FLOORS {
		let dx = x - a;
		let dz = z - b;
		let reach = w + d + if fork || stairs { 2.5 } else { 0.2 };
		if dx.abs() > reach || dz.abs() > reach {
			continue;
		}
		let (s, c) = yaw.sin_cos();
		let v = dx * s + dz * c;
		let u = (dx * c - dz * s).abs();
		let floor = h + grade * v.clamp(-d, d);
		if u <= w + 0.04 && v.abs() <= d + 0.075 {
			highest = highest.max(floor);
		} else if u <= w + 0.20 && v.abs() <= d + 0.15 {
			shoulder = shoulder.max(floor);
		}
		if fork || (stairs && h >= 12.58) {
			let gap = (u - w).max(0.).hypot((v.abs() - d).max(0.));
			let drop = if fork { 0.035 * gap + (gap - 1.10).max(0.) * 0.82 } else { gap * 0.66 };
			approach = approach.max(floor - drop);
		}
	}
	let ground = if highest != VOID { highest } else { shoulder };
	if ground == VOID { VOID } else { ground.max(approach) }
}
pub fn surface(g: &Game<'_>, x: f32, z: f32) -> f32 {
	if let Some(i) = bank(g, x, z) {
		top(g, i)
	} else {
		path(x, z)
	}
}
pub fn contact_surface(x: f32, z: f32) -> crate::movement_audio::Surface {
	use crate::movement_audio::Surface;
	// Moving Terra columns and the cut-stone summit have firm support.
	if COLUMNS
		.iter()
		.any(|&[a, b, w, d, _]| (x - a).abs() <= w + 0.16 && (z - b).abs() <= d + 0.06)
		|| (x > 25. && z < -24.)
	{
		Surface::Stone
	} else {
		Surface::Gravel
	}
}

// The overhang allowed for foot support must not let the camera enter a
// taller neighbour. Use the full body radius against both ends of each
// crossing. A rising stone can approach a stationary player, so always
// allow movement out of an existing overlap.
fn deck_blocked(g: &Game<'_>, from: [f32; 3], x: f32, z: f32, reach: f32) -> bool {
	let approaching = |a: f32, b: f32, w: f32, d: f32| {
		let gap = |x: f32, z: f32| ((x - a).abs() - w).max((z - b).abs() - d);
		let next = gap(x, z);
		next < 0.30 && next < gap(from[0], from[2])
	};
	// The first two floor strips per span are its fixed landings.
	FLOORS[..RESET.len()].iter().any(|&[a, b, w, d, h, _, _]| {
		h > reach && approaching(a, b, w, d)
	}) || COLUMNS.iter().enumerate().any(|(i, &[a, b, w, d, _])| {
		approaching(a, b, w, d) && top(g, i) > reach
	})
}

pub fn clear(g: &Game<'_>, from: [f32; 3], x: f32, z: f32, max: f32, walking: bool) -> bool {
	if quarry_blocked(x,z,0.24) { return false; }
	// Ridge04 summit torch bases. Allow escape from an existing overlap.
	if z < -26. && x > 25. {
		for (a, b) in [(25.79, -26.76), (30.67, -26.76), (25.96, -28.98), (30.84, -28.98)] {
			let gap = (x - a).hypot(z - b);
			if gap < 0.56 && gap < (from[0] - a).hypot(from[2] - b) {
				return false;
			}
		}
	}
	if deck_blocked(g, from, x, z, max + 0.17) {
		return false;
	}
	if (x - GATE[0]).abs() < 4. && z < GATE[2] + 0.7 && g.get("mountain.solved") == 0 {
		return false;
	}
	if let Some(i) = bank(g, x, z) {
		// A lowered deck is deeper than the jump height. Stop a walking
		// approach at the lip, while still allowing a deliberate jump.
		if walking && bank(g, from[0], from[2]).is_none() && offset(g, i) < 0 {
			return false;
		}
		if g.get("mountain.moving") > 0 && (g.get("mountain.center") - i as i32).abs() <= 1 {
			return false;
		}
	}
	let floor = surface(g, x, z);
	if floor == VOID {
		// A missing floor is not a downhill step. Only walking off the
		// moving bridge deck should enter the fall and bank-reset sequence.
		return bank(g, from[0], from[2]).is_some();
	}
	floor <= max + 0.17
}
fn reset(g: &mut Game<'_>, group: usize) {
	set(g, "terra.settle", 0);
	set(g, "terra.queue", 0);
	let (a, b) = SPANS[group];
	for i in a..b {
		let [x, z, _, _, h] = COLUMNS[i];
		let delta = if g.get("mountain.solved") == 1 {
			0
		} else {
			START[i]
		};
		g.position(&id(i), [x, h + LIFT * delta as f32, z]);
	}
}
fn step_span(g: &mut Game<'_>) -> bool {
	let count = g.get("mountain.moving");
	if count == 0 {
		return false;
	}
	let i = g.get("mountain.center") as usize;
	let direction = g.get("mountain.delta") as f32;
	let t = 1. - (count - 1) as f32 / 18.;
	let u = t * t * (3. - 2. * t);
	for j in i - 1..=i + 1 {
		let [x, z, _, _, h] = COLUMNS[j];
		let start = g.get(&format!("terra.start{}", j + 1 - i)) as f32;
		g.position(&id(j), [x, h + LIFT * (start + direction * u), z]);
	}
	g.set("mountain.moving", count - 1);
	if count != 1 {
		return false;
	}
	g.set("terra.settle", 24);
	let group = SPANS.iter().position(|&(a, b)| i >= a && i < b).unwrap();
	let (a, b) = SPANS[group];
	let level = (a..b).all(|j| offset(g, j) == 0);
	if level && group == 2 && g.get("mountain.solved") == 0 {
		g.set("mountain.solved", 1);
		g.set("mountain.wake", 72);
		g.visible("mountain-detail", true);
		g.visible("mountain-gate", false);
		show_goat(g);
		return true;
	}
	false
}

pub fn target(g: &mut Game<'_>) -> i32 {
	let d = if g.get("mountain.tick") % 2 == 0 {
		0.
	} else {
		0.0001
	};
	g.position("mountain-aim", [0., 0., -22. - d]);
	g.position("combat-aim", [0., 0., -7.51 - d]);
	// The level reference remains aimable from steep banks. The second
	// sensor rides the moving deck so its actual top also accepts a cast.
	let mut plane = g.get("mountain.plane");
	let mut deck = g.get("mountain.deck");
	for i in 0..14 {
		for (kind, bits) in [("target", &mut plane), ("top", &mut deck)] {
			let k = format!("mountain-{kind}-{i}");
			if g.exited(&k, "mountain-aim") {
				*bits &= !(1 << i);
			}
			if g.entered(&k, "mountain-aim") {
				*bits |= 1 << i;
			}
		}
	}
	set(g, "mountain.plane", plane);
	set(g, "mountain.deck", deck);
	set(g, "mountain.aim", plane | deck);
	if g.exited("mountain-goat", "combat-aim") {
		set(g, "goat.aim", 0);
	}
	if g.entered("mountain-goat", "combat-aim") {
		set(g, "goat.aim", 1);
	}
	if g.get("goat.aim") == 1 && g.get("mountain.solved") == 0 && g.get("goat.dead") == 0
		&& goat_sight(g.local_position("mountain-goat").unwrap(),g.local_position("walker").unwrap()) {
		6
	} else {
		-1
	}
}
fn landing(x: f32, z: f32) -> Option<usize> {
	RESET.iter().position(|p| (x-p[0]).hypot(z-p[2]) < 6.)
}

pub fn selecting(g: &Game<'_>, x: f32, z: f32) -> bool {
	if g.get("mountain.attack") != 1 || g.get("mountain.solved") == 1 || hands::reading(g) {
		return false;
	}
	landing(x,z).is_some_and(|side| {
		let (a,b) = SPANS[side / 2];
		g.get("mountain.moving") > 0 || (a..b).any(|j| offset(g,j) != 0)
	})
}

fn preview(g: &mut Game<'_>, m: &motor::Motion) {
	let [x, _, z] = m.eye;
	let ready = g.get("mountain.attack") == 1
		&& !hands::reading(g)
		&& !m.sprinting
		&& g.get("mountain.solved") == 0;
	let plane = g.get("mountain.plane");
	let mask = g.get("mountain.aim");
	let aimed = (0..14)
		.filter(|i| mask & (1 << i) != 0)
		.min_by_key(|&i| {
			let edge = SPANS.iter().any(|&(a,b)| i == a || i + 1 == b);
			(edge, plane & (1 << i) == 0, ((x - COLUMNS[i][0]).hypot(z - COLUMNS[i][1]) * 100.) as i32)
		});
	let bank_side = landing(x,z);
	// The diagram and both spell buttons belong to the same landing.
	// A distant ray across a bridge must not turn a ward into a cast.
	let nearby = bank_side.map(|n| n / 2);
	let mut center = None;
	let mut manual = 0;
	let mut heights = 0;
	let mut reverse = false;
	if let Some(span) = nearby {
		let (a,b) = SPANS[span];
		reverse = x > (COLUMNS[a][0] + COLUMNS[b-1][0]) * 0.5;
		for j in a..b {
			heights |= (offset(g,j) + 1) << (2 * (j-a));
		}
		center = aimed.filter(|&i| a <= i && i < b);
		// A/D selection is local to the landing. A fresh mouse target
		// returns control to the reticle without a separate mode switch.
		if bank_side.is_some() && g.get("mountain.attack") == 1 && !hands::reading(g) {
			let old = g.get("mountain.manual") as usize;
			if old > a && old < b-1 && g.get("mountain.previous") == plane {
				manual = old;
			}
			let step = g.pressed("page_right") as i32 - g.pressed("page_left") as i32;
			let nearest = if reverse { b-2 } else { a+1 };
			center = Some(center.unwrap_or(nearest).clamp(a+1,b-2));
			// The moving trio is locked by mountain.center. Let A/D select
			// the next trio during the animation without moving that lock.
			if !m.sprinting && !g.held("city_up") && !g.held("city_down") && step != 0 {
				let dir = if reverse { -step } else { step };
				let prev = if manual != 0 { manual } else { center.unwrap_or(nearest) };
				manual = (prev as i32 + dir).clamp((a+1) as i32, (b-2) as i32) as usize;
			}
			if manual != 0 {
				center = Some(manual);
			}
		}
		// A level crossing stays clear for traversal. The reset stone
		// restores its initial offsets and re-enables targeting.
		if (a..b).all(|j| offset(g, j) == 0) && g.get("mountain.moving") == 0 {
			center = None;
			manual = 0;
		}
	}
	set(g, "mountain.manual", manual as i32);
	set(g, "mountain.previous", plane);
	set(g, "mountain.near", nearby.map_or(0, |n| n as i32 + 1));
	set(g, "mountain.sprinting", m.sprinting as i32);
	set(g, "mountain.heights", heights);
	set(g, "mountain.reverse", reverse as i32);
	// Pack one follow-up as signed (center + 1). The selected trio may change
	// before the lift finishes. Recheck landing, heights and footing at use.
	let moving = g.get("mountain.moving") > 0;
	let mut click = g.pressed("cast") as i32 - g.pressed("defend") as i32;
	let queued = g.get("terra.queue");
	if !ready || center.is_none() {
		set(g, "terra.queue", 0);
	} else if moving {
		if click != 0 {
			set(g, "terra.queue", click * (center.unwrap() as i32 + 1));
		}
	} else if queued != 0 {
		set(g, "terra.queue", 0);
		let next = queued.unsigned_abs() as usize - 1;
		if click == 0 && nearby.is_some_and(|span| {
			let (a,b) = SPANS[span];
			next > a && next < b - 1
		}) {
			center = Some(next);
			click = queued.signum();
		}
	}
	// Keep first-person aiming physical. Only the render viewpoint rises;
	// store the departing bank even after W/S leaves its interaction radius.
	let focusing = ready && center.is_some() && m.grounded && !m.moving
		&& !g.held("city_up") && !g.held("city_down") && bank(g, x, z).is_none();
	let phase = g.get("terra.focus");
	let reduced = g.held("reduce_motion");
	let ticks = phase % 32;
	let next = if focusing {
		let group = nearby.unwrap() as i32;
		let enter = if reduced { 24 } else if phase / 32 == group { (ticks+1).min(24) } else { 1 };
		group * 32 + enter
	} else if reduced || ticks <= 1 || hands::reading(g) {
		0
	} else {
		phase - 1
	};
	set(g, "terra.focus", next);
	let center = center.filter(|_| ready && !moving);
	let standing = center.is_some_and(|i| bank(g,x,z).is_some_and(|j| j.abs_diff(i) <= 1));
	set(g, "mountain.standing", standing as i32);
	let mut group = 0;
	let mut invalid = false;
	let mut visible = 0;
	if let Some(i) = center {
		let span = SPANS.iter().position(|&(a, b)| i >= a && i < b).unwrap();
		let (a, b) = SPANS[span];
		group = span as i32 + 1;
		let edge = i == a || i + 1 == b;
		invalid = edge;
		if !edge {
			visible = 7 << (i - 1);
			let can_raise = (i-1..=i+1).all(|j| offset(g,j) < 1);
			let can_lower = (i-1..=i+1).all(|j| offset(g,j) > -1);
			let dir = can_raise as i32 - can_lower as i32;
			set(g, "mountain.direction", dir);
			invalid = standing || (!can_raise && !can_lower)
				|| (click == 1 && !can_raise) || (click == -1 && !can_lower);
			// Keep a rejected direction visible through its short feedback pulse.
			// A fresh click always tests the stone heights again immediately.
			if click == 0 && visible == g.get("mountain.ghost")
				&& g.get("mountain.invalid") == 1 && g.get("hud.reject") > 0
			{
				invalid = true;
			}
			for j in i - 1..=i + 1 {
				let [cx, cz, _, _, h] = COLUMNS[j];
				let pos = [cx, h + LIFT * (offset(g, j) + dir) as f32 + 0.035, cz];
				let key = ghost(j);
				if g.local_position(&key) != Some(pos) {
					g.position(&key, pos);
				}
				if g.get("mountain.invalid") != invalid as i32 || visible != g.get("mountain.ghost")
				{
					g.tint(
						&key,
						if invalid {
							[1., 0.12, 0.08, 0.65]
						} else {
							[0.19, 1., 0.87, 0.62]
						},
					);
				}
			}
		}
		if click != 0 {
			if invalid {
				set(g, "hud.reject", 16);
			} else {
				for j in i - 1..=i + 1 {
					set(g, &format!("terra.start{}", j + 1 - i), offset(g, j));
				}
				set(g, "mountain.center", i as i32);
				set(g, "mountain.delta", click);
				g.set("mountain.moving", 18);
			}
		}
	}
	let changed = g.get("mountain.ghost") ^ visible;
	for j in 0..14 {
		if changed & (1 << j) != 0 {
			g.visible(&ghost(j), visible & (1 << j) != 0);
		}
	}
	set(g, "mountain.ghost", visible);
	set(g, "mountain.group", group);
	set(g, "mountain.preview", (visible != 0) as i32);
	set(g, "mountain.invalid", invalid as i32);
}

fn checkpoint(g: &mut Game<'_>) {
	set(
		g,
		"mountain.bag",
		g.get(STOCK[0]) | (g.get(STOCK[1]) << 2) | (g.get("mountain.taken") << 4),
	);
	g.save();
}
fn drop_at(g: &Game<'_>, i: usize) -> [f32; 3] {
	let seed = (g.get("journey.seed").rem_euclid(6) as usize + 4) % 6;
	POTIONS[(seed % 3 + i * (1 + seed / 3)) % 3]
}
fn resources(g: &mut Game<'_>, m: &motor::Motion) {
	if g.get("stream.active") == 0 && g.get("player.mana") < 100 {
		let t = g.get("player.regen") + 1;
		if t >= if g.get("chapel.visited") == 1 { 17 } else { 20 } {
			g.set("player.mana", g.get("player.mana") + 1);
			g.set("player.regen", 0);
		} else {
			g.set("player.regen", t);
		}
	}
	if !inventory::use_potions(g) || !m.grounded {
		return;
	}
	let [x, y, z] = m.eye;
	let mut near = 0;
	for i in 0..2 {
		let [a, h, b] = drop_at(g, i);
		let d = (x - a).hypot(z - b);
		if d > 1.35 || (y - h).abs() > 2. || g.get("mountain.taken") & (1 << i) != 0 {
			continue;
		}
		let n = g.get(STOCK[i]);
		if n < 3 && d < 0.8 {
			g.set(STOCK[i], n + 1);
			g.set("mountain.taken", g.get("mountain.taken") | 1 << i);
			g.position(BOTTLES[i], [0., -120., 0.]);
			set(g, "inventory.notice", i as i32 + 1);
			g.set("inventory.ticks", 60);
		} else {
			near = i as i32 + if n >= 3 { 3 } else { 1 };
		}
	}
	set(g, "inventory.near", near);
}

pub(crate) fn show_goat(g: &mut Game<'_>) {
	let dead = g.get("goat.dead") == 1;
	let solved = g.get("mountain.solved") == 1;
	if dead || solved {
		encounter_ai::deactivate(g, &encounter_ai::GOAT);
	}
	g.visible("mountain-goat", !dead);
	g.visible("mountain-cloud", !solved && !dead);
	g.visible("mountain-fallen", dead);
	g.visible("mountain-blood", dead && solved);
	if dead {
		let x = g.get("goat.x") as f32 / 1000.;
		let z = g.get("goat.z") as f32 / 1000.;
		let y = path(x, z);
		g.position("mountain-fallen", [x, y + 0.4, z]);
		g.position("mountain-blood", [x, y + 0.04, z]);
	}
}

// Plan-view bounds fitted to the exposed stones in Ridge01_7_9,
// Ridge01_8_9 and Ridge09_7_9. The western walking route stays open.
const QUARRY_STONES: [[f32; 3]; 5] = [
	[-36.04, -3.34, 0.26],
	[-35.40, -2.87, 0.31],
	[-35.19, -2.06, 0.30],
	[-36.32, -2.04, 0.47],
	[-36.12, -1.21, 0.44],
];

fn quarry_blocked(x: f32, z: f32, radius: f32) -> bool {
	QUARRY_STONES.iter().any(|&[a,b,r]| (x-a).hypot(z-b) < r+radius)
}

fn goat_sight([a,y,b]: [f32;3], [x,eye,z]: [f32;3]) -> bool {
	let n = ((a-x).hypot(b-z)*10.).ceil() as i32;
	n <= 150 && (1..n).all(|i| {
		let t = i as f32/n as f32;
		let (u,v) = (a+(x-a)*t,b+(z-b)*t);
		!quarry_blocked(u,v,0.) && path(u,v) < y + 1. + (eye-y-1.)*t
	})
}

fn goat_clear(x: f32, z: f32) -> bool {
	// Keep the hooves on the fixed cliff shelf even during a Terra shove.
	(x - GOAT[0]).abs() <= 2.7
		&& (z - GOAT[2]).abs() <= 2.9
		&& !quarry_blocked(x,z,0.32)
		// The rectangular quarry deck covers z through 0.90. Leave 0.34m
		// for hooves, then follow the narrower centre of the approach ramp.
		// Do not rescan all 440 floors for every routing sample.
		&& (z <= 0.56 || (x + 38.0 - 0.65*z).abs() <= 1.4)
}

fn set_goat(g: &mut Game<'_>, x: f32, z: f32, lift: f32) {
	let pos = [x, path(x, z) + lift, z];
	if g.local_position("mountain-goat") != Some(pos) {
		g.position("mountain-goat", pos);
	}
	set(g, "goat.x", (x * 1000.) as i32);
	set(g, "goat.z", (z * 1000.) as i32);
}

fn headbutt(g: &mut Game<'_>, m: &motor::Motion, [a, b]: [f32; 2]) {
	let [x, eye, z] = m.eye;
	let foot = eye - 1.64 + 0.62 * g.get("motor.stance") as f32 / 1000.;
	if g.get("goat.hit") != 0
		|| g.get("player.invuln") > 0
		|| (x - a).hypot(z - b) >= 1.32
		|| (foot - path(a, b)).abs() > 0.95
	{
		return;
	}
	let armor = g.get("forest.defend") == 1 && g.get("player.mana") >= 15;
	if armor {
		g.set("ward.absorbed", 15);
		encounter_ai::deflect(g, &encounter_ai::GOAT);
		g.set("player.mana", g.get("player.mana") - 15);
		set(g, "player.regen", -60);
	}
	g.set(
		"player.hp",
		g.get("player.hp") - if armor { 10 } else { 25 },
	);
	g.set("goat.hit", 1);
	g.set("player.invuln", 48);
}

fn goat(g: &mut Game<'_>, m: &motor::Motion) {
	if g.get("goat.dead") == 1 || g.get("mountain.solved") == 1 {
		return;
	}
	let [x, _, z] = m.eye;
	let actor @ [a, y, b] = g.local_position("mountain-goat").unwrap();
	let d = (a - x).hypot(b - z).max(0.01);
	let sight = d <= 15. && goat_sight(actor,m.eye);
	let provoked = g.get("stream.hit") == 1 && sight;
	let mut hp = g.get("goat.hp");
	if provoked && g.get("stream.clock") % 6 == 0 {
		hp -= 1;
		g.set("goat.hp", hp);
		if hp == 0 {
			g.set("goat.dead", 1);
			show_goat(g);
			return;
		}
	}
	let phase = g.get("mountain.tick") as f32 * 0.1;
	if d <= 14. {
		g.position(
			"mountain-cloud",
			[
				0.18 * phase.sin(),
				0.9 + 0.07 * phase.cos(),
				0.14 * phase.cos(),
			],
		);
		g.tint(
			"mountain-cloud",
			[0.34, 0.07, 0.57, 0.1 + 0.9 * hp as f32 / 50.],
		);
	}
	if g.get("mountain.attack") == 1
		&& sight
		&& g.get("goat.aim") == 1
		&& !selecting(g,x,z)
		&& g.get("mountain.aim") == 0
		&& !crate::chapel::holding(g)
		&& g.pressed("cast")
		&& !m.sprinting
		&& !hands::reading(g)
	{
		let mana = g.get("player.mana");
		if g.get("terra.cooldown") != 0 || mana < 20 {
			set(g, "hud.reject", 15);
		} else {
			g.set("player.mana", mana - 20);
			set(g, "player.regen", -60);
			g.set("terra.cooldown", 120);
			encounter_ai::stagger(g, &encounter_ai::GOAT, 60);
			set(g, "goat.dx", (2500. * (a - x) / d) as i32);
			set(g, "goat.dz", (2500. * (b - z) / d) as i32);
		}
	}
	let step = encounter_ai::update(
		g,
		&encounter_ai::GOAT,
		actor,
		m,
		sight,
		provoked,
		goat_clear,
	);
	let mut pos = step.pos;
	if matches!(step.mode, Mode::Stagger) && g.get("terra.cooldown") > 108 {
		// Twelve 25 cm steps. An obstruction ends the shove, not the stagger.
		let nx = a + g.get("goat.dx") as f32 / 10000.;
		let nz = b + g.get("goat.dz") as f32 / 10000.;
		if goat_clear(nx, nz) {
			pos = [nx, nz];
		} else {
			set(g, "goat.dx", 0);
			set(g, "goat.dz", 0);
		}
	}
	let lift = if matches!(step.mode, Mode::Warn) {
		0.023 * (phase * 2.).sin().abs()
	} else {
		0.
	};
	if pos != [a, b] || lift != 0. || y != path(a, b) {
		set_goat(g, pos[0], pos[1], lift);
	}
	if step.attack_started {
		set(g, "goat.hit", 0);
	}
	if step.attack_active {
		headbutt(g, m, encounter_ai::contact([a,b],pos,m.eye));
	}
}

fn opening(g: &mut Game<'_>, ticks: i32) {
	let t = 1. - ticks as f32 / 420.;
	let s = t * t * (3. - 2. * t);
	g.position(
		"walker",
		if ticks == 0 {
			[0., 1.695, 56.2]
		} else {
			[2. + 3.6 * s, 17. - 13.3 * s, -11. + 57. * s]
		},
	);
	set(g, "mountain.intro", ticks);
	if ticks == 0 || ticks == 420 {
		g.visible(hands::HANDS, ticks == 0);
		g.visible("chroma-marker", ticks == 0);
	}
}

pub fn enter(g: &mut Game<'_>) -> Result<(), String> {
	g.position("mountain-aim", [0., 0., -21.99]);
	Ok(())
}

fn arrive(g: &mut Game<'_>) {
	let first = g.get("mountain.visited") == 0;
	let solved = g.get("mountain.solved") == 1;
	for k in [
		"forest.active",
		"forest.defend",
		"forest.reject",
		"forest.intro",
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
		"mountain.aim",
		"mountain.plane",
		"mountain.deck",
		"mountain.previous",
		"mountain.manual",
		"mountain.near",
		"mountain.tick",
		"mountain.wake",
		"mountain.moving",
		"terra.queue",
		"terra.focus",
		"mountain.preview",
		"mountain.ghost",
		"mountain.invalid",
		"mountain.group",
		"mountain.exit",
		"mountain.intro",
		"terra.cooldown",
		"goat.hit",
		"goat.dx",
		"goat.dz",
		"goat.aim",
	] {
		set(g, k, 0);
	}
	inventory::clear_feedback(g);
	for k in [
		"forest.solved",
		"forest.visited",
		"chroma_unlocked",
		"valley_solved",
		"textura_unlocked",
		"mountain.active",
		"mountain.visited",
		"mountain.direction",
	] {
		set(g, k, 1);
	}
	if !solved {
		set(g, "player.hp", 100);
		set(g, "player.mana", 100);
		set(g, "goat.hp", 50);
		set(g, "goat.dead", 0);
		set_goat(g, GOAT[0], GOAT[2], 0.);
		if !first {
			let bag = g.get("mountain.bag");
			set(g, STOCK[0], bag & 3);
			set(g, STOCK[1], (bag >> 2) & 3);
			set(g, "mountain.taken", bag >> 4);
		}
	}
	encounter_ai::reset(g, &encounter_ai::GOAT, !solved);
	set(g, "terra_unlocked", solved as i32);
	set(g, "mountain.attack", solved as i32);
	for group in 0..3 {
		reset(g, group);
	}
	for i in 0..14 {
		g.visible(&ghost(i), false);
	}
	g.visible("mountain-terra", !solved);
	g.visible("mountain-detail", solved);
	g.visible("mountain-gate", !solved);
	g.visible("mountain-ear", g.get("mountain.ear") == 0);
	show_goat(g);
	for i in 0..2 {
		g.position(
			BOTTLES[i],
			if g.get("mountain.taken") & (1 << i) != 0 {
				[0., -120., 0.]
			} else {
				drop_at(g, i)
			},
		);
	}
	opening(
		g,
		if first && !g.held("reduce_motion") {
			420
		} else {
			0
		},
	);
	checkpoint(g);
}

fn recover(g: &mut Game<'_>, x: f32, z: f32) {
	let sx = g.get("mountain.safe_x") as f32 / 1000.;
	let sz = g.get("mountain.safe_z") as f32 / 1000.;
	let h = path(sx, sz);
	g.position(
		"walker",
		if h == VOID {
			[0., 1.695, 56.2]
		} else {
			[sx, h + 1.64, sz]
		},
	);
	set(g, "motor.stance", 0);
	set(g, "motor.vy", 0);
	set(g, "motor.jump", 0);
	set(g, "motor.glide", 0);
	if g.get("mountain.solved") == 0 {
		for (group, &(a, b)) in SPANS.iter().enumerate() {
			if (z - COLUMNS[a][1]).abs() < 6.
				&& x > COLUMNS[a][0] - 5.
				&& x < COLUMNS[b - 1][0] + 5.
			{
				set(g, "mountain.moving", 0);
				reset(g, group);
				break;
			}
		}
	}
}
fn interact(g: &mut Game<'_>, m: &motor::Motion) {
	let [x, _, z] = m.eye;
	let near = |[a, _, b]: [f32; 3]| (x - a).hypot(z - b);
	let ready = !m.sprinting && !hands::reading(g) && m.grounded;
	let stone = RESET.iter().position(|&p| near(p) < 1.75);
	let prompt = if !ready {
		0
	} else if g.get("terra_unlocked") == 0 && near(TERRA) < 2.65 {
		4
	} else if g.get("mountain.solved") == 0 && match bank(g,x,z) {
		Some(i) => offset(g,i) < 0,
		None => stone.is_some(),
	} {
		5
	} else if near(EAR) < 1.65 && g.get("mountain.ear") == 0 {
		6
	} else {
		0
	};
	set(g, "hud.interact", prompt);
	if prompt != 0 && g.pressed("interact") {
		match prompt {
			4 => {
				g.set("terra_unlocked", 1);
				g.set("mountain.wheel_hint", 300);
				g.visible("mountain-terra", false);
				set(g, "mountain.attack", 1);
			}
			5 => {
				if bank(g,x,z).is_some() {
					recover(g,x,z);
				} else if let Some(side) = stone {
					set(g, "mountain.moving", 0);
					reset(g, side / 2);
				}
			}
			_ => {
				g.set("mountain.ear", 1);
				g.visible("mountain-ear", false);
			}
		}
		set(g, "hud.interact", 0);
	}
	hands::equip(g);
	// A held lower click must not start armor when the last stones settle.
	if !g.held("defend") {
		set(g, "mountain.lower_held", 0);
	} else if selecting(g,x,z) {
		set(g, "mountain.lower_held", 1);
	}
	let defend = !crate::chapel::holding(g) && !m.sprinting && !hands::reading(g) && hands::defending(g)
		&& g.get("mountain.lower_held") == 0;
	set(g, "forest.defend", defend as i32);
	let style = g.get("mountain.attack");
	if g.get("mountain.style") != style {
		g.tint(
			"chroma-marker",
			if style == 1 {
				[1., 0.5, 0.11, 1.]
			} else {
				[1.; 4]
			},
		);
		set(g, "mountain.style", style);
	}
}
pub fn step(g: &mut Game<'_>) -> Result<(), String> {
	if g.local_position("mountain-aim")
		.ok_or("Missing Terra probe")?[2]
		> -21.995
	{
		g.position("mountain-aim", [0., 0., -22.]);
		arrive(g);
		return Ok(());
	}
	let intro = g.get("mountain.intro");
	if intro > 0 {
		opening(
			g,
			if g.pressed("skip_intro") {
				0
			} else {
				intro - 1
			},
		);
		return Ok(());
	}
	set(g, "mountain.tick", 1 + g.get("mountain.tick") % 36000);
	// The chest gem floats independently of the ground-level interaction anchor.
	if g.get("terra_unlocked") == 0 {
		let tick = if g.held("reduce_motion") { 0 } else { g.get("mountain.tick") % 180 };
		let phase = std::f32::consts::TAU * tick as f32 / 180.;
		let glow = 0.88 + 0.12 * (2. * phase).cos();
		g.position("mountain-terra", [5.6, 5.77 + 0.105 * phase.sin(), 40.73]);
		g.tint("mountain-terra", [1., glow, glow * glow, 1.]);
	}
	let m = motor::update(g)?;
	let [x, y, z] = m.eye;
	let floor = surface(g, x, z);
	if floor == VOID && y < g.get("mountain.safe_y") as f32 / 1000. - 1.7 {
		recover(g, x, z);
		return Ok(());
	}
	if m.grounded && bank(g, x, z).is_none() && floor != VOID {
		set(g, "mountain.safe_x", (x * 1000.) as i32);
		set(g, "mountain.safe_z", (z * 1000.) as i32);
		set(g, "mountain.safe_y", (floor * 1000.) as i32);
	}
	for k in ["player.invuln", "terra.cooldown", "mountain.wheel_hint", "terra.settle", "mountain.wake"] {
		if g.get(k) > 0 {
			g.set(k, g.get(k) - 1);
		}
	}
	interact(g, &m);
	hands::update(g, &m);
	paint_fx::update(g);
	resources(g, &m);
	let solved = step_span(g);
	preview(g, &m);
	goat(g, &m);
	if g.get("player.hp") <= 0 {
		g.travel(crate::MOUNTAIN_RETRY);
	} else if solved {
		checkpoint(g);
	}
	if g.get("mountain.solved") == 1 && m.grounded && (x - GATE[0]).abs() < 2. && z < GATE[2] - 0.45
	{
		if crate::chapters::CHAPEL {
			if g.get("player.hp") > 0 && !hands::reading(g) {
				crate::inventory::commit(g);
				g.travel(crate::CHAPEL);
			}
		} else {
			set(g, "mountain.exit", 1);
		}
	}
	Ok(())
}
