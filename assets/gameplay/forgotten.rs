//! Forgotten Forest. All coordinates are in metres on the XZ plane.
use crate::{
	forest_map2::{CABIN, FORKS, HORSE, PATH, SHORTCUT, TREE},
	hands, inventory, motor, paint_fx,
};
use engine_script_sdk::Game;

const MARKS: [&str; 3] = ["forest-mark-0", "forest-mark-1", "forest-mark-2"];
const STAINS: [&str; 3] = ["forest-paint-0", "forest-paint-1", "forest-paint-2"];
const GLYPHS: [&str; 3] = ["forest-sigil-0", "forest-sigil-1", "forest-sigil-2"];
const DROPS: [&str; 2] = ["forest-hp", "forest-mana"];
const BAG: [&str; 2] = ["inventory.health", "inventory.mana"];

fn set(g: &mut Game<'_>, key: &str, n: i32) {
	if g.get(key) != n {
		g.set(key, n);
	}
}

fn on_path(path: &[[f32; 4]], x: f32, z: f32) -> bool {
	path.iter().any(|&[a, b, c, d]| {
		if x < a.min(c) - 1.55 || x > a.max(c) + 1.55 || z < b.min(d) - 1.55 || z > b.max(d) + 1.55
		{
			return false;
		}
		let (dx, dz) = (c - a, d - b);
		let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz).max(0.0001)).clamp(0., 1.);
		(x - a - t * dx).hypot(z - b - t * dz) <= 1.55
	})
}

pub fn contact_surface(x: f32, z: f32, solved: bool) -> crate::movement_audio::Surface {
	use crate::movement_audio::Surface;
	let dist = |[a, b]: [f32; 2]| (x - a).hypot(z - b);
	if (solved && (x + 7.8).abs() <= 1.9 && (-53.0..=-44.0).contains(&z))
		|| dist(TREE) <= 5.
		|| dist(CABIN) <= 1.7
		|| FORKS.iter().any(|&p| dist(p) < 3.)
		|| on_path(PATH, x, z)
		|| (solved && on_path(SHORTCUT, x, z))
	{
		Surface::Dirt
	} else {
		Surface::Grass
	}
}

pub fn walkable(x: f32, z: f32, solved: bool) -> bool {
	let dist = |[a, b]: [f32; 2]| (x - a).hypot(z - b);
	if dist(TREE) < 2.2 || FORKS.iter().any(|&p| dist(p) < 0.65) {
		return false;
	}
	dist(TREE) <= 5.
		|| dist(CABIN) <= 1.7
		|| FORKS.iter().any(|&p| dist(p) < 3.)
		|| ((x - HORSE[0]).abs() <= 1.35 && (z - HORSE[1]).abs() < 3.0)
		|| on_path(PATH, x, z)
		|| (solved && on_path(SHORTCUT, x, z))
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
		"forest.reveal",
		"forest.book",
		"forest.tick",
		"forest.root",
		"horse.charge",
		"horse.hit",
		"horse.provoked",
	] {
		set(g, key, 0);
	}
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
	g.visible("forest-whistle", g.get("forest.whistle") == 0);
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
		[17.1, 0.68, 17.5],
	];
	spots[(pair % 3 + i * (1 + pair / 3)) % 3]
}

