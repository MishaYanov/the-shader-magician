//! First-person movement across the five walking regions. The native controller on an
//! isolated plane supplies accelerated camera-relative intent. Only the
//! walker moves through the level. Coordinates are metres, Y up, north -Z.
use engine_script_sdk::Game;

pub struct Motion {
	pub eye: [f32; 3],
	pub grounded: bool,
	pub sprinting: bool,
	pub moving: bool,
	pub blocked: bool,
}

use crate::movement_audio::{self, Surface};

const RADIUS: f32 = 0.30;
const STAND: f32 = 1.64;
const LOW: f32 = 1.02;
const STEP: f32 = 0.35;
// Rounded stones can rise further than a vertical curb. Grade is tan(55 degrees).
const ROCK_RISE: f32 = 0.68;
const ROCK_GRADE: f32 = 1.428;
const SPEED: f32 = 4.8;
// At 60 Hz, allow 100 ms after walking off a lip and 117 ms before touchdown.
const COYOTE_TICKS: i32 = 6;
const BUFFER_TICKS: i32 = 7;

use crate::forest_map::{BINS, BLOCKS, ROAD, ROCK};
// Sample the same half-metre road cross-sections as the native triangle strip.
fn section(z: f32) -> [f32; 3] {
	let u = ((z - 17.) * 2.).clamp(0., (ROAD.len() - 1) as f32);
	let i = (u as usize).min(ROAD.len() - 2);
	let a = ROAD[i];
	let b = ROAD[i + 1];
	let lerp = |j: usize| a[j] + (b[j] - a[j]) * (u - i as f32);
	[lerp(0), lerp(1), lerp(2)]
}

// Sample support and blocking at the same footprint. A stone beside a bend
// can overlap a lower section of trail, so ramp from the local road height.
fn props(x: f32, z: f32, foot: f32, head: f32, base: f32) -> (f32, bool) {
	let (start, end) = BINS[(z / 4.) as usize];
	let mut ground = base;
	for i in start..end {
		let [cx, cz, w, d, lo, hi] = BLOCKS[i];
		let inset = (w + RADIUS - (x - cx).abs()).min(d + RADIUS - (z - cz).abs());
		if inset <= 0. {
			continue;
		}
		if ROCK[i] && hi - section(cz)[1] <= ROCK_RISE && lo <= section(cz)[1] + STEP {
			ground = ground.max(hi.min(base + inset * ROCK_GRADE));
		} else if foot + 0.001 >= hi {
			// A jump can clear a log at the edge of the path. Keep its top
			// solid on descent without letting a walker climb the side.
			ground = ground.max(hi);
		} else if head > lo {
			return (ground, true);
		}
	}
	(ground, false)
}

fn trail_props(z: f32) -> bool {
	z > 17. && z < 63.6 && !under_beam(z) && !(50.5..=53.).contains(&z)
}

fn surface(x: f32, z: f32, foot: f32) -> f32 {
	let base = terrain(x, z);
	if trail_props(z) {
		props(x, z, foot, f32::MIN, base).0
	} else {
		base
	}
}

// Classify the same support used by the collision motor. Trail props can
// carry the player on raised rock. The surrounding square is paved.
fn contact_surface(g: &Game<'_>, x: f32, z: f32, floor: f32) -> Surface {
	if g.scene() == crate::LAKE {
		return if x < 0. && z.abs() < 1.2 { Surface::Wood } else { Surface::Stone };
	}
	if g.scene() == crate::CHAPEL {
		// Centre line sampled from Pilgrim stone on the exported meadow, every 3 m.
		const STONE: [f32; 22] = [-2.95,-4.5,-4.35,-1.3,2.25,4.7,3.95,1.55,-0.65,-1.5,-1.55,
			-2.,-2.75,-2.7,-0.55,2.85,5.1,4.35,1.15,-1.2,-0.9,0.];
		let t = ((10. - z) / 3.).clamp(0., 20.999);
		let i = t as usize;
		let path = STONE[i] + (STONE[i+1]-STONE[i]) * (t-i as f32);
		return if z <= -52. || (z <= 10. && (x-path).abs() <= 1.25) { Surface::Stone } else { Surface::Grass };
	}
	if g.scene() == crate::MOUNTAINS {
		return crate::mountains::contact_surface(x, z);
	}
	if g.scene() == crate::FOREST {
		return crate::forgotten::contact_surface(x, z, g.get("forest.solved") == 1);
	}
	if z >= 63.6 {
		Surface::Stone
	} else if (50.5..=53.).contains(&z) || (trail_props(z) && floor > terrain(x, z) + 0.015) {
		Surface::Stone
	} else if z > 17. {
		Surface::Dirt
	} else {
		Surface::Pavement
	}
}

