//! Project-owned atmospheric particles share the existing depth-tested particle pass.
//! The two texture IDs are authored as inactive templates by tools/atmosphere.py.
use engine_core::{
    asset_catalog::AssetId,
    components::{ParticleSpriteBlend, SceneEnvironment, SkySettings},
    particles::{MAX_PARTICLES, ParticleSample},
};
use glam::{Mat4, Vec3};
use runtime::{EntityKey, scene::Scene};
use std::{
    collections::BTreeMap,
    sync::{Arc, LazyLock},
};

pub(crate) mod ascent;
mod duet;
mod glades;
pub(super) mod hearth;
use super::lake::ID as LAKE;
const CITY: &str = "fd94bb67-c207-4d27-ada0-7b66316288a4";
pub(super) const HEART: &str = "3bcc7424-6421-5eb4-b6b4-6a788c14f768";
const GEODE: &str = "8e27ffaf-80b2-4246-9b8e-a5e20d66adcf";
const HILL: &str = "86f09d8d-792b-4314-b152-23f6f044e679";
const VALLEY: &str = "646b333c-b1c7-5c5b-a6ea-c4e0c7519c12";
const RIDGE: &str = "35b6c41b-38cb-4889-90e8-6da264305faa";
use super::forest_surface::FOREST;
static LIGHT: LazyLock<Arc<AssetId>> =
    LazyLock::new(|| Arc::new(AssetId::new("eda269a4-36fe-48bb-94db-444b86a5bf71").unwrap()));
static MIST: LazyLock<Arc<AssetId>> =
    LazyLock::new(|| Arc::new(AssetId::new("ab567cce-fb74-4475-b5fa-c3cd0415e3e3").unwrap()));
static RING: LazyLock<EntityKey> =
    LazyLock::new(|| EntityKey::new("98eab309-364a-59bd-b61a-5aaedb02f606").unwrap());

pub(super) struct Frame<'a> {
    pub out: &'a mut Vec<ParticleSample>,
    pub eye: Vec3,
    pub vp: Mat4,
    pub t: f32,
    pub low: bool,
    pub reduced: bool,
    pub wave: f32,
    pub(super) state: &'a BTreeMap<String, i32>,
    pub(super) limit: usize,
}

impl Frame<'_> {
    pub fn get(&self, key: &str) -> i32 {
        self.state.get(key).copied().unwrap_or(0)
    }
    pub fn mote(&mut self, p: Vec3, size: f32, c: [f32; 3], a: f32) {
        self.sample(p, size, c, a, None)
    }
    pub fn glow(&mut self, p: Vec3, size: f32, c: [f32; 3], a: f32) {
        self.sample(p, size, c, a, Some(&LIGHT))
    }
    pub fn mist(&mut self, p: Vec3, size: f32, c: [f32; 3], a: f32) {
        self.sample(p, size, c, a, Some(&MIST))
    }
    fn sample(
        &mut self,
        p: Vec3,
        size: f32,
        color: [f32; 3],
        alpha: f32,
        sprite: Option<&Arc<AssetId>>,
    ) {
        if self.out.len() >= self.limit || alpha < 0.002 || size <= 0. {
            return;
        }
        let clip = self.vp * p.extend(1.);
        let pad = size * 0.5 * self.vp.row(1).truncate().length();
        if clip.w <= 0.08 || clip.x.abs() > clip.w + pad || clip.y.abs() > clip.w + pad {
            return;
        }
        let distance = self.eye.distance(p);
        let fade = ((80. - distance) / 12.).clamp(0., 1.)
            * ((distance - 0.25 - size * 0.22) / (0.5 + size * 0.35)).clamp(0., 1.);
        let opacity = (alpha * fade).clamp(0., 1.);
        if opacity < 0.002 {
            return;
        }
        self.out.push(ParticleSample {
            position: p.to_array(),
            size,
            color,
            opacity,
            sprite_asset_id: sprite.cloned(),
            sprite_blend: ParticleSpriteBlend::Alpha,
            sprite_frame: None,
            rotation_radians: 0.,
            sprite_down: None,
        });
    }
}

pub(super) struct Region<'a> {
    id: &'a str,
    state: &'a BTreeMap<String, i32>,
    wave: f32,
    deer: Option<Vec3>,
    low: bool,
    reduced: bool,
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn mix(a: [f32; 3], b: [f32; 3], s: f32) -> [f32; 3] {
    Vec3::from_array(a).lerp(b.into(), s).into()
}

