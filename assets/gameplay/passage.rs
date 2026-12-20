//! First visits use the open road. A restored pair also permits Atlas travel.
use crate::{FOREST, MOUNTAINS, VALLEY, chapters, inventory};
use engine_script_sdk::Game;

pub fn valley_arrival(g: &mut Game<'_>) {
	for key in [
		"chapter.end",
		"valley.gate",
		"mountain.active",
		"mountain.exit",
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
	if g.get("fps.pose") != 8 || g.get("fps.page") != 3 || g.get("player.hp") <= 0 {
		if g.get("atlas.target") != 0 {
			g.set("atlas.target", 0);
		}
		return false;
	}
	let unlocked =
		g.get("forest.solved") == 1 && (g.scene() != MOUNTAINS || g.get("mountain.solved") == 1);
	let ids = [VALLEY, FOREST, MOUNTAINS];
	let allowed = [
		chapters::VALLEY,
		chapters::FOREST,
		chapters::MOUNTAINS && g.get("mountain.visited") == 1,
	];
	let mut options = [0; 3];
	let mut count = 0;
	for i in (0..3).rev() {
		if unlocked && allowed[i] && g.scene() != ids[i] {
			options[count] = i + 1;
			count += 1;
		}
	}
	if count == 0 {
		return false;
	}
	let previous = g.get("atlas.target") as usize;
	let mut selected = options[..count]
		.iter()
		.position(|&k| k == previous)
		.unwrap_or(0);
	if g.pressed("terra_up") || g.pressed("terra_down") {
		selected = (selected + 1) % count;
	}
	let target = options[selected];
	if target != previous {
		g.set("atlas.target", target as i32);
	}
	if !g.pressed("atlas_confirm") {
		return false;
	}
	inventory::commit(g);
	g.travel(ids[target - 1]);
	true
}

pub fn forest_exit(g: &mut Game<'_>) -> Result<bool, String> {
	if atlas(g) {
		return Ok(true);
	}
	if !chapters::MOUNTAINS
		&& g.get("forest.solved") == 1
		&& g.get("forest.root") == 0
		&& g.get("chapter.end") == 0
	{
		g.set("chapter.end", 1);
	}
	if chapters::MOUNTAINS
		&& g.get("forest.solved") == 1
		&& g.get("player.hp") > 0
		&& !crate::hands::reading(g)
	{
		let [x, _, z] = g.local_position("walker").ok_or("Missing forest walker")?;
		if z <= -48. && (x + 7.8).abs() <= 1.9 {
			inventory::commit(g);
			g.travel(MOUNTAINS);
			return Ok(true);
		}
	}
	Ok(false)
}

pub fn north(g: &mut Game<'_>) -> Result<bool, String> {
	if g.get("valley.gate") != 1 {
		g.set("valley.gate", 1);
	}
	if atlas(g) {
		return Ok(true);
	}
	let [x, _, z] = g.local_position("walker").ok_or("Missing Valley walker")?;
	if g.get("chapter.end") == 0
		&& z <= -9.35
		&& x.abs() <= 1.89
		&& g.get("player.hp") > 0
		&& !crate::hands::reading(g)
	{
		inventory::commit(g);
		if chapters::FOREST {
			g.travel(FOREST);
		} else {
			g.set("chapter.end", 1);
		}
		return Ok(true);
	}
	Ok(false)
}
