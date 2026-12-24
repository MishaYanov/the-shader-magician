//! Contacts come from accepted movement, so a wall cannot produce footsteps.
use engine_script_sdk::Game;

#[derive(Clone, Copy)]
pub enum Surface {
	Grass = 0,
	Dirt = 1,
	Pavement = 2,
	Stone = 3,
	#[allow(dead_code)]
	Wood = 4,
	Gravel = 5,
}

// The contact packs a rolling serial, surface, pace and staff-plant flag.
// It is presentation state. The host consumes it once per scene generation.
pub fn update(
	g: &mut Game<'_>,
	distance: f32,
	grounded: bool,
	landed: bool,
	sprinting: bool,
	surface: Surface,
) {
	let crouching = g.get("motor.stance") > 500;
	let pace = if landed {
		3
	} else if crouching {
		0
	} else if sprinting {
		2
	} else {
		1
	};
	let interval = match pace {
		0 => 950,
		2 => 1500,
		_ => 1250,
	};
	let old = g.get("audio.distance");
	let gliding = sprinting && g.get("velora.unlocked") == 1;
	if (!grounded || gliding || distance < 0.001) && !landed {
		if old != 0 {
			g.set("audio.distance", 0);
		}
		return;
	}
	// The first contact comes promptly; subsequent contacts follow actual travel.
	let accumulated =
		if old == 0 { interval - 320 } else { old } + (distance * 1000.).round() as i32;
	if !landed && accumulated < interval {
		g.set("audio.distance", accumulated);
		return;
	}
	let serial = ((g.get("audio.contact") >> 6) + 1) & 0x00ff_ffff;
	let staff = pace == 1
		&& serial % 2 == 0
		&& !crate::hands::reading(g)
		&& !g.held("cast")
		&& !g.held("defend")
		&& !matches!(g.get("fps.pose"), 11 | 14..=21);
	g.set(
		"audio.contact",
		(serial << 6) | ((staff as i32) << 5) | (pace << 3) | surface as i32,
	);
	g.set(
		"audio.distance",
		if landed {
			1
		} else {
			(accumulated - interval).max(1)
		},
	);
}