impl<'a> Region<'a> {
    pub fn new(
        id: &'a str,
        state: &'a BTreeMap<String, i32>,
        scene: &Scene,
        low: bool,
        reduced: bool,
    ) -> Option<Self> {
        if !matches!(
            id,
            HILL | VALLEY | FOREST | RIDGE | GEODE | HEART | LAKE | CITY
        ) {
            return None;
        }
        let wave = if id == VALLEY {
            scene
                .entity_by_key(&RING)
                .and_then(|e| scene.world_matrix(e).ok())
                .map_or(0., |m| if m.w_axis.y < 0. { 40. } else { m.w_axis.x })
        } else {
            0.
        };
        let deer = if id == VALLEY && state.get("valley_solved") == Some(&1) {
            static STAG: LazyLock<EntityKey> =
                LazyLock::new(|| EntityKey::new("1157fcff-355f-5dc2-98d9-b43c23e7b758").unwrap());
            scene.entity_by_key(&STAG)
                .and_then(|id| scene.world_matrix(id).ok())
                .map(|m| m.w_axis.truncate())
        } else {
            None
        };
        Some(Self {
            id,
            state,
            wave,
            deer,
            low,
            reduced,
        })
    }

    pub fn sky(
        &self,
        sky: &SkySettings,
        env: &SceneEnvironment,
    ) -> (SkySettings, SceneEnvironment) {
        let mut sky = sky.clone();
        let mut env = env.clone();
        let get = |k: &str| self.state.get(k).copied().unwrap_or(0);
        if let Some(fog) = env.fog.as_mut() {
            match self.id {
                RIDGE if get("mountain.solved") == 1 => {
                    // Clear the sightline across the last span as the eyelids lift.
                    // The blue haze still covers the distant alpine silhouettes.
                    let u = if self.reduced { 1. } else {
                        ease(1. - get("mountain.wake").clamp(0, 72) as f32 / 72.)
                    };
                    fog.start_distance += 15. * u;
                    fog.density *= 1. - 0.67 * u;
                    fog.color_linear = mix(fog.color_linear, [0.24, 0.365, 0.57], u);
                }
                HILL => {
                    let s = if get("chapel.solved") == 0 {
                        0.
                    } else if self.reduced {
                        1.
                    } else {
                        ease(1. - get("chapel.dawn") as f32 / 120.)
                    };
                    let flush = 4. * s * (1. - s);
                    sky.zenith = mix(sky.zenith, [0.095, 0.365, 0.69], s);
                    sky.horizon = mix(
                        mix(sky.horizon, [1., 0.8, 0.51], s),
                        [1., 0.48, 0.14],
                        flush * 0.8,
                    );
                    env.ambient_linear = mix(env.ambient_linear, [0.46, 0.40, 0.32], s);
                    fog.color_linear = mix(fog.color_linear, [0.96, 0.72, 0.42], s);
                    fog.density *= 1. - 0.53 * s;
                }
                VALLEY => {
                    let s = ease(self.wave / 40.);
                    sky.zenith = mix(sky.zenith, [0.08, 0.29, 0.51], s);
                    sky.horizon = mix(sky.horizon, [0.83, 0.8, 0.71], s);
                    fog.color_linear = mix([0.39, 0.45, 0.54], [0.38, 0.55, 0.67], s);
                }
                HEART if get("heart.phase") >= 5 => {
                    sky.zenith = [0.05, 0.32, 0.41];
                    sky.horizon = [1., 0.62, 0.315];
                    env.ambient_linear = [0.363, 0.396, 0.315];
                    fog.color_linear = [0.46, 0.64, 0.514];
                    fog.density = 0.041;
                    fog.start_distance = 7.;
                }
                HEART if matches!(get("heart.phase"), 0..=4) => {
                    let phase = get("heart.phase");
                    let t = get("heart.ms") as f32 * 0.001;
                    if phase < 3 {
                        let pressure = if phase == 1 && !self.reduced {
                            ease((t - 3.) / 16.) * ease((23.9 - t) / 2.4)
                        } else {
                            0.
                        };
                        sky.zenith = mix([0.007, 0.011, 0.067], [0.065, 0.015, 0.19], pressure);
                        sky.horizon = mix([0.14, 0.086, 0.34], [0.98, 0.211, 0.083], pressure);
                        fog.color_linear =
                            mix([0.073, 0.048, 0.185], [0.39, 0.098, 0.192], pressure);
                        fog.start_distance = 20.;
                        fog.density = 0.025;
                    } else {
                        let union = if phase == 4 { 1. } else { ease((t - 51.) / 8.) };
                        sky.horizon = mix([0.21, 0.072, 0.43], [1., 0.51, 0.17], union);
                        fog.color_linear = mix([0.10, 0.056, 0.22], [0.60, 0.236, 0.125], union);
                        env.ambient_linear = mix(env.ambient_linear, [0.385, 0.311, 0.286], union);
                    }
                }
                FOREST => {
                    if get("forest.solved") == 1 {
                        let s = ease(1. - get("forest.root") as f32 / 100.);
                        fog.density *= 1. - 0.22 * s;
                        fog.color_linear = mix(fog.color_linear, [0.5, 0.63, 0.51], s);
                    }
                }
                _ => {}
            }
        }
        (sky, env)
    }

