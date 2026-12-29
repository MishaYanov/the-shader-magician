//! Only a complete Chroma solution can release the restoration wave.
//! The spell system owns impacts. It tints a seal with one of PALETTE's
//! linear colors after the tutorial grants Chroma at the painting.
use engine_script_sdk::{Game, Gameplay, export_gameplay};
mod bindings;
mod chapters;
mod cavern_course;
mod cavern_motion;
mod caverns;
const CAVERNS: &str = "8e27ffaf-80b2-4246-9b8e-a5e20d66adcf";
mod duet_score;
mod fragment_score;
mod heart;
mod run;
mod painting;
const HEART: &str = "3bcc7424-6421-5eb4-b6b4-6a788c14f768";
mod city;
mod city_aim;
const CITY: &str = "fd94bb67-c207-4d27-ada0-7b66316288a4";
mod lake;
mod lake_route;
const LAKE: &str = "319ced26-f74a-4b3e-8f35-4aac7102797e";
mod chapel;
mod chapel_map;
const CHAPEL: &str = "86f09d8d-792b-4314-b152-23f6f044e679";
const CHAPEL_RETRY: &str = "52da6579-00d1-44af-95f7-996fc001cfcc";
mod combat;
mod encounter_ai;
mod mountain_map;
mod mountains;
const MOUNTAINS: &str = "35b6c41b-38cb-4889-90e8-6da264305faa";
const MOUNTAIN_RETRY: &str = "84d34713-5b2d-4465-a340-939c6c761687";
mod forest_map;
mod forest_map2;
mod forgotten;
mod passage;
const FOREST: &str = "94e5f738-3bba-4e53-97c4-9245c135e403";
const FOREST_RETRY: &str = "e5723174-c094-448b-910f-6b5a9ee7de2e";
mod garden;
mod hands;
mod inventory;
mod motor;
mod movement_audio;
mod paint_fx;
mod stream;
mod tutorial;
use bindings::*;

const PALETTE: [[f32; 4]; 3] = [
	[1.0, 0.62, 0.035, 1.0],
	[0.04, 0.25, 1.0, 1.0],
	[1.0, 0.045, 0.04, 1.0],
];
const NEUTRAL: [f32; 4] = [1.0; 4];
const END: f32 = 40.0;
const METRES_PER_SECOND: f32 = 10.0;

#[derive(PartialEq, Debug)]
enum ResultSet {
	Incomplete,
	Reject,
	Solved,
}

fn evaluate(seals: [[f32; 4]; 3]) -> ResultSet {
	if seals.iter().any(|paint| !PALETTE.contains(paint)) {
		ResultSet::Incomplete
	} else if seals == PALETTE {
		ResultSet::Solved
	} else {
		ResultSet::Reject
	}
}

fn illumination(g: &mut Game<'_>, radius: f32, previous: f32) {
	for &(id, range, color, power) in LIGHTS {
		if id == "f39b2d18-0001-5fac-9ac6-17bcb1933649" && radius >= range {
			if previous < 0.0 {
				g.light(id, false, 0., color);
			}
			continue;
		}
		if previous < 0.0 || (previous < range && radius >= range) {
			g.light(
				id,
				true,
				power,
				if radius >= range { color } else { [0.65; 3] },
			);
		}
	}
}

fn publish(g: &mut Game<'_>, radius: f32) {
	let time = if radius >= END && g.get("time_restored") == 1 {
		1.0
	} else {
		0.0
	};
	let unlocked = if radius > 0.0 || g.get("chroma_unlocked") == 1 {
		1.0
	} else {
		0.0
	};
	g.position(WAVE, [radius, time, unlocked]);
}

