//! Standalone presentation of the shared encounter heading. The script SDK
//! currently exposes position but not rotation. Awareness and pursuit volumes
//! are spheres and remain rotation independent in simulation.
use runtime::{entity_key::EntityKey, scene::Scene};
use std::collections::BTreeMap;

const VALLEY: &str = "646b333c-b1c7-5c5b-a6ea-c4e0c7519c12";
const FOREST: &str = "94e5f738-3bba-4e53-97c4-9245c135e403";
const MOUNTAINS: &str = "35b6c41b-38cb-4889-90e8-6da264305faa";

fn heading(scene: &str, values: &BTreeMap<String, i32>) -> Option<(&'static str, f32)> {
    let (animal, id) = match scene {
        VALLEY => ("deer", "1157fcff-355f-5dc2-98d9-b43c23e7b758"),
        FOREST => ("horse", "forest-horse"),
        MOUNTAINS => ("goat", "mountain-goat"),
        _ => return None,
    };
    let get = |field: &str| values.get(field).copied().unwrap_or_default();
    let active = get(&format!("{animal}.ai.enabled")) == 1;
    let dead = get(&format!("{animal}.dead")) == 1;
    let departing = animal == "deer" && get("valley_solved") == 1;
    let mut yaw = if active || dead || departing {
        get(&format!("{animal}.ai.yaw")) as f32 / 1000.
    } else {
        0.
    };
    // The authored return walk faces backward relative to the other clips.
    if (active || departing) && animal == "deer" && get("garden.pose") == 2 {
        yaw -= std::f32::consts::PI;
    }
    Some((id, yaw))
}

// The horse and goat have static bodies. Pitch in local space so they
// gather, strike and settle on the same ticks as the collision window.
fn pitch(scene: &str, values: &BTreeMap<String, i32>) -> f32 {
    let (animal, ticks, warning) = match scene {
        FOREST => ("horse", 72., -0.31),
        MOUNTAINS => ("goat", 66., 0.25),
        _ => return 0.,
    };
    let get = |field: &str| {
        values
            .get(&format!("{animal}.ai.{field}"))
            .copied()
            .unwrap_or(0)
    };
    if get("enabled") != 1 {
        return 0.;
    }
    let remaining = get("timer") as f32;
    match get("mode") {
        4 => {
            let t = (1. - remaining / ticks).clamp(0., 1.);
            warning * (std::f32::consts::PI * t).sin()
        }
        5 => 0.135,
        6 => {
            let recovery = if scene == FOREST { 132. } else { 120. };
            0.135 * (1. - (recovery - remaining) / 15.).clamp(0., 1.)
        }
        9 => -0.2 * (remaining / 60.).clamp(0., 1.),
        _ => 0.,
    }
}

pub(super) fn apply(scene: &mut Scene, scene_id: &str, values: &BTreeMap<String, i32>) {
    let Some((key, yaw)) = heading(scene_id, values) else {
        return;
    };
    let Ok(key) = EntityKey::new(key) else {
        return;
    };
    let Some(id) = scene.entity_by_key(&key) else {
        return;
    };
    let tilt = pitch(scene_id, values);
    if scene.get(id).is_some_and(|model| {
        let r = model.transform().rotation;
        (r[1] - yaw).abs() > 0.0005 || (r[0] - tilt).abs() > 0.0005
    }) && let Some(model) = scene.get_mut(id)
    {
        model.transform_mut().rotation[0] = tilt;
        model.transform_mut().rotation[1] = yaw;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warning_pose_is_species_specific_and_clears_on_restoration() {
        for (scene, animal, half, direction) in
            [(FOREST, "horse", 36, -1.), (MOUNTAINS, "goat", 33, 1.)]
        {
            let mut values = BTreeMap::from([
                (format!("{animal}.ai.enabled"), 1),
                (format!("{animal}.ai.mode"), 4),
                (format!("{animal}.ai.timer"), half),
            ]);
            assert!(pitch(scene, &values) * direction > 0.2);
            values.insert(format!("{animal}.ai.enabled"), -1);
            assert_eq!(pitch(scene, &values), 0.);
        }
    }

    #[test]
    fn deer_return_clip_does_not_double_turn() {
        let values = BTreeMap::from([
            ("deer.ai.enabled".to_owned(), 1),
            ("deer.ai.yaw".to_owned(), 1571),
            ("garden.pose".to_owned(), 2),
        ]);
        let (_, yaw) = heading(VALLEY, &values).unwrap();
        assert!((yaw + std::f32::consts::FRAC_PI_2).abs() < 0.001);
    }

    #[test]
    fn restored_deer_follows_the_woodland_route_heading() {
        let values = BTreeMap::from([
            ("deer.ai.enabled".to_owned(), -1),
            ("deer.ai.yaw".to_owned(), -3142),
            ("valley_solved".to_owned(), 1),
            ("garden.pose".to_owned(), 2),
        ]);
        let (_, yaw) = heading(VALLEY, &values).unwrap();
        assert!(yaw.cos() > 0.999);
    }

    #[test]
    fn horse_heading_resets_after_restoration() {
        let mut values = BTreeMap::from([
            ("horse.ai.enabled".to_owned(), 1),
            ("horse.ai.yaw".to_owned(), -1571),
        ]);
        assert_eq!(heading(FOREST, &values), Some(("forest-horse", -1.571)));
        values.insert("horse.ai.enabled".to_owned(), -1);
        assert_eq!(heading(FOREST, &values), Some(("forest-horse", 0.)));
        assert!(heading("menu", &values).is_none());
    }
}