fn resources(g: &mut Game<'_>, m: &motor::Motion) {
	if g.get("player.mana") < 100 && g.get("stream.active") == 0 {
		let t = g.get("player.regen") + 1;
		if t >= 24 {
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

pub fn target(g: &mut Game<'_>) -> i32 {
	let offset = if g.get("forest.tick") % 2 == 0 {
		0.
	} else {
		0.0001
	};
	g.position("chroma-aim", [0., 0., -2.15 - offset]);
	g.position("combat-aim", [0., 0., -7.51 - offset]);
	let mut mask = g.get("forest.aim");
	for (i, key) in MARKS
		.into_iter()
		.chain(GLYPHS)
		.chain(["forest-horse"])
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
	if mask & 7 != 0 {
		0
	} else if mask & 64 != 0 && g.get("horse.dead") == 0 && g.get("forest.solved") == 0 {
		6
	} else {
		-1
	}
}

pub fn paint(g: &mut Game<'_>) {
	let i = (g.get("forest.aim") & 7).trailing_zeros() as usize;
	if i < 3 {
		g.visible(STAINS[i], true);
		g.tint(STAINS[i], crate::PALETTE[i]);
	}
}

fn show_horse(g: &mut Game<'_>) {
	let dead = g.get("horse.dead") == 1;
	g.visible("forest-horse", !dead);
	g.visible("forest-cloud", !dead && g.get("forest.solved") == 0);
	g.visible("forest-fallen", dead);
	g.visible("forest-blood", dead && g.get("forest.solved") == 1);
	if dead {
		let z = g.get("horse.fell") as f32 / 1000.;
		g.position("forest-fallen", [HORSE[0], 0.46, z]);
		g.position("forest-blood", [HORSE[0], 0.025, z]);
	}
}

fn horse(g: &mut Game<'_>, m: &motor::Motion) {
	if g.get("horse.dead") == 1 {
		return;
	}
	let [x, _, z] = m.eye;
	let [a, b] = HORSE;
	let phase = g.get("forest.tick") as f32 * 0.08;
	if g.get("forest.solved") == 1 {
		g.position("forest-horse", [a, 0., b + 0.4 * (phase * 0.15).sin()]);
		return;
	}
	let near = (x - a).hypot(z - b);
	let mut t = g.get("horse.charge");
	let mut hp = g.get("horse.hp");
	if g.get("stream.hit") == 1 && near < 13. {
		set(g, "horse.provoked", 1);
		if g.get("stream.clock") % 6 == 0 {
			hp -= 1;
			g.set("horse.hp", hp);
			if hp <= 0 {
				let pos = g.local_position("forest-horse").unwrap();
				g.set("horse.fell", (pos[2] * 1000.) as i32);
				g.set("horse.dead", 1);
				show_horse(g);
				return;
			}
		}
	}
	if near > 16. {
		return;
	}
	if t == 0 && (near < if g.held("crouch") { 2. } else { 7. } || g.get("horse.provoked") == 1) {
		t = 1;
		set(g, "horse.hit", 0);
		set(g, "horse.provoked", 0);
	}
	let u = match t {
		0 => 0.,
		1..=72 => -0.14 * (phase * 2.).sin().abs(),
		73..=124 => (t - 72) as f32 / 52.,
		125..=174 => 1.,
		_ => 1. - (t - 174) as f32 / 70.,
	};
	let hz = b - 3. + 6. * u;
	let bounce = if (1..=72).contains(&t) {
		0.15 * (phase * 2.).sin().abs()
	} else if t > 72 {
		0.08 * (phase * 4.).sin().abs()
	} else {
		0.
	};
	g.position("forest-horse", [a, bounce, hz]);
	g.position(
		"forest-cloud",
		[
			0.2 * phase.cos(),
			1. + 0.1 * phase.sin(),
			0.16 * phase.sin(),
		],
	);
	let strength = hp as f32 / 40.;
	g.tint("forest-cloud", [0.34, 0.07, 0.57, 0.1 + 0.9 * strength]);
	if (73..=124).contains(&t) && g.get("horse.hit") == 0 && (x - a).hypot(z - hz) < 1.35 {
		let block = g.get("forest.defend") == 1 && g.get("player.mana") >= 15;
		if block {
			g.set("player.mana", g.get("player.mana") - 15);
			g.set("player.regen", -60);
		}
		g.set("player.hp", g.get("player.hp") - if block { 8 } else { 20 });
		g.set("player.invuln", 48);
		g.set("horse.hit", 1);
	}
	if t > 0 {
		g.set("horse.charge", if t >= 244 { 0 } else { t + 1 });
	}
}

fn puzzle(g: &mut Game<'_>, m: &motor::Motion) -> bool {
	let mut discovery = false;
	let [x, _, z] = m.eye;
	let near = |[a, b]: [f32; 2]| (x - a).hypot(z - b);
	let solved = g.get("forest.solved") == 1;
	let ready = !m.sprinting && !hands::reading(g);
	let known = g.get("textura_unlocked") == 1;
	let shield = known && ready && g.held("defend");
	if shield != (g.get("forest.defend") == 1) {
		g.tint(
			"chroma-marker",
			if shield {
				[0.26, 1., 0.54, 1.]
			} else {
				[1.; 4]
			},
		);
		g.set("forest.defend", shield as i32);
	}
	let book = known && g.get("fps.pose") == 8 && g.get("fps.page") == 0;
	if book != (g.get("forest.book") == 1) {
		g.visible("forest-book", book);
		g.set("forest.book", book as i32);
	}
	let mut shown = 0;
	if shield {
		for (i, p) in FORKS.into_iter().enumerate() {
			if near(p) <= 8. {
				shown |= 1 << i;
			}
		}
		if near(TREE) <= 8. {
			shown |= 56;
		}
	}
	let changed = shown ^ g.get("forest.reveal");
	if changed != 0 {
		for (i, key) in MARKS.into_iter().chain(GLYPHS).enumerate() {
			if changed & (1 << i) != 0 {
				g.visible(key, shown & (1 << i) != 0);
			}
		}
		g.set("forest.reveal", shown);
		let seen = g.get("forest.tracings") | (shown & 7);
		if seen != g.get("forest.tracings") {
			g.set("forest.tracings", seen);
			discovery = true;
		}
	}
	let rejected = g.get("forest.reject");
	if rejected > 0 {
		g.set("forest.reject", rejected - 1);
		if rejected == 1 {
			for key in GLYPHS {
				g.tint(key, [1.; 4]);
			}
		}
	}
	let aimed = g.get("forest.aim") & shown & 56;
	let prompt = if !ready {
		0
	} else if !known && near(CABIN) < 2.2 {
		1
	} else if !solved && aimed.count_ones() == 1 {
		2
	} else if g.get("forest.whistle") == 0 && near([-5., 34.]) < 1.7 {
		3
	} else {
		0
	};
	set(g, "hud.interact", prompt);
	if prompt != 0 && g.pressed("interact") {
		match prompt {
			1 => {
				g.visible("forest-relief", false);
				g.set("textura_unlocked", 1);
				set(g, "fps.page", 0);
				g.set("forest.original", 1);
				discovery = true;
			}
			2 if aimed == 16 => {
				g.set("forest.solved", 1);
				g.visible("forest-detail", true);
				g.visible("forest-shortcut", true);
				g.visible("forest-pass", crate::chapters::MOUNTAINS);
				g.set("forest.root", 100);
				show_horse(g);
				discovery = false;
				checkpoint(g);
			}
			2 => {
				g.set("forest.reject", 24);
				g.tint(
					GLYPHS[aimed.trailing_zeros() as usize - 3],
					[1., 0.11, 0.05, 1.],
				);
			}
			_ => {
				g.visible("forest-whistle", false);
				g.set("forest.whistle", 1);
				discovery = true;
			}
		}
	}
	let left = g.get("forest.root");
	if left > 0 {
		let t = 1. - left as f32 / 100.;
		g.position(
			"forest-roots",
			[TREE[0], -3. * t * t * (3. - 2. * t), TREE[1] + 5.],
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
