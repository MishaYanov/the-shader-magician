//! Move the held mirror onto the incoming path. Its rim is cosmetic.
//! The script still decides whether the bolt glances, returns or hits.
use super::{Draw, GOLD, Motion, SILVER, motion::ease, route};
use glam::Vec3;

fn contact(offset: Vec3, velocity: Vec3) -> f32 {
    let direction = velocity.normalize_or_zero();
    let ahead = -direction.dot(offset);
    if ahead <= 0. || (offset + ahead * direction).length() >= route::CONTACT {
        return 0.;
    }
    // Start to lift from the palm before the last twelve ticks.
    ease((3.45 - ahead) / 2.22)
}

impl Motion<'_> {
    pub(super) fn shield(&self, hand: Vec3, forward: Vec3, bolt: i32) -> (Vec3, f32) {
        let sender = self.get("lake.sender");
        if !(1..=3).contains(&sender) || bolt == 0 || self.get("lake.aim") != 0 {
            return (hand, 0.);
        }
        let slot = sender - 1;
        let offset = self.point(["lake.bx", "lake.by", "lake.bz"]) - self.eye;
        let amount = if bolt == 1 {
            let frontal = self.get("lake.mask") & ((8 | 64) << slot) != 0;
            if !frontal || self.get("player.mana") < route::CATCH_COST {
                return (hand, 0.);
            }
            let guard = self.get("lake.guard");
            let lift = if guard > 0 {
                ease((13 - guard) as f32 / 5.)
            } else {
                1.
            };
            contact(offset, self.point(["lake.dx", "lake.dy", "lake.dz"])) * lift
        } else {
            // On contact the projectile charge has already been deducted.
            ease((self.get("lake.life") as f32 - 125.) / 14.)
        };
        if self.reduced {
            return (hand, amount);
        }
        let direction = offset.normalize_or_zero();
        let tangent = direction - forward * direction.dot(forward);
        let focus = self.eye + forward * 0.82 + tangent.clamp_length_max(0.26) * 0.82;
        (hand.lerp(focus, amount), amount)
    }

    // Paired silver crescents thicken around the open sightline. One side
    // peels away on a glancing block. Both turn gold on a true return.
    pub(super) fn glass_rim(&self, d: &mut Draw, p: Vec3, x: Vec3, y: Vec3, reach: f32, bolt: i32) {
        let count = if self.low { 5 } else { 9 };
        let color = if bolt == 2 && reach > 0. {
            GOLD
        } else {
            SILVER
        };
        for side in [-1., 1.] {
            if bolt == 3 && side > 0. && reach > 0. {
                continue;
            }
            let curve = |i: i32| {
                let t = i as f32 / count as f32;
                let (s, c) = ((t - 0.5) * 2.65).sin_cos();
                let swell = (t * std::f32::consts::PI).sin();
                p + (x * (c + swell * (0.092 + 0.14 * reach)) + y * s) * side
            };
            for i in 0..count {
                let k = ((i as f32 + 0.5) * std::f32::consts::PI / count as f32).sin();
                d.stroke(
                    curve(i),
                    curve(i + 1),
                    0.002 + k * (0.003 + 0.005 * reach),
                    color,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_miss_never_pulls_the_mirror_in_front_of_the_player() {
        let velocity = -Vec3::X * 6.;
        assert_eq!(contact(Vec3::X, velocity), 1.);
        assert_eq!(contact(Vec3::new(1., 0., 0.56), velocity), 0.);
        assert_eq!(contact(-Vec3::X, velocity), 0.);
    }
    #[test]
    fn guard_follows_the_shot_and_releases_even_if_catch_spent_last_mana() {
        let mut state = std::collections::BTreeMap::from([
            ("lake.bx".to_string(), 1000),
            ("lake.dx".into(), -6000),
            ("lake.mask".into(), 8),
            ("lake.sender".into(), 1),
            ("lake.life".into(), 145),
            ("player.mana".into(), 10),
        ]);
        let hand = Vec3::new(0.82, -0.152, -0.226);
        let test = |state: &_, bolt, reduced| {
            Motion {
                eye: Vec3::ZERO,
                state,
                clock: 0.,
                low: false,
                reduced,
            }
            .shield(hand, Vec3::X, bolt)
            .0
        };
        assert!(test(&state, 1, false).distance(Vec3::X * 0.82) < 0.0001);
        assert_eq!(test(&state, 1, true), hand);
        state.insert("player.mana".into(), 0);
        assert_eq!(test(&state, 1, false), hand);
        assert!(test(&state, 2, false).distance(Vec3::X * 0.82) < 0.0001);
        state.insert("lake.life".into(), 125);
        assert_eq!(test(&state, 2, false), hand);
    }
}