fn ring(g: &mut Game<'_>, radius: f32) {
	for (j, key) in ARCS.into_iter().enumerate() {
		let angle = std::f32::consts::TAU * j as f32 / ARCS.len() as f32;
		let pos = if radius >= END {
			[0., -120., 0.]
		} else {
			[
				radius * angle.sin(),
				0.18 + (radius - 10.).clamp(0., 14.) * 0.026,
				radius * angle.cos(),
			]
		};
		g.position(key, pos);
	}
}
fn resume(g: &mut Game<'_>) {
	let tick = g.get("valley_motion_ticks");
	if tick >= 810 {
		return;
	}
	g.set("valley_motion_ticks", tick + 1);
	let t = (tick + 1) as f32 * g.step_seconds();
	for &(id, role, i, [x, y, z]) in MOTION {
		if t > 3.1 && role != "bird" {
			continue;
		}
		let p = match role {
			"bird" => {
				let u = t.min(13.0);
				[
					x + 2.82 * u,
					y + 1.08 * u + 0.18 * (u * 2.7 + i).sin() - 0.18 * i.sin(),
					z - 1.49 * u,
				]
			}
			"scroll" | "leaf" => {
				let u = t.min(3.0);
				let floor = if role == "leaf" { 18.25 } else { 0.07 };
				[
					x + u * 0.74,
					(y - u * 1.4).max(floor),
					z + 0.31 * ((i + u * 3.0).sin() - i.sin()),
				]
			}
			_ => {
				let floor = if role == "basket" { 0.30 } else { 0.13 };
				let v = if role == "basket" {
					0.0
				} else {
					9.81 * (0.417 - 0.066 * (i - 12.0))
				};
				let u = t.min(((v * v + 19.62 * (y - floor).max(0.0)).sqrt() - v) / 9.81);
				[
					x - u * 1.34,
					(y - v * u - 4.905 * u * u).max(floor),
					z - u * 0.4,
				]
			}
		};

		g.position(id, p);
	}
}
struct Magician;

impl Gameplay for Magician {
	fn enter(g: &mut Game<'_>) -> Result<(), String> {
		if g.scene() == HEART { return heart::enter(g); }
		if g.scene() == CITY {
			return city::init(g);
		}
		if g.scene() == LAKE {
			g.position("lake-aim", [0., 0., -16.99]);
			return Ok(());
		}
		if g.scene() == CAVERNS {
			return caverns::init(g);
		}
		if g.scene() == CHAPEL {
			return chapel::enter(g);
		}
		if g.scene() == MOUNTAINS {
			return mountains::enter(g);
		}
		if g.scene() == FOREST {
			return forgotten::enter(g);
		}
		if g.scene() != VALLEY {
			return Ok(());
		}
		if g.get("journey.complete")==1 {
            let rgb=g.get("flower.rgb");
            let ch=|shift:u32| ((rgb>>shift)&255) as f32/255.;
            g.position("last-flower",[1.64,18.22,65.45]);
            g.tint("last-flower",[ch(16),ch(8),ch(0),1.]);
        }
        tutorial::enter(g);
		inventory::enter(g);
		let solved = g.get("valley_solved") == 1;
		let radius = if solved { END } else { 0.0 };
		// Restore the scene by distance instead of starting thousands of
		// simultaneous material tracks on the first catch-up frame.
		// Negative Y is reserved for the silent checkpoint sweep.
		if solved {
			g.position(WAVE, [0., -0.5, 1.]);
		} else {
			publish(g, radius);
		}
		illumination(g, radius, -1.0);
		if solved {
			for (id, c) in SEALS.into_iter().zip(PALETTE) {
				g.tint(id, c);
				g.visible(id, false);
			}
			for id in NULL {
				g.visible(id, false);
			}
		}
		Ok(())
	}

