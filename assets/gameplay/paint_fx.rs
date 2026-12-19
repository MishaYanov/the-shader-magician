//! Camera-space spell ribbon and world-space bucket droplets. Both reuse
//! fixed scene objects so there is no per-shot spawn or asset loading.
use crate::{
	PALETTE,
	hands::{HANDS, reading},
	tutorial::SPARKS,
};
use engine_script_sdk::Game;

pub const TAIL: [&str; 5] = [
	"paint-tail-0",
	"paint-tail-1",
	"paint-tail-2",
	"paint-tail-3",
	"paint-tail-4",
];
const PAINT_SURFACES: [[f32; 3]; 3] = [
	[0.806, 1.39, 3.666],
	[-6.19, 1.21, 0.529],
	[6.42, 0.97, -0.142],
];
const PARK: [f32; 3] = [0., -120., 0.];

pub fn fire(g: &mut Game<'_>, hit: i32) {
	let pigment = if (0..3).contains(&hit) {
		hit + 1
	} else {
		g.get("chroma.sample")
	};
	g.set("fx.shot", (hit + 2) * 4 + pigment);
}

pub fn color(p: i32) -> [f32; 4] {
	if (1..=3).contains(&p) {
		PALETTE[(p - 1) as usize]
	} else {
		[0.32, 0.95, 1., 1.]
	}
}

// Positions sampled from the right-hand crystal in MagicianFPS, including
// the camera-local offset. Interpolate the windup, thrust and recovery.
fn tip(g: &Game<'_>, frame: i32) -> [f32; 3] {
	const ARC: [[f32; 3]; 8] = [
		[0.228, 0.135, -0.603],
		[0.24, 0.146, -0.588],
		[0.145, 0.11, -0.737],
		[0.075, 0.036, -0.881],
		[0.148, 0.136, -0.725],
		[0.211, 0.146, -0.653],
		[0.225, 0.14, -0.619],
		[0.228, 0.135, -0.603],
	];
	if frame >= 0 {
		let i = (frame / 6).min(6) as usize;
		return std::array::from_fn(|k| {
			ARC[i][k] + (ARC[i + 1][k] - ARC[i][k]) * (frame % 6) as f32 / 6.
		});
	}
	match g.get("fps.pose") {
		2 | 4 => [0.20, 0.09, -0.73],
		3 | 5 | 6 => [0.20, 0.115, -0.69],
		12 => [0.18, 0.108, -0.591],
		_ => ARC[0],
	}
}

pub fn update(g: &mut Game<'_>) {
	if g.get("stream.active") == 1 {
		crate::stream::draw(g);
		return;
	}
	let shot = g.get("fx.shot");
	let sample = g.get("chroma.sample");
	let phase = g.get("fx.phase");
	if shot == 0 && sample == 0 && phase == 0 {
		return;
	}
	let frame = if shot > 0 { 42 - g.get("fps.left") } else { -1 };
	let bucket = shot / 4 - 2;
	if frame == 4 {
		for k in TAIL {
			g.tint(k, color(shot % 4));
		}
	}
	if frame == 12 && (0..6).contains(&bucket) && shot % 4 != 0 {
		for k in SPARKS {
			g.tint(k, color(shot % 4));
		}
	}
	if (3..6).contains(&bucket) && shot % 4 != 0 && (16..=40).contains(&frame) {
		let [x, y, z] = g
			.local_position(crate::SEALS[(bucket - 3) as usize])
			.unwrap();
		for (i, key) in SPARKS.into_iter().enumerate() {
			let u = (frame - 16) as f32 / 24.;
			let a = i as f32 * 1.571 + 0.48;
			let r = 0.025 + 0.48 * u;
			g.position(
				key,
				if u >= 1. {
					PARK
				} else {
					[
						x + r * a.cos(),
						y + r * a.sin() - 0.28 * u * u,
						z + 0.14 + u * 0.29,
					]
				},
			);
		}
	}
	if (0..3).contains(&bucket) && (16..=40).contains(&frame) {
		let [x, y, z] = PAINT_SURFACES[bucket as usize];
		for (i, key) in SPARKS.into_iter().enumerate() {
			let a = 1.57 * i as f32 + 0.55;
			let u = (frame - 16) as f32 / (21. + (i % 2) as f32 * 3.);
			let r = 0.06 + 0.23 * u;
			g.position(
				key,
				if u >= 1. {
					PARK
				} else {
					[
						x + r * a.cos(),
						y + (1.28 + 0.18 * i as f32) * u * (1. - u),
						z + r * a.sin(),
					]
				},
			);
		}
	}
	// Recoil is visual. It never moves the controller or changes aim.
	if (12..=34).contains(&frame) {
		let u = (frame - 12) as f32 / 22.;
		let kick = (u * 12.).sin() * (1. - u).powi(2);
		g.position(
			HANDS,
			[0.015 * kick, -0.024 + 0.034 * kick, -0.043 + 0.046 * kick],
		);
	}
	if frame == 41 || frame == 42 {
		g.set("fx.shot", 0);
	}
	let firing = (8..=24).contains(&frame);
	let carry = sample > 0 && !reading(g) && (frame < 0 || frame >= 24 || (frame < 8 && phase > 0));
	if !firing && !carry {
		if phase > 0 {
			for key in TAIL {
				g.position(key, [0., 0., 2.]);
			}
			g.set("fx.phase", 0);
		}
		return;
	}
	let [x, y, z] = tip(g, frame);
	let x = x + 0.134;
	let y = y - 0.045;
	for (i, key) in TAIL.into_iter().enumerate() {
		let lag = i as f32;
		let a = phase as f32 * 0.113 - lag * 0.38;
		let pos = if firing {
			let u = ((frame - 8) as f32 - lag * 1.35) / 10.;
			if !(0.0..=1.0).contains(&u) {
				[0., 0., 2.]
			} else {
				let v = 1. - u;
				[
					x * v + 0.023 * (u * 8.).sin() * v,
					y * v + 0.06 * (u * 3.14).sin(),
					z - 0.76 * u * u,
				]
			}
		} else {
			[
				x + 0.079 * a.cos(),
				y + 0.048 * (a * 2.).sin() + 0.016 - 0.008 * lag,
				z + 0.071 * a.sin(),
			]
		};
		g.position(key, pos);
	}
	g.set("fx.phase", phase % 111 + 1);
}
