//! A short garden lane inside the flower beds, clear of the red stand.
use crate::{combat, motor::Motion};
use engine_script_sdk::Game;
pub const DEER: &str = "1157fcff-355f-5dc2-98d9-b43c23e7b758";
const LAMP: &str = "f39b2d18-0001-5fac-9ac6-17bcb1933649";
const CLIPS: [&str; 7] = [
	"alert",
	"forward",
	"returning",
	"warn",
	"rush",
	"graze",
	"fallen",
];
const X: f32 = 5.81;
const FAR: f32 = -5.65;
const BED: f32 = -1.65;
fn pose(g: &mut Game<'_>, next: i32) {
	let old = g.get("garden.pose").clamp(0, 6);
	if old != next {
		g.animate(DEER, CLIPS[old as usize], false);
		g.animate(DEER, CLIPS[next as usize], true);
		g.set("garden.pose", next);
	}
}
pub fn fallen(g: &mut Game<'_>) {
	pose(g, 6);
}
pub fn step(g: &mut Game<'_>, m: &Motion) {
	if g.get("chroma_unlocked") == 0 && g.get("valley_solved") == 0 {
		if m.eye[2] < 22. {
			let [x, _, z] = g.local_position(DEER).unwrap();
			combat::clouds(g, x, z);
		}
		return;
	}
	let [x, _, z] = g.local_position(DEER).unwrap();
	if g.get("valley_solved") == 1 {
		// The wave owns the arc and light commands during restoration.
		if g.local_position(crate::WAVE).unwrap()[0] < 40. {
			return;
		}
		if g.get("deer.dead") == 1 {
			return;
		}
		let delta = BED - z;
		if (X - x).hypot(delta) > 0.025 {
			pose(g, 1);
			g.position(
				DEER,
				[
					x + (X - x).clamp(-0.018, 0.018),
					0.035,
					z + delta.clamp(-0.018, 0.018),
				],
			);
		} else {
			pose(g, 5);
		}
		return;
	}
	if combat::strike(g, x, z) {
		fallen(g);
		return;
	}
	let stun = g.get("deer.stun");
	if stun > 0 {
		g.set("deer.stun", stun - 1);
	}
	let [px, _, pz] = m.eye;
	let mut mode = g.get("garden.pose");
	let mut wait = g.get("garden.wait");
	let mut next = [x, z];
	let range = (px - x).hypot(pz - z);
	let hit = g.get("stream.hit") == 1;
	// A direct hit breaks stealth. Keep charging until the magician takes
	// cover or escapes the garden. Lock the destination only at each stamp.
	let sight = (1..16).all(|i| {
		let t = i as f32 / 16.;
		!crate::motor::covered(x + (px - x) * t, z + (pz - z) * t)
	});
	let pursuing = hit
		|| (g.get("deer.provoked") != 0
			&& sight
			&& range < 8.
			&& (px - X).hypot(pz - BED) < 10.);
	if pursuing != (g.get("deer.provoked") != 0) {
		g.set("deer.provoked", pursuing as i32);
	}
	let visible = range < 4.4
		&& (px - X).abs() < 1.95
		&& pz > -4.3
		&& pz < 0.5
		&& g.get("motor.stance") == 0
		&& sight;
	// Give a passerby a moment to crouch. Direct spell hits skip this grace period.
	let watch = g.get("garden.watch");
	let alert = if visible { (watch + 1).min(50) } else { 0 };
	if watch != alert {
		g.set("garden.watch", alert);
	}
	// A hit provokes even while crouched. Commit the line at the warning,
	// then let the player dodge. Further hits cannot restart the windup.
	if !matches!(mode, 3 | 4) && !(mode == 0 && wait > 0) && (pursuing || alert == 50) {
		let stride = (range - 0.94).clamp(0., 6.5) / range.max(0.01);
		g.set("deer.tx", ((x + (px - x) * stride) * 1000.).round() as i32);
		g.set("deer.tz", ((z + (pz - z) * stride) * 1000.).round() as i32);
		mode = 3;
		wait = if pursuing { 32 } else { 55 };
	} else {
		match mode {
			3 if wait <= 1 => {
				g.set("deer.struck", 0);
				mode = 4;
				wait = 0;
			}
			_ if wait > 0 => wait -= 1,
			4 => {
				let dx = g.get("deer.tx") as f32 / 1000. - x;
				let dz = g.get("deer.tz") as f32 / 1000. - z;
				let dist = dx.hypot(dz);
				let t = (7. / 60.) / dist.max(7. / 60.);
				let (nx, nz) = (x + dx * t, z + dz * t);
				let blocked = crate::motor::covered(nx, nz);
				if !blocked {
					next = [nx, nz];
					combat::charge(g, m, nx, nz);
				}
				if blocked || dist <= 7. / 60. {
					mode = 0;
					wait = 160;
				}
			}
			_ => {
				// Return to the guard post before resuming the short patrol.
				let goal = if mode == 1 { BED } else { FAR };
				let dist = (X - x).hypot(goal - z);
				let t = 0.021 / dist.max(0.021);
				next = [x + (X - x) * t, z + (goal - z) * t];
				mode = if mode == 1 { 1 } else { 2 };
				if dist <= 0.021 {
					mode = if mode == 1 { 2 } else { 1 };
					wait = 16;
				}
			}
		}
	}
	if wait != g.get("garden.wait") {
		g.set("garden.wait", wait);
	}
	pose(g, mode);
	let [nx, nz] = next;
	if next != [x, z] {
		g.position(DEER, [nx, 0.035, nz]);
		g.position(LAMP, [nx, 1.56, nz + 0.38]);
	}
	combat::clouds(g, nx, nz);
}
