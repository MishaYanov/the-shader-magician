use crate::{PALETTE, SEALS, motor::Motion};
use engine_script_sdk::Game;

pub const HANDS: &str = "2803b04b-7407-583a-b9eb-a1a3983672e6";
const POSES: [&str; 15] = [
	"idle", "walk", "sprint", "jump", "leap", "fall", "land", "open", "read", "close", "page",
	"cast", "tuck", "previous", "channel",
];
const PAINT: [&str; 3] = [
	"4540322f-db60-53f4-ab2a-e1ceb803a315",
	"d22d3cf6-5d32-592b-b748-35e26f34b907",
	"882ed0a3-1a3f-5525-891b-6c0a417cba85",
];

pub fn reading(g: &Game<'_>) -> bool {
	matches!(g.get("fps.pose"), 7..=10 | 13)
}

fn target(g: &mut Game<'_>, m: &Motion) -> i32 {
	// Camera-only rotations do not wake the trigger tracker. Dither the probe
	// by a tenth of a millimetre so stationary aiming also refreshes contacts.
	if g.get("chroma_unlocked") == 1 && g.get("valley_solved") == 0 {
		let z = if g.local_position("chroma-aim").unwrap()[2] < -2.15 {
			-2.15
		} else {
			-2.1501
		};
		g.position("chroma-aim", [0., 0., z]);
		g.position("combat-aim", [0., 0., z - 5.36]);
	}
	let mut mask = g.get("chroma.aim");
	for (i, id) in PAINT
		.into_iter()
		.chain(SEALS)
		.chain([crate::garden::DEER])
		.enumerate()
	{
		let probe = if i == 6 { "combat-aim" } else { "chroma-aim" };
		if g.exited(id, probe) {
			mask &= !(1 << i);
		}
		if g.entered(id, probe) {
			mask |= 1 << i;
		}
	}
	if mask != g.get("chroma.aim") {
		g.set("chroma.aim", mask);
	}
	crate::combat::target(g, m, mask)
}

fn paint(g: &mut Game<'_>, hit: i32) {
	if g.get("valley_solved") == 1 {
		return;
	}
	let sample = g.get("chroma.sample");
	if (0..3).contains(&hit) {
		g.set("chroma.sample", hit + 1);
		let mask = g.get("chroma.swatches");
		g.set("chroma.swatches", mask | (1 << hit));
		g.tint("chroma-marker", PALETTE[hit as usize]);
	} else if (3..6).contains(&hit) && (1..=3).contains(&sample) {
		g.tint(SEALS[(hit - 3) as usize], PALETTE[(sample - 1) as usize]);
		g.set("chroma.sample", 0);
		g.tint("chroma-marker", [1.; 4]);
	}
}

pub fn update(g: &mut Game<'_>, m: &Motion) {
	let mountain = g.scene() == crate::MOUNTAINS;
	let terra = mountain && g.get("mountain.attack") == 1;
	let hit = if mountain {
		crate::mountains::target(g)
	} else if g.scene() == crate::FOREST {
		crate::forgotten::target(g)
	} else {
		target(g, m)
	};
	let recoil = g.get("hud.release");
	if recoil > 0 && g.get("stream.active") == 0 {
		g.set("hud.release", recoil - 1);
	}
	let cue = match hit {
		0..=2 => 1,
		3..=5 => 2,
		6 => 3,
		_ => 0,
	};
	if g.get("hud.aim") != cue {
		g.set("hud.aim", cue);
	}
	let flash = g.get("hud.reject");
	if flash > 0 {
		g.set("hud.reject", flash - 1);
	} else if g.pressed("cast")
		&& !reading(g)
		&& (g.get("chroma_unlocked") == 0
			|| m.sprinting
			|| (cue == 2 && g.get("chroma.sample") == 0)
			|| (!terra && cue != 1 && cue != 2 && g.get("player.mana") <= 0))
	{
		g.set("hud.reject", 14);
	}
	let old = g.get("fps.pose").clamp(0, 14);
	let left = g.get("fps.left");
	let (next, ticks) = if g.pressed("journal") && old != 11 && !matches!(old, 7 | 9 | 10 | 13) {
		if old == 8 { (9, 38) } else { (7, 46) }
	} else if old == 8 && (g.pressed("page_left") ^ g.pressed("page_right")) {
		let back = g.pressed("page_left");
		let pages = if g.get("forest.visited") == 1 { 4 } else { 3 };
		g.set(
			"fps.page",
			(g.get("fps.page") + if back { pages - 1 } else { 1 }) % pages,
		);
		(if back { 13 } else { 10 }, 52)
	} else if matches!(old, 7 | 9 | 10 | 11 | 13) && left > 1 {
		(old, left - 1)
	} else if matches!(old, 7 | 8 | 10 | 13) {
		(8, 0)
	} else if g.scene() == crate::FOREST && hit == 0 && !m.sprinting && g.pressed("cast") {
		crate::forgotten::paint(g);
		(11, 42)
	} else if g.pressed("cast")
		&& !m.sprinting
		&& g.get("chroma_unlocked") == 1
		&& g.get("chroma.aim") & 63 != 0
		&& g.get("valley_solved") == 0
	{
		crate::paint_fx::fire(g, hit);
		paint(g, hit);
		(11, 42)
	} else if terra && !m.sprinting && g.pressed("cast") {
		(11, 14)
	} else if !terra && !m.sprinting && crate::stream::channel(g, hit) {
		(14, 0)
	} else if !m.grounded {
		(
			if g.get("motor.vy") < -1500 {
				5
			} else if m.sprinting {
				4
			} else {
				3
			},
			0,
		)
	} else if matches!(old, 3..=5) {
		(6, 13)
	} else if old == 6 && left > 1 {
		(6, left - 1)
	} else if m.moving {
		(if m.sprinting { 2 } else { 1 }, 0)
	} else if m.blocked || g.get("motor.stance") > 0 {
		(12, 0)
	} else {
		(0, 0)
	};
	if next != 14 {
		crate::stream::stop(g);
	}
	if ticks != left {
		g.set("fps.left", ticks);
	}
	if old != next {
		g.animate(HANDS, POSES[old as usize], false);
		g.animate(HANDS, POSES[next as usize], true);
		g.set("fps.pose", next);
		if reading(g) != matches!(old, 7..=10 | 13) && g.get("chroma_unlocked") == 1 {
			g.visible("chroma-marker", !reading(g));
		}
	}
}