	fn update(g: &mut Game<'_>) -> Result<(), String> {
        if g.get("journey.complete")==1 && g.get("postgame.arrived")==0 && g.get("heart.phase")==0 {
            // Each region commits its own entrance after restoring its local state.
            g.set("postgame.arrived",1);
        }
        if g.get("time_restored")==0 {g.set("journey.ticks",g.get("journey.ticks").saturating_add(1));}
        if g.scene()==HEART {return heart::step(g);}
		if g.scene() == CITY {
			if !passage::atlas(g) {
				city::step(g)?;
			}
			return Ok(());
		}
		if g.scene() == LAKE {
			if !passage::atlas(g) {
				lake::step(g)?;
			}
			return Ok(());
		}
		if g.scene() == CAVERNS {
			if g.get("caverns.solved") == 1 && passage::atlas(g) {
				return Ok(());
			}
			return caverns::step(g);
		}
		if g.scene() == CHAPEL_RETRY {
			g.travel(CHAPEL);
			return Ok(());
		}
		if g.scene() == CHAPEL {
			if !passage::chapel_exit(g)? {
				chapel::step(g)?;
			}
			return Ok(());
		}
		if g.get("chapel.active") != 0 {
			chapel::reset_channel(g);
			g.set("chapel.active", 0);
		}
		if g.scene() == MOUNTAIN_RETRY {
			g.travel(MOUNTAINS);
			return Ok(());
		}
		if g.scene() == MOUNTAINS {
			if !passage::atlas(g) {
				mountains::step(g)?;
			}
			return Ok(());
		}
		if g.scene() == FOREST_RETRY {
			g.travel(FOREST);
			return Ok(());
		}
		if g.scene() == FOREST {
			if !passage::forest_exit(g)? {
				forgotten::step(g)?;
			}
			return Ok(());
		}
		if g.scene() == combat::RETRY {
			g.travel(VALLEY);
			return Ok(());
		}
		if g.scene() != VALLEY {
			return Ok(());
		}
		inventory::arrive(g);
		if g.get("journey.arrived") == 0 {
			g.set("journey.arrived", 1);
			// Returning via the Atlas commits the visit after clearing transient state.
			if g.get("forest.visited") == 0 {
				g.save();
			}
		}
		if !combat::prepare(g) {
			return Ok(());
		}
		let [radius, phase, _] = g.local_position(WAVE).ok_or("Missing Valley wave")?;
		if phase < 0. && g.get("valley_solved") == 1 {
			if radius == 0. {
				g.set("valley.stroke", 0);
				passage::valley_arrival(g);
				inventory::clear_feedback(g);
				// An old checkpoint may have been made during a cast or a jump.
				for key in [
					"fps.pose",
					"fps.left",
					"fx.shot",
					"fx.phase",
					"stream.active",
					"stream.hit",
					"stream.splash",
					"deer.contact",
					"audio.distance",
					"motor.x",
					"motor.z",
					"motor.stance",
					"motor.vy",
					"motor.jump",
					"motor.glide",
					"garden.pose",
					"chroma.aim",
					"chroma.lift",
					"player.invuln",
				] {
					if g.get(key) != 0 {
						g.set(key, 0);
					}
				}
				combat::clear_cloud(g);
				if g.get("deer.dead") == 1 {
					garden::fallen(g);
				}
				g.position(WAVE, [1., -0.5, 1.]);
				return Ok(());
			}
			tutorial::step(g)?;
			if radius >= END - 1. {
				publish(g, END);
			} else {
				g.position(WAVE, [radius + 1., -0.5, 1.]);
			}
			return Ok(());
		}
		tutorial::step(g)?;
		if g.get("player.hp") < 0 {
			return Ok(());
		}
		let [old, time, unlocked] = g.local_position(WAVE).ok_or("Missing Valley wave")?;
		if g.get("valley_solved") != 1 {
			if g.get("chroma_unlocked") != 1 {
				return Ok(());
			}
			if unlocked == 0.0 {
				publish(g, 0.0);
			}
			let paint = SEALS.map(|id| g.color(id).unwrap_or(NEUTRAL));
			match evaluate(paint) {
				ResultSet::Incomplete => return Ok(()),
				ResultSet::Reject => {
					g.set("valley.reject", 42);
					for id in SEALS {
						g.tint(id, NEUTRAL);
					}
					return Ok(());
				}
				ResultSet::Solved => {
					inventory::commit(g);
					g.set("valley_solved", 1);
					garden::deactivate(g);
					if g.get("deer.dead") == 0 {
						g.set("deer.hp", 30);
					}
					g.save();
					// A final stroke carries the pigment back to the Keeper.
					// This is local to the solve and never restarts on load.
					if !g.held("reduce_motion") {
						g.set("valley.stroke", 30);
					}
					return Ok(());
				}
			}
		}
		let stroke = g.get("valley.stroke");
		if stroke > 0 {
			g.set("valley.stroke", stroke - 1);
			return Ok(());
		}
		if old >= 22. && passage::north(g)? {
			return Ok(());
		}
		if old < END {
			let next = (old + METRES_PER_SECOND * g.step_seconds()).min(END);
			publish(g, next);
			ring(g, next);
			illumination(g, next, old);
			let [deer_x, _, deer_z] = g.local_position(garden::DEER).unwrap();
			let reach = deer_x.hypot(deer_z);
			if old < reach && next >= reach {
				combat::clear_cloud(g);
			}
			if old < 9.0 && next >= 9.0 {
				for id in SEALS {
					g.visible(id, false);
				}
			}
		} else if time == 0.0 && g.get("time_restored") == 1 {
			publish(g, END);
		} else if time == 1.0 {
			resume(g);
		}
		Ok(())
	}
}
export_gameplay!(Magician);
