//! A finite supply of light. Every link costs a ray, including the seal.
//! The player may walk or read indefinitely between transfers.
use crate::{chapel_map::*, hands, inventory, motor, paint_fx};
use engine_script_sdk::Game;

const LINKS: [(usize, usize); 20] = [
	(0, 1),
	(1, 5),
	(5, 8),
	(8, 12),
	(12, 15),
	(0, 2),
	(2, 6),
	(6, 9),
	(9, 10),
	(10, 13),
	(13, 15),
	(0, 3),
	(3, 4),
	(4, 7),
	(7, 11),
	(11, 14),
	(14, 15),
	(2, 4),
	(5, 9),
	(10, 11),
];
const PARK: [f32; 3] = [0., -100., 0.];
const REACH: f32 = 9.;
fn set(g: &mut Game<'_>, key: &str, value: i32) {
	if g.get(key) != value {
		g.set(key, value);
	}
}
fn tick(g: &mut Game<'_>, key: &str) {
	let n = g.get(key);
	if n > 0 {
		g.set(key, n - 1);
	}
}
fn distance([x, y, z]: [f32; 3], [a, b, c]: [f32; 3]) -> f32 {
	(x - a).hypot(z - c).hypot(y - b)
}
fn linked(a: usize, b: usize) -> bool {
	LINKS.contains(&(a.min(b), a.max(b)))
}
fn display(g: &mut Game<'_>, rod: usize, rays: i32) {
	let old = g.get("chapel.rod") as usize;
	let p = if rays > 0 { RODS[rod] } else { PARK };
	g.position("chapel-light", p);
	// Reuse the priest's offering lamp. A spent chain returns the same light to A.
	if rays > 0 && rod != 15 {
		let [x, y, z] = p;
		g.position("chroma-light", [x, y - 0.39, z]);
		// Each spent ray shrinks the pool of light on the stone. The last
		// usable ray still illuminates its own pedestal.
		let charge = (rays - 1) as f32 / 5.;
		g.light("chroma-light", true, 1.2 + 2.4 * charge, [1., 0.52 + 0.12 * charge, 0.18]);
	}
	for i in 0..6 {
		g.position(&format!("chapel-ray-{i}"), if i < rays { p } else { PARK });
	}
	for (a, b) in LINKS {
		let on = rod != 15 && rays > 0 && (a == rod || b == rod);
		if on || a == old || b == old {
			g.position(
				&format!("chapel-link-{a}-{b}"),
				if on { [0.; 3] } else { PARK },
			);
		}
	}
	set(g, "chapel.rod", rod as i32);
	set(g, "chapel.rays", rays);
}
fn sunlight(g: &mut Game<'_>, t: f32) {
	let s = t * t * (3. - 2. * t);
	let [x, y, z] = RODS[15];
	// The leading edge illuminates the actual stone and grass beneath the beam.
	if t < 1. {
		let front = z + (PRIEST[2] - z) * s;
		let lateral = PRIEST[0] * s;
		g.position("chroma-light", [lateral, ground(lateral, front) + 1.15, front]);
		g.light("chroma-light", true, 6. * (1. - s * s), [1., 0.74, 0.36]);
	} else {
		g.light("chroma-light", false, 0., [1., 0.74, 0.36]);
	}
	g.position("chapel-door-left", [x - 0.95 * s, y, z]);
	g.position("chapel-door-right", [x + 0.95 * s, y, z]);
	g.light(
		SUN,
		true,
		0.35 + 1.65 * s,
		[0.59 + 0.41 * s, 0.68 + 0.20 * s, 1. - 0.32 * s],
	);
}
fn checkpoint(g: &mut Game<'_>) {
	inventory::commit(g);
	g.save();
}
fn transfer(g: &mut Game<'_>, target: usize) {
	let remaining = g.get("chapel.rays") - 1;
	if remaining <= 0 {
		let last = g.get("chapel.rod");
		set(g, "chapel.from", target as i32);
		set(g, "chapel.return", last);
		set(g, "chapel.pulse", if g.held("reduce_motion") { 0 } else { 30 });
		display(g, 0, 6);
		g.set("chapel.fade", 105);
	} else {
		if !g.held("reduce_motion") {
			let from = g.get("chapel.rod");
			set(g, "chapel.from", from);
			set(g, "chapel.pulse", 30);
		}
		display(g, target, remaining);
		if target == 15 {
			g.position("chapel-seal", PARK);
			g.set("chapel.solved", 1);
			g.set("chapel.dawn", if g.held("reduce_motion") { 1 } else { 120 });
			checkpoint(g);
		}
	}
}
fn offering(g: &mut Game<'_>, m: &motor::Motion) {
	let offer = if !m.grounded || m.sprinting || hands::reading(g) {
		0
	} else if g.get("lumina_unlocked") == 0 && distance(m.eye, PRIEST) < 2.55 {
		1
	} else if g.get("chapel.chisel") == 0 && distance(m.eye, CHISEL) < 2.55 {
		2
	} else {
		0
	};
	if offer != 0 && g.pressed("interact") {
		if offer == 1 {
			g.set("lumina_unlocked", 1);
			g.set("lumina.equipped", 1);
			g.position("chapel-offering", PARK);
			display(g, 0, 6);
		} else {
			g.set("chapel.chisel", 1);
			g.position("chapel-chisel", PARK);
		}
		set(g, "chapel.offer", 0);
		checkpoint(g);
	} else {
		set(g, "chapel.offer", offer);
	}
}
fn aim(g: &mut Game<'_>, m: &motor::Motion) {
	let offset = if g.local_position("chapel-aim").unwrap()[2] < -11. {
		0.
	} else {
		0.0001
	};
	g.position("chapel-aim", [0., 0., -11. - offset]);
	let mut mask = g.get("chapel.mask");
	for i in 0..16 {
		let key = format!("chapel-target-{i}");
		if g.exited(&key, "chapel-aim") {
			mask &= !(1 << i);
		}
		if g.entered(&key, "chapel-aim") {
			mask |= 1 << i;
		}
	}
	set(g, "chapel.mask", mask);
	let current = g.get("chapel.rod") as usize;
	let target = (0..16)
		.filter(|i| mask & (1 << i) != 0)
		.min_by_key(|&i| (distance(m.eye, RODS[i]) * 100.) as i32);
	let reason = match target {
		Some(_) if g.get("lumina.equipped") == 0 || g.get("chapel.solved") != 0 => 0,
		Some(i) if !linked(current, i) => 2,
		Some(i) if distance(m.eye, RODS[i]) > REACH => 3,
		Some(_) => 1,
		None => 0,
	};
	set(g, "chapel.aim", reason);
	if reason != 0 && g.pressed("defend") && !m.sprinting && !hands::reading(g) {
		if reason == 1 {
			set(g, "chapel.reject", 0);
			set(g, "chapel.fade", 0);
			transfer(g, target.unwrap());
		} else {
			g.set("chapel.reject", 32);
		}
	}
}
pub fn enter(g: &mut Game<'_>) -> Result<(), String> {
	g.position("chapel-aim", [0., 0., -10.99]);
	Ok(())
}
fn opening(g: &mut Game<'_>, left: i32) {
	let t = left as f32 / 420.;
	let s = t * t * (3. - 2. * t);
	let [x, y, z] = SPAWN;
	g.position(
		"walker",
		[x * (1. - s) - 1.5 * s, y + 1.64 + s * 13., z - 53. * s],
	);
	set(g, "chapel.intro", left);
	if left == 0 || left == 420 {
		g.visible(hands::HANDS, left == 0);
		g.visible("chroma-marker", left == 0);
	}
}
fn arrive(g: &mut Game<'_>) {
	let first = g.get("chapel.visited") == 0;
	let solved = g.get("chapel.solved") == 1;
	for k in [
		"forest.active",
		"mountain.active",
		"mountain.exit",
		"mountain.near",
		"mountain.preview",
		"mountain.moving",
		"mountain.group",
		"mountain.wheel_hint",
		"forest.defend",
		"ward.age",
		"ward.hint",
		"motor.x",
		"motor.z",
		"motor.vy",
		"motor.jump",
		"motor.glide",
		"motor.stance",
		"audio.distance",
		"player.invuln",
		"player.regen",
		"fps.pose",
		"fps.left",
		"fps.page",
		"chroma.aim",
		"chroma.sample",
		"chroma.lift",
		"fx.shot",
		"fx.phase",
		"stream.active",
		"stream.hit",
		"stream.splash",
		"hud.movement",
		"chapter.end",
		"atlas.target",
		"chapel.mask",
		"chapel.aim",
		"chapel.dawn",
		"chapel.pulse",
		"chapel.from",
		"chapel.reject",
		"chapel.fade",
		"chapel.offer",
		"lumina.mode",
		"lumina.channel",
		"lumina.body",
		"lumina.bloom",
	] {
		set(g, k, 0);
	}
	inventory::clear_feedback(g);
	for k in [
		"chroma_unlocked",
		"textura_unlocked",
		"terra_unlocked",
		"valley_solved",
		"forest.visited",
		"forest.solved",
		"mountain.visited",
		"mountain.solved",
		"chapel.active",
		"chapel.visited",
	] {
		set(g, k, 1);
	}
	if first || g.get("player.hp") <= 0 {
		set(g, "player.hp", 100);
		set(g, "player.mana", 100);
	}
	if g.get("chapel.chisel") == 1 {
		g.position("chapel-chisel", PARK);
	}
	if g.get("lumina_unlocked") == 1 || solved {
		set(g, "lumina_unlocked", 1);
		g.position("chapel-offering", PARK);
		if solved {
			display(g, 15, 1);
			g.position("chapel-seal", PARK);
			sunlight(g, 1.);
		} else {
			display(g, 0, 6);
		}
	} else {
		display(g, 0, 0);
	}
	g.position("chapel-aim", [0., 0., -11.]);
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
pub fn step(g: &mut Game<'_>) -> Result<(), String> {
	if g.local_position("chapel-aim")
		.ok_or("Missing chapel probe")?[2]
		> -10.995
	{
		arrive(g);
		return Ok(());
	}
	let intro = g.get("chapel.intro");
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
	let dawn = g.get("chapel.dawn");
	if dawn > 0 {
		sunlight(g, 1. - (dawn - 1) as f32 / 120.);
		tick(g, "chapel.dawn");
	}
	tick(g, "chapel.pulse");
	tick(g, "chapel.reject");
	tick(g, "chapel.fade");
	let m = motor::update(g)?;
	hands::equip(g);
	offering(g, &m);
	aim(g, &m);
	hands::update(g, &m);
	paint_fx::update(g);
	inventory::use_potions(g);
	if g.get("player.mana") < 100 && g.get("stream.active") == 0 {
		let t = g.get("player.regen") + 1;
		if t >= 17 {
			g.set("player.mana", g.get("player.mana") + 1);
			g.set("player.regen", 0);
		} else {
			g.set("player.regen", t);
		}
	}
	Ok(())
}

pub fn holding(g: &Game<'_>) -> bool {
	g.get("lumina_unlocked") == 1 && g.get("lumina.equipped") == 1 && hands::defending(g)
}
fn body(g: &mut Game<'_>, m: &motor::Motion) -> bool {
	if g.get("time_restored")==1 { return false; }
	let (sensor, id, key, clear) = match g.scene() {
		crate::VALLEY => (
			"deer-revive",
			crate::garden::DEER,
			"deer.dead",
			"valley_solved",
		),
		crate::FOREST => (
			"forest-fallen",
			"forest-fallen",
			"horse.dead",
			"forest.solved",
		),
		crate::MOUNTAINS => (
			"mountain-fallen",
			"mountain-fallen",
			"goat.dead",
			"mountain.solved",
		),
		_ => return false,
	};
	if g.get(clear) != 1 || g.get(key) != 1 {
		return false;
	}
	if g.exited(sensor, "combat-aim") {
		set(g, "lumina.body", 0);
	}
	if g.entered(sensor, "combat-aim") {
		set(g, "lumina.body", 1);
	}
	if g.get("lumina.body") == 0 {
		return false;
	}
	g.local_position(id)
		.is_some_and(|[x, _, z]| (m.eye[0] - x).hypot(m.eye[2] - z) <= 3.)
}
fn revive(g: &mut Game<'_>) {
	match g.scene() {
		crate::VALLEY => crate::garden::revive(g),
		crate::FOREST => {
			g.set("horse.dead", 0);
			g.set("horse.hp", 40);
			if let Some([x, _, z]) = g.local_position("forest-fallen") {
				g.position("forest-horse", [x, 0., z]);
			}
			crate::forgotten::show_horse(g);
		}
		crate::MOUNTAINS => {
			g.set("goat.dead", 0);
			g.set("goat.hp", 50);
			if let Some([x, y, z]) = g.local_position("mountain-fallen") {
				g.position("mountain-goat", [x, y - 0.4, z]);
			}
			crate::mountains::show_goat(g);
		}
		_ => return,
	}
	set(g, "lumina.body", 0);
	g.set("lumina.bloom", 90);
	checkpoint(g);
}
pub fn channel(g: &mut Game<'_>, m: &motor::Motion) {
	if g.get("lumina_unlocked") == 0 {
		return;
	}
	let hp = g.get("player.hp");
	let damaged = hp < g.get("lumina.hp");
	let regen = if damaged || hp >= 100 || hp <= 0 {
		0
	} else {
		g.get("lumina.rest") + 1
	};
	if regen >= 360 {
		g.set("player.hp", hp + 1);
		g.set("lumina.rest", 300);
	} else {
		set(g, "lumina.rest", regen);
	}
	tick(g, "lumina.cooldown");
	tick(g, "lumina.bloom");
	let alive = g.get("player.hp") > 0;
	let active = alive && !damaged && holding(g) && !m.sprinting && !hands::reading(g);
	let previous = g.get("lumina.mode");
	let eligible = body(g, m);
	let mana = g.get("player.mana");
	let aimed = g.scene() == crate::CHAPEL && g.get("chapel.aim") != 0;
	let mode = if !active {
		0
	} else if aimed {
		1
	} else if eligible {
		3
	} else if g.get("player.hp") < 100 && mana >= 30 && g.get("lumina.cooldown") == 0 {
		2
	} else {
		1
	};
	let count = if mode < 2 {
		0
	} else if previous == mode {
		g.get("lumina.channel") + 1
	} else {
		1
	};
	// The Valley already uses all light slots. Its painting light is free after Chroma.
	let source = if g.scene() == crate::VALLEY {
		if active {
			g.position("chroma-light", m.eye);
		}
		"chroma-light"
	} else {
		"lumina-light"
	};
	if (previous == 0) != (mode == 0) {
		g.light(source, mode != 0, 4., [1., 0.84, 0.47]);
	}
	set(g, "lumina.mode", mode);
	if mode == 3 && count >= 90 {
		set(g, "lumina.channel", 0);
		revive(g);
	} else if mode == 2 && count >= 45 {
		set(g, "lumina.channel", 0);
		g.set("player.hp", (g.get("player.hp") + 30).min(100));
		g.set("player.mana", mana - 30);
		g.set("player.regen", -60);
		g.set("lumina.cooldown", 180);
	} else {
		set(g, "lumina.channel", count);
	}
	set(g, "lumina.hp", g.get("player.hp"));
}

pub fn reset_channel(g: &mut Game<'_>) {
	for key in [
		"lumina.mode",
		"lumina.body",
		"lumina.channel",
		"lumina.bloom",
		"chapel.aim",
		"chapel.offer",
		"chapel.reject",
		"chapel.fade",
		"chapel.intro",
		"chapel.active",
	] {
		set(g, key, 0);
	}
}