fn terrain(x: f32, z: f32) -> f32 {
	if z < 17. {
		return 2.2 * ((z - 10.) / 7.).clamp(0., 1.);
	}
	if z >= 64. {
		return if z <= 65. && (0.05..=1.55).contains(&x) {
			18.355
		} else if z >= 65. {
			18.2
		} else {
			18.15
		};
	}
	// Below the broken paving the right-hand steps climb back to the path.
	if z > 51.5 && z < 52.5 {
		return if x < 6.7 || z > 52.25 {
			11.25
		} else if z > 52. {
			11.44
		} else if z > 51.75 {
			11.63
		} else {
			11.82
		};
	}
	if z > 63.5 {
		return 17.995 + 0.155 * ((z - 63.5) / 0.4).min(1.);
	}
	section(z)[1]
}

fn under_beam(z: f32) -> bool {
	(z - 36.).abs() <= 0.25 + RADIUS
}

fn clear(x: f32, z: f32, foot: f32, eye_height: f32) -> bool {
	let side = x.abs();
	if !(-8.15..=70.2).contains(&z) || terrain(x, z) > foot + STEP {
		return false;
	}
	if z >= 63.6 {
		if (z - 64.95).abs() < 0.32 + RADIUS && !(0.50..=1.15).contains(&x) {
			return false;
		}
		let column = |row: f32| (side - 2.).hypot(z - row) < 0.75 + RADIUS;
		return side <= (if z >= 64.3 { 2.42 } else { 1.7 }) && !column(64.) && !column(69.);
	}
	if z > 17. {
		if under_beam(z) {
			// The beam leans slightly left. Include the top of the head.
			return (x + 6.).abs() <= 1.2 - RADIUS
				&& foot + eye_height + 0.14 <= 8.3 + 0.045 * (x + 6.);
		}
		if (50.5..=53.).contains(&z) {
			return (x - 6.).abs() <= 1.5 - RADIUS;
		}
		// Width measured normal to the trail. Project onto X at each Z slice.

		let [cx, _, width] = section(z);
		let slope = (section(z + 0.1)[0] - section(z - 0.1)[0]) * 5.;
		let (support, blocked) = props(x, z, foot, foot + eye_height + 0.14, terrain(x, z));
		return (x - cx).abs() <= width - RADIUS * slope.hypot(1.)
			&& support <= foot + STEP
			&& !blocked;
	}
	if z > 9.4 {
		return side <= 1.5 - RADIUS;
	}

	!covered(x, z)
}

pub fn covered(x: f32, z: f32) -> bool {
	let side = x.abs();
	let block = |cx: f32, cz: f32, half_x: f32, half_z: f32| {
		(x - cx).abs() < half_x + RADIUS && (z - cz).abs() < half_z + RADIUS
	};
	if side > 8.3 || (z > 8.12 && side > 2.15) || (z < -6.0 && side > 6.6) {
		return false;
	}
	// Bench, statue plinth, flower borders and cover, blue and red paint
	// stands, wagon, workshop boxes and the village lamp posts.
	block(0., 3.58, 1.48, 0.53)
		|| x.hypot(z) < 1.62
		|| ((side - 3.82).abs() < 0.61 && (z - 0.18).abs() < 2.65)
		|| block(4.65, 0.14, 0.42, 2.34)
		|| block(7.78, 0.14, 0.42, 2.34)
		|| block(6.42, -0.15, 0.54, 0.51)
		|| block(-6.21, 0.52, 0.57, 0.52)
		|| block(-6.0, 2.09, 0.63, 0.62)
		|| block(-6.22, 6.11, 1.34, 1.88)
		|| block(-4.52, -7.3, 0.23, 0.23)
		|| block(4.52, -6.51, 0.23, 0.23)
}

