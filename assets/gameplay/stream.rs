//! The continuous stream uses simulation time. Six ticks buy one point
//! of contact at the Valley's fixed 60 Hz. Fractions survive a tap.
use crate::{
	garden::DEER,
	hands::HANDS,
	paint_fx::{TAIL, color},
	tutorial::SPARKS,
};
use engine_script_sdk::Game;

const BEAM: &str = "paint-stream";
const PARK: [f32; 3] = [0., -120., 0.];

fn flag(g: &mut Game<'_>, key: &str, value: i32) {
	if g.get(key) != value {
		g.set(key, value);
	}
}

pub fn channel(g: &mut Game<'_>, hit: i32) -> bool {
	let active = g.get("stream.active") == 1;
	let mana = g.get("player.mana");
	let ready = g.get("chroma_unlocked") == 1
		&& mana > 0
		&& (g.scene() == crate::FOREST
			|| g.scene() == crate::CHAPEL
			|| g.scene() == crate::LAKE
			|| g.scene() == crate::MOUNTAINS
			|| g.get("valley_solved") == 0
			|| g.local_position(crate::WAVE).unwrap()[0] >= 40.);
	if !ready
		|| !g.held("cast")
		|| (!active && (!g.pressed("cast") || g.get("chroma.aim") & 63 != 0))
	{
		return false;
	}
	let count = g.get("stream.clock") % 600 + 1;
	g.set("stream.clock", count);
	if count % 6 == 0 {
		g.set("player.mana", mana - 1);
	}
	flag(g, "player.regen", -60);
	flag(g, "stream.active", 1);
	flag(g, "hud.release", 0);
	flag(
		g,
		"stream.hit",
		(hit == 6
			&& (g.scene() == crate::FOREST
				|| g.scene() == crate::MOUNTAINS
				|| g.scene() == crate::LAKE
				|| g.get("deer.dead") == 0)) as i32,
	);
	true
}

pub fn stop(g: &mut Game<'_>) {
	if g.get("stream.active") == 0 {
		return;
	}
	g.set("stream.active", 0);
	g.set("hud.release", 12);
	flag(g, "stream.hit", 0);
	g.position(BEAM, [0., -120., 20.]);
	g.position(HANDS, [0., -0.024, -0.043]);
	if g.get("stream.splash") != 0 {
		for key in SPARKS.into_iter() {
			g.position(key, PARK);
		}
		g.set("stream.splash", 0);
	}
	// The regular wisp code retires these motes or returns them to the staff.
	g.set("fx.phase", 1);
}

pub fn draw(g: &mut Game<'_>) {
	let age = g.get("stream.clock");
	let a = age as f32 * 0.28;
	let pigment = g.get("chroma.sample");
	let dye = color(pigment);
	let first = g.local_position(BEAM).unwrap()[2] > 1.;
	if first {
		g.tint(BEAM, dye);
		for k in SPARKS {
			g.tint(k, dye);
		}
		for k in TAIL {
			g.tint(k, dye);
		}
		g.position(BEAM, [0., 0., 0.]);
		return;
	}
	let recoil = if g.held("reduce_motion") {
		0.
	} else {
		0.003 * (a * 2.).sin()
	};
	g.position(
		HANDS,
		[
			if g.held("reduce_motion") {
				0.
			} else {
				0.002 * a.sin()
			},
			-0.024 + recoil,
			-0.043 + recoil,
		],
	);
	// Flow filaments run down the camera axis and converge on the reticle.
	let [x, y, z] = CRYSTAL;
	let x = x + 0.134;
	for (i, k) in TAIL.into_iter().enumerate() {
		let u = (age as f32 / 26. + i as f32 / 5.).fract();
		let phi = u * 15. + a;
		let r = 0.009 + 0.025 * u;
		let v = (1. - u).powi(3);
		g.position(
			k,
			[
				x * v + r * phi.cos(),
				y * v + r * phi.sin(),
				z - 3.5 * u * u - 0.28 * u,
			],
		);
	}
	if g.get("stream.hit") == 1 {
		let [dx, _, dz] = if g.scene() == crate::LAKE {
			crate::lake_route::ECHOES[crate::lake::target(g).unwrap_or(0)]
		} else { g
			.local_position(if g.scene() == crate::MOUNTAINS {
				"mountain-goat"
			} else if g.scene() == crate::FOREST {
				"forest-horse"
			} else {
				DEER
			})
			.unwrap() };
		let [px, py, pz] = g.local_position("walker").unwrap();
		let dist = (dx - px).hypot(dz - pz).max(0.01);
		for (i, key) in SPARKS.into_iter().enumerate() {
			let u = (age as f32 / 23. + 0.25 * i as f32).fract();
			let angle = i as f32 * 2.4 + a * 0.3;
			let r = 0.46 * u;
			let drift = (0.86 + 0.30 * u) / dist;
			g.position(
				key,
				[
					dx + (px - dx) * drift + r * angle.cos(),
					(if g.scene() == crate::LAKE { 2.4 } else { py.clamp(0.8, 1.55) }) + r * angle.sin() + u * (1. - 1.35 * u),
					dz + (pz - dz) * drift + r * angle.sin(),
				],
			);
		}
		flag(g, "stream.splash", 1);
	} else if g.get("stream.splash") == 1 {
		for key in SPARKS.into_iter() {
			g.position(key, PARK);
		}
		g.set("stream.splash", 0);
	}
}
pub const CRYSTAL: [f32; 3] = [0.228, -0.092, -0.881];
