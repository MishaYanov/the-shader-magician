//! Presentation history, local to one play session and scene generation.
mod body;
mod lamplight;
mod protection;
mod spells;
mod surge;
mod weather;
use super::ambience::Frame;
use glam::{Mat4, Vec3};
use runtime::{
    EntityKey,
    scene::{EntityId, Scene},
};
use std::collections::BTreeMap;
type Values = BTreeMap<String, i32>;
pub(super) type Contact = (Vec3, [f32; 3], Vec3);
pub(super) const HANDS: &str = "2803b04b-7407-583a-b9eb-a1a3983672e6";
fn value(v: &Values, k: &str) -> i32 {
    v.get(k).copied().unwrap_or(0)
}
fn entity(scene: &Scene, key: &str) -> Option<EntityId> {
    scene.entity_by_key(&EntityKey::new(key).ok()?)
}
fn point(scene: &Scene, key: &str) -> Option<Vec3> {
    let p = scene
        .world_matrix(entity(scene, key)?)
        .ok()?
        .w_axis
        .truncate();
    (p.y > -45.).then_some(p)
}
const MAPS: [(&str, &str); 7] = [
    ("valley_solved", "chroma_unlocked"),
    ("forest.solved", "textura_unlocked"),
    ("mountain.solved", "terra_unlocked"),
    ("chapel.solved", "lumina_unlocked"),
    ("caverns.solved", "velora.unlocked"),
    ("lake.solved", "specula_unlocked"),
    ("city.solved", "ignis_unlocked"),
];
const COLORS: [[f32; 3]; 7] = [
    [1., 0.39, 0.12],
    [0.24, 1., 0.57],
    [1., 0.57, 0.14],
    [1., 0.85, 0.4],
    [0.48, 0.25, 1.],
    [0.31, 0.91, 1.],
    [1., 0.16, 0.025],
];
fn area(id: &str) -> Option<usize> {
    Some(match id {
        "646b333c-b1c7-5c5b-a6ea-c4e0c7519c12" => 0,
        super::forest_surface::FOREST => 1,
        "35b6c41b-38cb-4889-90e8-6da264305faa" => 2,
        "86f09d8d-792b-4314-b152-23f6f044e679" => 3,
        "8e27ffaf-80b2-4246-9b8e-a5e20d66adcf" => 4,
        super::lake::ID => 5,
        "fd94bb67-c207-4d27-ada0-7b66316288a4" => 6,
        _ => return None,
    })
}
struct Plant {
    handle: EntityId,
    p: Vec3,
    base: [f32; 3],
    lean: Vec3,
}
struct Print {
    p: Vec3,
    stamp: f32,
    kind: i32,
}
#[derive(Default)]
pub(crate) struct Feel {
    generation: Option<u64>,
    chapter: usize,
    ignition: lamplight::Ignition,
    last: f32,
    eye: Vec3,
    forward: Vec3,
    surge: surge::Surge,
    body: body::Body,
    plants: Vec<Plant>,
    prints: Vec<Print>,
    contact: i32,
    hit: Option<Vec3>,
    solved: bool,
    unlocked: bool,
    wave: Option<(f32, Vec3)>,
    gift: Option<(f32, Vec3)>,
    empty: Option<f32>,
    mana: i32,
}
impl Feel {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn update(
        &mut self,
        scene: &mut Scene,
        id: &str,
        generation: u64,
        v: &Values,
        eye: Vec3,
        forward: Vec3,
        t: f32,
        steady: bool,
    ) {
        let Some(map) = area(id) else {
            *self = Self::default();
            return;
        };
        let (solved, unlocked) = MAPS[map];
        let solved = value(v, solved) > 0;
        let unlocked = value(v, unlocked) > 0;
        let contact = value(v, "audio.contact");
        let mana = value(v, "player.mana");
        let reset = self.generation != Some(generation) || self.chapter != map || t < self.last;
        if reset {
            *self = Self {
                generation: Some(generation),
                chapter: map,
                last: t,
                eye,
                forward,
                solved,
                unlocked,
                contact,
                mana,
                ..Self::default()
            };
            if map < 2 {
                for h in scene.entity_ids() {
                    let Some(path) = scene.model_path(h) else {
                        continue;
                    };
                    if !["Grass", "Fern", "Bush", "Shrub"]
                        .iter()
                        .any(|k| path.contains(k))
                    {
                        continue;
                    }
                    if let (Ok(world), Some(item)) = (scene.world_matrix(h), scene.get(h)) {
                        self.plants.push(Plant {
                            handle: h,
                            p: world.w_axis.truncate(),
                            base: item.transform().rotation,
                            lean: Vec3::ZERO,
                        })
                    }
                }
            }
        }
        if map == 6 {
            self.ignition.update(v, t, reset);
            self.ignition.remember([point(scene, "city-echo-0"), point(scene, "city-echo-1")]);
        }
        let dt = (t - self.last).clamp(0., 0.075);
        let step = eye - self.eye;
        let warp = step.length() > 2.4;
        if warp {
            self.prints.clear();
            self.body = body::Body::default();
            self.hit = None;
        }
        if !warp && dt > 0. && !steady {
            self.body.update(step, forward, self.forward, dt, v);
        }
        self.surge.step(v, t, steady || warp);
        let foot = eye - Vec3::Y * (1.64 - 0.00062 * value(v, "motor.stance") as f32);
        self.prints.retain(|s| t - s.stamp < 0.94);
        if !steady && contact != 0 && contact != self.contact && !warp && !matches!(map, 4 | 6) {
            let side = if contact & 64 != 0 { 0.13 } else { -0.13 };
            self.prints.push(Print {
                p: foot + side * forward.cross(Vec3::Y),
                stamp: t,
                kind: contact,
            });
        }
        let center = match map {
            4 => Vec3::new(
                value(v, "cav.x") as f32 * 0.001,
                value(v, "cav.y") as f32 * 0.001 + 1.,
                0.,
            ),
            6 => point(scene, "city-mage").unwrap_or(foot),
            _ => foot,
        };
        if solved && !self.solved {
            self.wave = Some((t, center));
        }
        if unlocked && !self.unlocked {
            self.gift = Some((t, center + Vec3::Y * 1.35 + forward * 1.4));
        }
        if self.mana > 0 && mana == 0 {
            self.empty = Some(t);
        }
        if !solved {
            self.wave = None
        }
        if !unlocked {
            self.gift = None
        }
        self.contact = contact;
        self.mana = mana;
        self.solved = solved;
        self.unlocked = unlocked;
        for plant in &mut self.plants {
            let delta = plant.p - foot;
            let beam = self.hit.map(|p| plant.p - p).unwrap_or(Vec3::splat(100.));
            let push =
                |d: Vec3| Vec3::new(d.z, 0., -d.x) * (1. - d.length() / 1.12).max(0.).powi(2);
            let target = if steady {
                Vec3::ZERO
            } else {
                push(delta) * 1.56 + push(beam) * 2.1
            };
            if target == Vec3::ZERO && plant.lean == Vec3::ZERO {
                continue;
            }
            plant.lean = plant.lean.lerp(
                target,
                1. - (-dt * if target == Vec3::ZERO { 6. } else { 16. }).exp(),
            );
            if steady || plant.lean.length_squared() < 0.000001 {
                plant.lean = Vec3::ZERO;
            }
            if let Some(item) = scene.get_mut(plant.handle) {
                item.transform_mut().rotation =
                    (Vec3::from_array(plant.base) + plant.lean).to_array();
            }
        }
        self.eye = eye;
        self.forward = forward;
        self.last = t;
    }
    pub(super) fn lens(&self, base: Mat4, aspect: f32, pose: i32) -> Mat4 {
        if matches!(self.chapter, 4 | 6) {
            base
        } else {
            self.surge
                .kick(self.body.lens(base, aspect, pose), self.last, pose)
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn draw<'a>(
        &'a mut self,
        scene: &'a Scene,
        objects: &mut Vec<renderer::vulkan::RenderObject<'a>>,
        f: &mut Frame,
        hit: Option<Contact>,
        lights: &mut Vec<renderer::vulkan::Light>,
        bank_view: Mat4,
    ) {
        if self.generation.is_none() {
            return;
        }
        self.hit = hit.map(|x| x.0);
        f.limit =
            (f.out.len() + if f.low { 56 } else { 130 }).min(engine_core::particles::MAX_PARTICLES);
        if !matches!(self.chapter, 4 | 6) {
            let depth = if self.chapter == 2 {
                super::highlands::hand_depth(f.eye, |i| {
                    point(scene, &format!("mountain-column-{i}")).map(|p| p.y)
                })
            } else {
                1.
            };
            let (crystal, grip, book) = self
                .body
                .hands(scene, objects, f.state, f.reduced, f.eye, depth, bank_view);
            // Protect blocks and confirmed hits before spending the remaining
            // particle allowance on staff ornament and background motion.
            protection::draw(scene, f, self.chapter, crystal, book, lights);
            self.surge.draw(f, crystal, hit, lights);
            spells::cast(
                f,
                crystal,
                grip,
                book,
                self.empty,
                self.gift,
                hit,
                lights,
                self.chapter,
            );
        }
        let first = f.out.len();
        weather::draw(scene, f, self.chapter, self.wave, &self.prints, lights);
        if self.chapter == 6 {
            // The city uses the unused share of the regional particle budget.
            f.limit =
                (first + if f.low { 158 } else { 360 }).min(engine_core::particles::MAX_PARTICLES);
            self.ignition.draw(f, self.wave, lights);
        }
    }
}