fn store(g: &mut Game<'_>, key: &str, value: i32) {
	if g.get(key) != value {
		g.set(key, value);
	}
}

fn stride(g: &mut Game<'_>, key: &str, value: f32) -> f32 {
	let sample = (value * 10000.).round() as i32;
	let delta = sample.saturating_sub(g.get(key)) as f32 / 10000.;
	store(g, key, sample);
	if delta.abs() > SPEED * g.step_seconds() + 0.002 {
		0.
	} else {
		delta
	}
}

// One transient value holds the accepted X/Z step in the stride sampler's
// 0.1 mm units. A full 60 Hz sprint advances 800 units along one axis.
fn pack_glide(dx: f32, dz: f32) -> i32 {
	let [x, z] = [dx, dz].map(|d| (d * 10000.).round() as i16);
	(x as u16 as i32) | ((z as i32) << 16)
}

fn coast(last: i32, dx: f32, dz: f32, limit: f32) -> Option<[f32; 2]> {
	let [vx, vz] = [last as i16, (last >> 16) as i16].map(|v| v as f32 / 10000.);
	// Retain the controller's steering. Opposing input brakes the jump.
	if last == 0 || vx * dx + vz * dz < 0. {
		return None;
	}
	let speed = vx.hypot(vz).min(limit);
	let (x, z) = if dx == 0. && dz == 0. { (vx, vz) } else { (dx, dz) };
	let input = x.hypot(z);
	let scale = speed.max(input).min(limit) / input;
	Some([x * scale, z * scale])
}

// Give Shift room to open up on the two long switchbacks and the mine
// bypass. Ease back to normal before the banks, guard, fork and stair.
fn mountain_pace(x: f32, z: f32) -> f32 {
	let quarry = (-4. - x).min((z - 28.).max((-21. - x).min(z - 22.)));
	let mine = (x - 4.).min((z - 16.).max(x - 13.)).min(28. - z).min(z - 7.);
	let bypass = (x + 15.).min(4. - z).min(z + 14.);
	let t = (quarry.max(mine).max(bypass) / 4.).clamp(0., 1.);
	1. + 0.34 * t * t * (3. - 2. * t)
}

// At the summit the bank joins the treads diagonally. Follow the open
// side of the paired torch bases before the shoulder hits the first one.
// No assist for a strafe, backstep, or movement away from the stair.
fn summit_step(x: f32, z: f32, dx: f32, dz: f32) -> [f32; 2] {
	if !(24.9..31.5).contains(&x) || !(-29.1..-23.7).contains(&z)
		|| dz >= -0.001 || dx.abs() > -dz
	{
		return [dx, dz];
	}
	let across = x.clamp(26.61, 29.98) - x;
	if across == 0. || dx * across < 0. {
		return [dx, dz];
	}
	// A player already pressed against a torch can be outside its centre
	// line. First skirt the circular base on its tangent. The normal
	// mountain clear() check still owns the final displacement.
	let (left, right, b) = if z > -26.76 {
		(25.79, 30.67, -26.76)
	} else {
		(25.96, 30.84, -28.98)
	};
	let along = z - b;
	let side = across.signum();
	let radial = x - if side > 0. { left } else { right };
	let gap = radial.hypot(along);
	if gap < 0.65 && gap > 0. && along > 0. && radial * side < 0.45 {
		let step = dx.hypot(dz) / gap;
		return [along * side * step, -radial * side * step];
	}
	let target = (across / (along - 0.47).max(0.15)).clamp(-2., 2.);
	if target.abs() <= (dx / dz).abs() {
		return [dx, dz];
	}
	let stride = dx.hypot(dz) / target.hypot(1.);
	[target * stride, -stride]
}

