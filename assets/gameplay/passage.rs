//! First visits use the open road. A restored pair also permits Atlas travel.
use crate::{CAVERNS, CHAPEL, FOREST, MOUNTAINS, VALLEY, chapters, inventory};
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

pub fn leave_city(g: &mut Game<'_>) {
	g.set("city.active", 0);
	g.set("ignis.equipped", 0);
	g.set("specula.equipped", 0);
	inventory::commit(g);
}

pub fn atlas(g: &mut Game<'_>) -> bool {
	if g.get("fps.pose") != 8 || g.get("fps.page") != 3 || g.get("player.hp") <= 0 {
		if g.get("atlas.target") != 0 {
			g.set("atlas.target", 0);
		}
		return false;
	}
	let unlocked =
		g.get("forest.solved") == 1 && (g.scene() != crate::CITY || g.get("city.solved") == 1) && (g.scene() != crate::LAKE || g.get("lake.solved") == 1) && (g.scene() != CHAPEL || g.get("chapel.solved") == 1) && (g.scene() != MOUNTAINS || g.get("mountain.solved") == 1);
	let ids = [VALLEY, FOREST, MOUNTAINS, CHAPEL, CAVERNS, crate::LAKE, crate::CITY, crate::HEART];
	let allowed = [
		chapters::VALLEY,
		chapters::FOREST,
		chapters::MOUNTAINS && g.get("mountain.visited") == 1,
		chapters::CHAPEL && g.get("chapel.visited") == 1,
		chapters::CAVERNS && g.get("caverns.visited") == 1,
		chapters::LAKE && g.get("lake.visited") == 1,
		chapters::CITY && g.get("city.visited") == 1,
		chapters::HEART && g.get("heart.visited")==1,
	];
	let mut options = [0; 8];
	let mut count = 0;
	for i in (0..ids.len()).rev() {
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
	if g.pressed("terra_up") {
		selected = (selected + count - 1) % count;
	} else if g.pressed("terra_down") {
		selected = (selected + 1) % count;
	}
	let target = options[selected];
	if target != previous {
		g.set("atlas.target", target as i32);
	}
	if !g.pressed("atlas_confirm") {
		return false;
	}
	if g.scene() == crate::CITY {
		leave_city(g);
	} else {
		inventory::commit(g);
	}
	if g.scene() == crate::LAKE {
		g.set("lake.active", 0);
		g.set("lake.mirror", 0);
		g.set("specula.equipped", 0);
	}
	if g.scene() == CAVERNS {
		g.set("caverns.active", 0);
	}
	crate::chapel::reset_channel(g);
	g.travel(ids[target - 1]);
	true
}

// The chisel is just inside the doors. Leave room to collect and inspect it
// before stepping through the back of the Chapel.
pub fn chapel_exit(g: &mut Game<'_>) -> Result<bool, String> {
	if atlas(g) {
		return Ok(true);
	}
	if g.get("chapel.solved") == 0 || g.get("chapel.dawn") > 0
		|| g.get("chapel.intro") > 0 || g.get("player.hp") <= 0 || crate::hands::reading(g)
	{
		return Ok(false);
	}
	let [x, _, z] = g.local_position("walker").ok_or("Missing Chapel walker")?;
	if z > -59. || x.abs() > 1.35 {
		return Ok(false);
	}
	if !chapters::CAVERNS {
		if g.get("chapter.end") == 0 {
			g.set("chapter.end", 1);
		}
		return Ok(false);
	}
	inventory::commit(g);
	crate::chapel::reset_channel(g);
	g.travel(CAVERNS);
	Ok(true)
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