    pub fn append(&self, out: &mut Vec<ParticleSample>, eye: Vec3, vp: Mat4, seconds: f64) {
        let limit = (out.len() + if self.low { 190 } else { 380 }).min(MAX_PARTICLES);
        let mut f = Frame {
            out,
            eye,
            vp,
            t: if self.reduced { 0. } else { seconds as f32 },
            reduced: self.reduced,
            low: self.low,
            wave: self.wave,
            state: self.state,
            limit,
        };
        // Give gameplay effects priority on the hill and around Terra's bridge.
        if !matches!(self.id, HILL | RIDGE) {
            f.limit = (f.out.len() + if f.low { 66 } else { 144 }).min(limit);
            glades::append(self.id, &mut f);
            f.limit = limit;
        }
        match self.id {
            HILL => super::dawn::append(&mut f),
            VALLEY => super::grove::valley(&mut f, self.deer),
            FOREST => super::grove::forest(&mut f),
            RIDGE => super::highlands::append(&mut f),
            GEODE => super::geode::append(&mut f),
            HEART => match f.get("heart.phase") {
                0..=2 => ascent::append(&mut f),
                3 | 4 => duet::append(&mut f),
                _ => super::grove::spring(&mut f),
            },
            _ => {}
        }
        if matches!(self.id, HILL | RIDGE) {
            glades::append(self.id, &mut f);
        }
        f.out.truncate(limit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn magic_follows_the_pickup_and_the_return_of_time() {
        for (id, eye, flag, turn_off) in [
            (VALLEY, Vec3::new(0., 1.6, 6.), "chroma_unlocked", 1),
            (HEART, Vec3::new(401., 1.6, 9.), "heart.phase", 6),
        ] {
            let vp = Mat4::perspective_rh(1.18, 16. / 9., 0.05, 120.)
                * Mat4::look_at_rh(eye, eye - Vec3::Z, Vec3::Y);
            let mut state = BTreeMap::from([("heart.phase".into(), 5), ("heart.cut".into(), 310)]);
            let samples = |state: &BTreeMap<String, i32>, reduced, low| {
                let mut out = Vec::new();
                let mut frame = Frame {
                    out: &mut out,
                    eye,
                    vp,
                    t: 0.,
                    low,
                    reduced,
                    wave: 0.,
                    state,
                    limit: 380,
                };
                if id == VALLEY {
                    super::super::grove::pigment(&mut frame)
                } else {
                    super::super::grove::spring(&mut frame)
                }
                out.len()
            };
            let n = samples(&state, false, true);
            assert!(n > 0 && n < samples(&state, false, false));
            assert_eq!(samples(&state, true, false), 0);
            if id == HEART {
                state.insert("heart.cut".into(), 200);
                assert_eq!(samples(&state, false, false), 0);
                state.insert("heart.cut".into(), 310);
            }
            state.insert(flag.into(), turn_off);
            assert_eq!(samples(&state, false, false), 0);
        }
    }
    #[test]
    fn region_budgets_and_reduced_motion() {
        let state = BTreeMap::new();
        for (id, eye) in [
            (HILL, Vec3::new(0., 1.6, 12.)),
            (HEART, Vec3::new(0., 1.6, 6.)),
            (LAKE, Vec3::new(12., 1.6, 0.)),
            (CITY, Vec3::new(2.48, 2., 17.)),
            (GEODE, Vec3::new(2., 3., 23.)),
            (FOREST, Vec3::new(-7.8, 1.6, -32.)),
            (RIDGE, Vec3::new(0., 2., 10.)),
            (VALLEY, Vec3::new(0., 1.6, 10.)),
        ] {
            let vp = Mat4::perspective_rh(1.18, 16. / 9., 0.05, 120.)
                * Mat4::look_at_rh(eye, eye - Vec3::Z, Vec3::Y);
            for low in [false, true] {
                for reduced in [false, true] {
                    let region = Region {
                        id,
                        state: &state,
                        wave: 0.,
                        deer: None,
                        low,
                        reduced,
                    };
                    let samples = |t| {
                        let mut out = Vec::new();
                        region.append(&mut out, eye, vp, t);
                        assert!(!out.is_empty(), "{id}");
                        assert!(out.len() <= if low { 190 } else { 380 });
                        assert!(out.iter().all(|p| p.position.iter().all(|x| x.is_finite())
                            && (0.0..=1.).contains(&p.opacity)));
                        out.into_iter()
                            .map(|p| (p.position, p.opacity))
                            .collect::<Vec<_>>()
                    };
                    let a = samples(0.);
                    if reduced {
                        assert_eq!(a, samples(17.));
                    }
                }
            }
        }
    }
}