pub fn update(g: &mut Game<'_>) -> Result<Motion, String> {
	let dt = g.step_seconds();
	let [sx, _, sz] = g
		.local_position("stride")
		.ok_or("Missing stride controller")?;
	let dx = stride(g, "motor.x", sx);
	let dz = stride(g, "motor.z", sz);
	let reading = crate::hands::reading(g) || g.pressed("journal");
	let previous = g.local_position("walker").ok_or("Missing walker")?;
	let [mut x, y, mut z] = previous;
	let old_stance = g.get("motor.stance").clamp(0, 1000);
	let height = |s: i32| STAND + (LOW - STAND) * s as f32 / 1000.;
	let lake = g.scene() == crate::LAKE;
	let chapel = g.scene() == crate::CHAPEL;
	let forest = g.scene() == crate::FOREST;
	let mountain = g.scene() == crate::MOUNTAINS;
	// Consume stride deltas even while selecting so releasing A/D cannot cause a jump.
	// A diagonal input is locomotion. Only a stationary A/D selects a trio.
	let selecting = mountain && !g.held("sprint") && !g.held("city_up") && !g.held("city_down")
		&& (g.held("page_left") || g.held("page_right"))
		&& crate::mountains::selecting(g,x,z);
	let (dx, dz) = if reading || selecting { (0., 0.) } else { (dx, dz) };
	let terrain = |game: &Game<'_>, x, z, foot| {
		if lake {
			crate::lake_route::surface(game.get("lake.bells"), game.get("lake.flash"), x, z)
		} else if chapel {
			crate::chapel_map::ground(x,z)
		} else if mountain {
			crate::mountains::surface(game, x, z)
		} else if forest {
			0.
		} else {
			surface(x, z, foot)
		}
	};
	let mut foot = y - height(old_stance);
	let ground = terrain(g, x, z, foot);
	foot = foot.max(ground);
	let mut vy = g.get("motor.vy") as f32 / 1000.;
	let on_floor = foot <= ground + 0.001 && vy <= 0.;
	let duck = g.held("crouch") || (!lake && !chapel && !forest && !mountain && under_beam(z));
	let amount = (dt * 6666.67).round() as i32;
	let stance = (old_stance + if duck { amount } else { -amount }).clamp(0, 1000);
	store(g, "motor.stance", stance);
	let sprinting = g.held("sprint") && !duck && stance == 0;
	let speed = if duck {
		1.6
	} else if sprinting {
		SPEED
	} else {
		3.2
	};
	let step = speed / SPEED;
	let eye_height = height(stance);
	// Negative ticks remember a lost support, positive ticks a fresh press.
	// The two windows never overlap. Neither survives another input owner.
	let allowed = !reading && !selecting && !duck;
	let window = g.get("motor.jump");
	let press = allowed && g.pressed("jump");
	let jump = allowed && (press || window > 0) && (on_floor || window < 0);
	if jump {
		vy = 6.3;
	}
	// Shift alone owns cast suppression. A Velora jump can carry the last
	// accepted sprint step even when Shift is released on the takeoff tick.
	let velora = allowed && g.get("velora.unlocked") == 1;
	let attempting = dx.hypot(dz) > 0.001;
	let glide = if velora && !sprinting && (jump || !on_floor) {
		coast(g.get("motor.glide"), dx * step, dz * step, SPEED * dt)
	} else {
		None
	};
	let [dx, dz] = glide.unwrap_or([dx * step, dz * step]);
	let [dx, dz] = if mountain && on_floor && !jump {
		let pace = if sprinting { mountain_pace(x, z) } else { 1. };
		summit_step(x, z, dx * pace, dz * pace)
	} else {
		[dx, dz]
	};
	let clear = |x: f32, z: f32, foot: f32, height: f32| {
		if lake {
			crate::lake_route::clear(x, z) && terrain(g, x, z, foot) <= foot + STEP
		} else if chapel {
			// The terrain tapers into the first stair. Include a full sprint stride
			// of slope below its 35 cm rise so the approach does not snag.
			crate::chapel_map::walkable(x, z, g.get("chapel.solved") == 1)
				&& terrain(g, x, z, foot) <= foot + 0.45
		} else if mountain {
			crate::mountains::clear(g, previous, x, z, foot + STEP, on_floor && !jump)
		} else if forest {
			crate::forgotten::walkable(x, z, g.get("forest.solved") == 1)
		} else if z < -8.15 && g.get("valley.gate") == 1 {
			z >= -12. && x.abs() <= 1.89
		} else {
			// Releasing crouch at the threshold must not let a rising head
			// through the beam before this tick's vertical step is applied.
			let rise = if under_beam(z) { vy.max(0.) * dt } else { 0. };
			clear(x, z, foot, height + rise)
		}
	};
	let unobstructed = clear(x + dx, z + dz, foot, eye_height);
	if unobstructed {
		x += dx;
		z += dz;
	} else if mountain && on_floor && !jump && attempting
		&& (-24.5..-14.).contains(&x) && (-18. ..=-6.).contains(&z)
	{
		// On the curved fork shoulder an axis-only rejection loses almost
		// all forward speed. Sweep toward the intended tangent, preserving
		// support and collisions at every accepted step.
		let mut best = [0., 0.];
		let mut best_dot = 0.;
		for (s, c) in [(0.383, 0.924), (0.707, 0.707), (0.924, 0.383), (1., 0.)] {
			for sign in [-1., 1.] {
				let a = dx * c - sign * dz * s;
				let b = dz * c + sign * dx * s;
				let same = |v: f32, intent: f32| if v * intent < 0. { 0. } else { v };
				let (a, b) = (same(a, dx), same(b, dz));
				let dot = a * dx + b * dz;
				if dot > best_dot && clear(x + a, z + b, foot, eye_height) {
					best = [a, b];
					best_dot = dot;
				}
			}
		}
		x += best[0];
		z += best[1];
	} else {
		if clear(x + dx, z, foot, eye_height) {
			x += dx;
		}
		if clear(x, z + dz, foot, eye_height) {
			z += dz;
		}
	}
	let floor = terrain(g, x, z, foot);
	if on_floor && !jump && ground - floor <= STEP {
		foot = floor;
		vy = 0.;
	} else {
		vy = (vy - 19.6 * dt).max(-24.);
		foot += vy * dt;
		if foot <= floor {
			foot = floor;
			vy = 0.;
		}
	}
	store(g, "motor.vy", (vy * 1000.).round() as i32);
	let eye = [x, foot + eye_height, z];
	if eye != previous {
		g.position("walker", eye);
	}
	let distance = (x - previous[0]).hypot(z - previous[2]);
	let moving = distance > 0.0002;
	let grounded = foot <= floor + 0.001 && vy <= 0.;
	let carry = if velora && (sprinting || (glide.is_some() && !grounded)) {
		pack_glide(x - previous[0], z - previous[2])
	} else {
		0
	};
	store(g, "motor.glide", carry);
	// Keep the touchdown tick for contact audio and the rig's landing dip.
	// A buffered press launches on the first grounded input sample.
	let next = if !allowed || jump {
		0
	} else if on_floor && !grounded {
		-COYOTE_TICKS
	} else if press && vy <= 0. {
		BUFFER_TICKS
	} else if grounded && window < 0 {
		0
	} else {
		window - window.signum()
	};
	store(g, "motor.jump", next);
	let surface = contact_surface(g, x, z, floor);
	movement_audio::update(
		g,
		distance,
		grounded && floor > -50.,
		!on_floor && grounded && floor > -50.,
		sprinting,
		surface,
	);
	Ok(Motion {
		moving,
		blocked: !unobstructed && attempting,
		eye,
		grounded,
		sprinting,
	})
}
