//! First visits use the open road. A restored pair also permits Atlas travel.
use crate::{FOREST, VALLEY, inventory};
use engine_script_sdk::Game;

pub fn valley_arrival(g: &mut Game<'_>) {
	for key in [
		"valley.gate",
		"forest.active",
		"forest.defend",
		"forest.reject",
		"fps.page",
	] {
		if g.get(key) != 0 {
			g.set(key, 0);
		}
	}
	if g.get("forest.visited") == 1 {
		inventory::commit(g);
		g.save();
	}
}

pub fn atlas(g: &mut Game<'_>) -> bool {
	if g.get("fps.pose") != 8
		|| g.get("fps.page") != 3
		|| g.get("forest.solved") != 1
		|| g.get("player.hp") <= 0
		|| !g.pressed("atlas_confirm")
	{
		return false;
	}
	inventory::commit(g);
	let destination = if g.scene() == FOREST { VALLEY } else { FOREST };
	g.travel(destination);
	true
}

pub fn north(g: &mut Game<'_>) -> Result<bool, String> {
	if g.get("valley.gate") != 1 {
		g.set("valley.gate", 1);
	}
	if atlas(g) {
		return Ok(true);
	}
	let [x, _, z] = g.local_position("walker").ok_or("Missing Valley walker")?;
	if z <= -13. && x.abs() <= 1.68 && g.get("player.hp") > 0 && !crate::hands::reading(g) {
		inventory::commit(g);
		g.travel(FOREST);
		return Ok(true);
	}
	Ok(false)
}
