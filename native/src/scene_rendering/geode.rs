//! Readable side-view warnings and a short velocity-dependent Velora wake.
use super::ambience::Frame;
use glam::Vec3;
use std::f32::consts::TAU;

pub(super) fn append(f: &mut Frame<'_>) {
    let x = f.get("cav.x") as f32 * 0.001;
    let y = f.get("cav.y") as f32 * 0.001;
    let speed = f.get("cav.vx") as f32 * 0.001;
    let t = if f.reduced {
        0.
    } else {
        f.get("cav.tick") as f32 / 60.
    };
    let cyan = [0.08, 0.86, 1.];
    let danger = [1., 0.085, 0.23];
    if f.get("velora.unlocked") == 0 {
        f.glow(
            Vec3::new(3.8, 1.85 + 0.13 * (t * 2.).sin(), 0.48),
            2.55,
            cyan,
            0.46,
        );
    }
    let threat = f.get("cav.threat");
    if threat != 0 {
        let cx = f.get(if threat == 2 {
            "cav.climb"
        } else {
            "cav.breach"
        }) as f32
            * 0.001;
        let delay = f.get("cav.strike") as f32 * 0.001;
        let hot = 1. - (delay.abs() / 1.4).min(1.);
        for i in 0..30 {
            let a = TAU * i as f32 / 30.;
            f.mote(
                Vec3::new(cx + 1.3 * a.cos(), 0.13, 1.24 * a.sin()),
                0.075,
                danger,
                0.95,
            );
        }
        f.glow(Vec3::new(cx, 0.18, 1.4), 2.7, danger, 0.2 + 0.48 * hot);
        if !f.reduced {
            for i in 0..8 {
                let q = (i as f32 / 8. + t * 1.1).fract();
                let h = if threat == 2 { 3.4 * (1. - q) } else { q * 1.5 };
                f.mote(
                    Vec3::new(cx, h + 0.25, 1.),
                    0.09,
                    danger,
                    (TAU * q * 0.5).sin(),
                );
            }
        }
    }
    let lift = f.get("cav.lift") as f32 / 1000.;
    if lift > 0. {
        f.glow(Vec3::new(x, y + 0.12, 0.42), 1.48, cyan, 0.65 * lift);
        if !f.reduced {
            // Two continuous curls hug the wake without obscuring the next landing.
            let count = if f.low { 7 } else { 15 };
            for side in [-1., 1.] {
                for i in 0..count {
                    let q = i as f32 / count as f32;
                    let phase = t * 7. - q * 6.;
                    let p = Vec3::new(
                        x - speed * q * 0.29,
                        y + 0.24 + q * 0.32 + side * phase.sin() * 0.18,
                        0.46,
                    );
                    f.glow(
                        p,
                        0.36 * (1. - q * 0.63),
                        if side > 0. { cyan } else { [0.61, 0.33, 1.] },
                        0.78 * (1. - q) * lift,
                    );
                }
            }
        }
        if !f.reduced {
            for i in 0..if f.low { 12 } else { 26 } {
                let q = (t * 2.4 + i as f32 * 0.618).fract();
                let wave = (t * 7. + 10. * q + i as f32).sin();
                let p = Vec3::new(
                    x - speed * (0.035 + q * 0.23),
                    y + 0.13 + wave * (0.08 + q * 0.12),
                    0.29,
                );
                f.mote(p, 0.055 * (1. - q * 0.72), cyan, (1. - q) * lift);
            }
        }
    }
    let restore = f.get("cav.restore") as f32 / 90.;
    if restore > 0. && !f.reduced {
        for i in 0..64 {
            let a = i as f32 * 2.4;
            let q = (i as f32 * 0.618).fract();
            let p = Vec3::new(
                277. + q * 24.,
                -3.9 + (1. - restore) * 6. + a.sin(),
                0.7 + a.cos(),
            );
            f.glow(p, 0.48, cyan, restore * 0.65);
        }
    }
}
