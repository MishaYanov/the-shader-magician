use crate::{PALETTE, SEALS, motor::Motion};
use engine_script_sdk::Game;

pub const HANDS: &str = "2803b04b-7407-583a-b9eb-a1a3983672e6";
const POSES: [&str; 22] = [
	"idle", "walk", "sprint", "jump", "leap", "fall", "land", "open", "read", "close", "page",
	"cast", "tuck", "previous", "channel",
	"lift", "lower", "heal", "revive", "ward", "reflect", "hover",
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
	if g.get("chroma_unlocked") == 1 && (g.get("valley_solved") == 0 || g.get("deer.dead") == 1) {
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
		// Keep the pails close. The gate shares the full-length stream probe.
		let probe = if i >= 3 { "combat-aim" } else { "chroma-aim" };
		if g.exited(id, probe) {
			mask &= !(1 << i);
		}
		if g.entered(id, probe) {
			mask |= 1 << i;
		}
	}
	// The restored gate hides its seals but their colliders still report
	// overlaps. Discard stale and newly entered paint targets alike.
	if g.get("valley_solved") == 1 {
		mask &= !63;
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

// Native wheel releases emit explicit, idempotent choices. Attack and
// defense selections remain independent.
pub fn equip(g: &mut Game<'_>) {
	if reading(g) || g.get("terra_unlocked") != 1 {
		return;
	}
	if g.scene() == crate::LAKE && g.get("specula_unlocked") == 1 {
		if g.pressed("equip_specula") {
			g.set("specula.equipped", 1);
			g.set("lumina.equipped", 0);
		} else if g.pressed("equip_textura") || g.pressed("equip_lumina") {
			g.set("specula.equipped", 0);
		}
	}
	if g.get("lumina_unlocked") == 1 && (g.pressed("equip_lumina") || g.pressed("equip_textura")) {
		g.set("lumina.equipped", g.pressed("equip_lumina") as i32);
	}
	if g.pressed("equip_chroma") || g.pressed("equip_terra") {
		let attack = g.pressed("equip_terra") as i32;
		if g.get("mountain.attack") != attack {
			g.set("mountain.attack", attack);
		}
	}
}

// A press consumed by sprint or the book cannot turn into a cast later.
// Mountain input runs before the hands, so a fresh edge also clears the latch
// for that earlier query. LMB channels already require a fresh edge.
pub fn defending(g: &Game<'_>) -> bool {
	g.held("defend") && (g.get("ward.rearm") == 0 || g.pressed("defend"))
}

pub fn update(g: &mut Game<'_>, m: &Motion) {
	let mountain = g.scene() == crate::MOUNTAINS;
	let rearm = g.held("defend") && (m.sprinting || reading(g) || !defending(g));
	if g.get("ward.rearm") != rearm as i32 {
		g.set("ward.rearm", rearm as i32);
	}
	if !mountain && g.scene() != crate::LAKE && g.scene() != crate::CHAPEL {
		equip(g);
	}
	let terra = g.get("terra_unlocked") == 1 && g.get("mountain.attack") == 1;
	if !mountain && g.get("terra_unlocked") == 1
		&& (g.get("fps.terra") != terra as i32 || g.get("fps.region") != g.get("forest.active"))
	{
		g.tint("chroma-marker", if terra { [1., 0.5, 0.11, 1.] } else { [1.; 4] });
		g.set("fps.terra", terra as i32);
		g.set("fps.region", g.get("forest.active"));
	}
	let mirror = crate::lake::holding(g);
	let hit = if g.scene() == crate::LAKE {
		if crate::lake::target(g).is_some() { 6 } else { -1 }
	} else if g.scene() == crate::CHAPEL { -1 } else if mountain {
		crate::mountains::target(g)
	} else if g.scene() == crate::FOREST {
		let hit = crate::forgotten::target(g);
		if hit == 0 && m.sprinting { -1 } else { hit }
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
			|| (g.scene() == crate::VALLEY && g.get("chroma.aim") & 63 != 0 && hit < 0)
			|| (!terra && cue != 1 && cue != 2 && g.get("player.mana") <= 0))
	{
		g.set("hud.reject", 14);
	}
	let old = g.get("fps.pose").clamp(0, POSES.len() as i32 - 1);
	let left = g.get("fps.left");
	let (next, ticks) = if g.pressed("journal") && old != 11 && !matches!(old, 7 | 9 | 10 | 13) {
		if old == 8 { (9, 38) } else { (7, 46) }
	} else if old == 8 && (g.pressed("page_left") ^ g.pressed("page_right")) {
		let back = g.pressed("page_left");
		let pages = if g.get("journey.complete")==1 {6} else if g.get("lumina_unlocked") == 1 { 5 } else if g.get("forest.visited") == 1 { 4 } else { 3 };
		let page = g.get("fps.page");
		let next = (page + if back { pages - 1 } else { 1 }) % pages;
		g.set("fps.page", next);
		// The illustrated final spread is full screen. Stay in the
		// reading pose so it doesn't disappear during a 52-tick turn.
		if page == 5 || next == 5 { (8, 0) } else { (if back { 13 } else { 10 }, 52) }
	} else if matches!(old, 7 | 9 | 10 | 11 | 13) && left > 1 {
		(old, left - 1)
	} else if matches!(old, 7 | 8 | 10 | 13) {
		(8, 0)
	} else if mirror && !m.sprinting {
		(20, 0)
	} else if crate::chapel::holding(g) && !m.sprinting {
		(if g.get("lumina.mode") == 3 { 18 } else { 17 }, 0)
	} else if mountain && g.get("mountain.moving") > 0 {
		// The bridge accepts the input after this update. Follow the actual
		// accepted movement, including a lower while RMB remains held.
		(if g.get("mountain.delta") < 0 { 16 } else { 15 }, 0)
	} else if !terra && g.scene() == crate::FOREST && hit == 0 && !m.sprinting && g.pressed("cast") {
		crate::forgotten::paint(g);
		(11, 42)
	} else if (g.pressed("cast")
		|| (g.held("cast") && g.get("stream.active") == 1 && cue == 2 && g.get("chroma.sample") > 0))
		&& !m.sprinting
		&& g.get("chroma_unlocked") == 1
		&& g.get("chroma.aim") & 63 != 0
		&& g.get("valley_solved") == 0
	{
		crate::paint_fx::fire(g, hit);
		paint(g, hit);
		(11, 42)
	} else if terra && !m.sprinting && g.pressed("cast")
		&& !(mountain && crate::mountains::selecting(g, m.eye[0], m.eye[2])) {
		(15, 22)
	} else if old == 15 && left > 1 && !m.sprinting && (!m.moving || left > 8) {
		(15, left - 1)
	} else if !terra && !m.sprinting
		&& !(g.scene() == crate::FOREST && (hit == 0 || hit == crate::forgotten::CLUE))
		&& crate::stream::channel(g, hit)
	{
		(14, 0)
	// Textura is independent of the right hand. Fall back to its pose only
	// while the attack hand is idle. Ward coverage and cost run separately.
	} else if g.get("textura_unlocked") == 1 && defending(g) && !m.sprinting
		&& (!mountain || g.get("mountain.lower_held") == 0)
	{
		(19, 0)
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
	} else if m.blocked {
		(12, 0)
	} else if m.moving {
		(if !m.sprinting { 1 } else if g.get("velora.unlocked") == 1 { 21 } else { 2 }, 0)
	} else if g.get("motor.stance") > 0 {
		(12, 0)
	} else {
		(0, 0)
	};
	if next != 14 || mirror || crate::chapel::holding(g) {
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
	ward_feedback(g, m);
	crate::chapel::channel(g, m);
}

// Holding the ward is free. Damage resolution alone spends mana.
fn ward_feedback(g: &mut Game<'_>, m: &Motion) {
	let held = !crate::lake::holding(g) && !crate::chapel::holding(g) && g.held("defend") && (g.scene() != crate::MOUNTAINS || g.get("forest.defend") == 1);
	let known = g.get("textura_unlocked") == 1;
	let active = held && known && defending(g) && !m.sprinting && !reading(g);
	if g.scene() != crate::FOREST && g.scene() != crate::MOUNTAINS
		&& active != (g.get("forest.defend") == 1)
	{
		g.set("forest.defend", active as i32);
	}
	let age = g.get("ward.age");
	let next = if active { (age + 1).min(32) } else { 0 };
	if next != age {
		g.set("ward.age", next);
	}
	let hint = if !held || reading(g) || active { 0 } else if !known { 1 } else if m.sprinting { 2 } else { 3 };
	if hint != g.get("ward.hint") {
		g.set("ward.hint", hint);
	}
	if g.get("ward.absorbed") > 0 && g.get("player.invuln") == 0 {
		g.set("ward.absorbed", 0);
	}
}
