use crate::motor;
use engine_script_sdk::Game;

const SIGIL: &str = "chroma-sigil";
const LIFT_TICKS: i32 = 120;

pub const SPARKS: [&str; 4] = [
	"chroma-glint-0",
	"chroma-glint-1",
	"chroma-glint-2",
	"chroma-glint-3",
];
fn extinguish(g: &mut Game<'_>) {
	for key in SPARKS {
		g.position(key, [0., -120., 0.]);
	}
	g.light("chroma-light", false, 0., [1., 0.55, 0.08]);
	g.visible("chroma-marker", true);
}

pub fn enter(g: &mut Game<'_>) {
	if g.get("chroma_unlocked") == 1 || g.get("valley_solved") == 1 {
		g.visible(SIGIL, false);
		extinguish(g);
	} else {
		g.visible("chroma-marker", false);
	}
}

// These stretches follow the sanctuary road toward decreasing Z. Keep the
// obstacle cue available on a retry, but clear it during the actual move.
fn tutorial_cue(g: &mut Game<'_>, m: &motor::Motion) {
	let [x, _, z] = m.eye;
	// Arm only on pickup. Reading during the lift also dismisses this cue.
	if crate::hands::reading(g) && g.get("tutorial.read") == 0 {
		g.set("tutorial.read", 1);
	}
	let remaining = g.get("tutorial.book");
	let show_book = remaining > 0 && g.get("chroma.lift") == 0;
	let dismissed = crate::hands::reading(g) || g.get("valley_solved") != 0;
	if remaining > 0 && dismissed {
		g.set("tutorial.book", 0);
	}
	let cue = if show_book && !dismissed {
		5
	} else if !m.grounded || g.get("chroma_unlocked") != 0 || g.get("valley_solved") != 0 {
		0
	} else if (x - 0.57).hypot(z - 106.93) < 1. {
		1
	} else if (96.0..104.5).contains(&z) && g.get("tutorial.read") == 0 {
		5
	} else if (82.4..89.).contains(&z) {
		2
	} else if (52.2..59.).contains(&z) && g.get("motor.stance") == 0 {
		3
	} else if (20.0..31.).contains(&z) && !m.sprinting {
		4
	} else {
		0
	};
	if g.get("hud.movement") != cue {
		g.set("hud.movement", cue);
	}
}

pub fn step(g: &mut Game<'_>) -> Result<(), String> {
	let m = motor::update(g)?;
	crate::hands::update(g, &m);
	tutorial_cue(g, &m);
	crate::inventory::step(g, &m);
	crate::paint_fx::update(g);
	crate::garden::step(g, &m);
	if g.get("valley_solved") == 1 {
		return Ok(());
	}
	if g.get("chroma_unlocked") == 1 {
		let left = g.get("chroma.lift");
		if left > 0 {
			let t = 1. - (left - 1) as f32 / LIFT_TICKS as f32;
			let u = t * t * (3. - 2. * t);
			g.position(
				SIGIL,
				[
					-0.236 - 0.21 * u,
					1.84 + 0.78 * u * (1. - u) - 0.94 * u,
					3.68 + 0.34 * u,
				],
			);
			g.set("chroma.lift", left - 1);
			if left == 1 {
				g.visible(SIGIL, false);
			}
		}
		return Ok(());
	}
	let [x, _, z] = m.eye;
	if (x + 0.236).hypot(z - 3.53) < 32. {
		let tick = (g.get("chroma.pulse") + 1) % 144;
		let pulse = (std::f32::consts::TAU * tick as f32 / 144.).sin();
		g.set("chroma.pulse", tick);
		for (i, key) in SPARKS.into_iter().enumerate() {
			let angle = std::f32::consts::TAU * (tick as f32 / 144. + i as f32 / 4.);
			let radius = 0.32 + 0.04 * (2. * angle).sin();
			g.position(
				key,
				[
					-0.236 + radius * angle.cos(),
					1.84 + 0.065 * pulse + radius * angle.sin(),
					3.68 + 0.06 * angle.sin(),
				],
			);
		}
		g.light("chroma-light", true, 4.5 + 2.4 * pulse, [1., 0.55, 0.08]);
		g.position(SIGIL, [-0.236, 1.84 + 0.065 * pulse, 3.68]);
	}
	// Approach from the front of the painting. The script receives no view ray.
	let within = (x + 0.236).hypot(z - 3.53) <= 1.5 && z >= 3.53;
	let ready = within && !crate::hands::reading(g) && m.grounded && !m.sprinting;
	let take = ready && g.pressed("interact");
	let show = ready && !take;
	if show != (g.get("hud.interact") != 0) {
		g.set("hud.interact", show as i32);
	}
	if show != (g.local_position("interact-prompt").unwrap()[1] > 0.) {
		g.position(
			"interact-prompt",
			if show {
				[-0.236, 1.49, 3.84]
			} else {
				[0., -120., 0.]
			},
		);
	}
	if take {
		extinguish(g);
		g.set("chroma_unlocked", 1);
		g.set("chroma.lift", LIFT_TICKS);
		g.set("tutorial.book", 1);
	}
	Ok(())
}
