//! The furnace order, street footprints and 60 Hz jet clocks.
pub type Point = [f32; 2];
pub const WORKS: [Point; 7] = [
    [0., 6.46],
    [-19., 3.48],
    [19., 3.48],
    [-19., -4.61],
    [19., -4.35],
    [0., -6.19],
    [9., -0.12],
];
pub const GRATES: [Point; 3] = [[-18.9, -1.], [19., 1.05], [19., -2.16]];
pub const ECHO: [Point; 2] = [[-24.6, -6.2], [25.23, 3.68]];
pub const COVER: [Point; 2] = [[-25.6, 1.08], [25.6, -1.08]];

pub const JUMP_TICKS: i32 = 46;
pub const REVEAL_RANGE: f32 = 8.;

#[repr(i32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Defense {
    Release = -1,
    Off = 0,
    Textura = 1,
    Lumina = 2,
    Specula = 3,
}

impl Defense {
    // A button held across a sprint or an open book needs a fresh press.
    pub fn held(previous: i32, ready: bool, held: bool, mirror: bool, light: bool) -> Self {
        if !held {
            Self::Off
        } else if !ready || previous == Self::Release as i32 {
            Self::Release
        } else if mirror {
            Self::Specula
        } else if light {
            Self::Lumina
        } else {
            Self::Textura
        }
    }

    pub fn allows_attack(self) -> bool {
        matches!(self, Self::Off | Self::Textura)
    }
}

#[derive(Default)]
pub struct Motion {
    pub velocity: Point,
    pub jump: i32,
    pub buffered: bool,
}

impl Motion {
    // The streets have no ledges. Six ticks before landing is 100 ms at 60 Hz.
    pub fn step(
        &mut self,
        mut p: Point,
        axis: [i32; 2],
        sprint: bool,
        pressed: bool,
        cover: i32,
        dt: f32,
    ) -> Point {
        self.jump = (self.jump - 1).max(0);
        if self.jump == 0 && (pressed || self.buffered) {
            self.jump = JUMP_TICKS;
            self.buffered = false;
        } else if pressed && self.jump <= 6 {
            self.buffered = true;
        }

        // Ground turns respond immediately. In flight, releasing Shift ends
        // the spell lock but preserves launch speed until braking or contact.
        let speed = if sprint { 7.8 } else { 4.8 };
        let [x, z] = axis.map(|v| v as f32);
        let direction = x.hypot(z);
        let [vx, vz] = self.velocity;
        let goal = if self.jump > 0 && direction == 0. {
            self.velocity
        } else {
            let speed = if self.jump > 0 && vx * x + vz * z > 0. {
                vx.hypot(vz).max(speed)
            } else {
                speed
            };
            let scale = speed / direction.max(1.);
            [x * scale, z * scale]
        };
        let delta = dist(self.velocity, goal);
        self.velocity = if (1..JUMP_TICKS).contains(&self.jump) && delta > 16. * dt {
            mix(self.velocity, goal, 16. * dt / delta)
        } else {
            goal
        };
        for i in 0..2 {
            let mut q = p;
            q[i] += self.velocity[i] * dt;
            if walkable(q, 0.32)
                && !COVER.iter().enumerate().any(|(j, c)| cover & (1 << j) != 0 && dist(q, *c) < 1.1)
            {
                p = q;
            } else {
                self.velocity[i] = 0.;
            }
        }
        p
    }
}

pub fn sources(id: i32) -> Option<&'static [i32]> {
    Some(match id {
        1 => &[],
        2 | 3 => &[1],
        4 => &[2],
        5 => &[2, 3],
        6 => &[4, 5],
        _ => return None,
    })
}

pub fn ignite(pair: &mut [i32; 2], id: i32) -> bool {
    let Some(required) = sources(id) else {
        return false;
    };
    if pair.contains(&id) {
        return true;
    }
    if !required.iter().all(|r| pair.contains(r)) {
        return false;
    }
    *pair = [pair[1], id];
    true
}
// Warning, flame or cool, and ticks until the next safety change. The
// contact test, sound, visual warning and Textura share this clock.
pub fn jet_clock(t: i32, i: usize) -> (i32, i32) {
    let phase = (t + [0, 51, 153][i]) % 204;
    match phase {
        0..=47 => (1, 48 - phase),
        48..=83 => (2, 84 - phase),
        _ => (0, 204 - phase + 48),
    }
}
pub fn jet(t: i32, i: usize) -> i32 {
    jet_clock(t, i).0
}
pub fn dist(a: Point, b: Point) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
pub fn mix(a: Point, b: Point, k: f32) -> Point {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k]
}
pub fn walkable(p: Point, r: f32) -> bool {
    let [x, z] = [p[0].abs(), p[1]];
    x < 27. - r
        && z > -14. + r
        && z < 18. - r
        && dist(p, [0.; 2]) > 3.17 + r
        && ![
            [0., 4.3, 7.6, 13.9],
            [15.4, 22.6, 5., 10.6],
            [14.7, 23., -12., -5.45],
            [0., 6.6, -14., -9.7],
            [7.65, 12.35, 5., 11.],
            [7.65, 12.35, -12., -5.2],
            [6.5, 10., 11.4, 15.2],
        ]
        .iter()
        .any(|[l, h, n, s]| x > *l - r && x < *h + r && z > *n - r && z < *s + r)
}
pub fn clear(a: Point, b: Point, r: f32) -> bool {
    let n = (dist(a, b) * 5.).ceil() as i32;
    (1..=n).all(|i| walkable(mix(a, b, i as f32 / n as f32), r))
}

pub const PATROL: [Point; 4] = [[-10., -4.], [10., -4.], [10., 4.], [-10., 4.]];
pub fn rejoin(b: Point) -> Option<usize> {
    (0..4)
        .filter(|&i| dist(b, PATROL[i]) > 0.05 && clear(b, PATROL[i], 0.55))
        .min_by(|&i, &j| dist(b, PATROL[i]).total_cmp(&dist(b, PATROL[j])))
}

fn segment_distance(p: Point, a: Point, b: Point) -> f32 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let u = ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / dist(a, b).powi(2).max(0.0001);
    dist(p, mix(a, b, u.clamp(0., 1.)))
}

// Check both side steps perpendicular to the incoming shot.
pub fn escape_lane(
    p: Point,
    src: Point,
    charge: Option<(Point, Point)>,
    cover: i32,
    t: i32,
) -> bool {
    let d = dist(p, src).max(0.01);
    [-1.6, 1.6].into_iter().any(|side| {
        let q = [
            p[0] + side * (p[1] - src[1]) / d,
            p[1] - side * (p[0] - src[0]) / d,
        ];
        clear(p, q, 0.32)
            && !charge.is_some_and(|(a, b)| segment_distance(q, a, b) < 1.18)
            && !COVER
                .iter()
                .enumerate()
                .any(|(i, &c)| cover & (1 << i) != 0 && segment_distance(c, p, q) < 1.1)
            && (1..=10).all(|n| {
                let s = mix(p, q, n as f32 / 10.);
                !GRATES.iter().enumerate().any(|(i, g)| {
                    jet(t + 2 * n, i) == 2
                        && (s[0] - g[0]).abs() < 1.97
                        && (s[1] - g[1]).abs() < 0.75
                })
            })
    })
}
