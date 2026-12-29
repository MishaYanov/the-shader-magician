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

// Visit-local casting feedback. The cursor can still point at a valid
// workshop while the hand is unavailable.
pub const RELEASE_SHIFT: i32 = 1;
pub const CLICK_AGAIN: i32 = 2;
pub const OUT_OF_RANGE: i32 = 3;
pub const OBSTRUCTED: i32 = 4;
pub const CAST_RANGE: f32 = 15.;

// One endpoint for spell collision, the street marker and the HUD. The
// workshop snap precedes range checks, including a click just inside range.
pub fn cast_target(p: Point, offset: Point, ignis: bool) -> (Point, i32, i32) {
    let mut q = [p[0] + offset[0], p[1] + offset[1]];
    let mut id = 0;
    if ignis {
        if let Some(i) = WORKS.iter().position(|&w| dist(w, q) < 1.9) {
            id = i as i32 + 1;
            q = WORKS[i];
        }
    }
    let blocked = if dist(p, q) > CAST_RANGE {
        OUT_OF_RANGE
    } else if !clear(p, q, 0.) {
        OBSTRUCTED
    } else {
        0
    };
    (q, if blocked == 0 { id } else { 0 }, blocked)
}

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
pub fn jet_clock(t: i32, i: usize, bellows: i32) -> (i32, i32) {
    // The east valves lose pressure during a successful diversion. Look
    // ahead to the first live tick so even a mid-burst restart gets the
    // full warning. The west alley and the alternating rhythm never shift.
    if i > 0 && bellows > 0 {
        let (phase, left) = normal_jet(t + bellows, i);
        let until_fire = bellows + if phase == 2 { 0 } else { left };
        return (i32::from(until_fire <= 48), until_fire);
    }
    normal_jet(t, i)
}

fn normal_jet(t: i32, i: usize) -> (i32, i32) {
    let phase = (t + [0, 51, 153][i]) % 204;
    match phase {
        0..=47 => (1, 48 - phase),
        48..=83 => (2, 84 - phase),
        _ => (0, 204 - phase + 48),
    }
}
pub fn jet(t: i32, i: usize, bellows: i32) -> i32 {
    jet_clock(t, i, bellows).0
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
        // A box that spans the centre line has no inner wall at x=0.
        // Even zero-radius spells must hit it when aimed due north.
        .any(|[l, h, n, s]| (*l == 0. || x > *l - r) && x < *h + r && z > *n - r && z < *s + r)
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

// The bull can hear a cast behind stone, but cannot see or gore through it.
pub fn bull_lane(a: Point, b: Point, radius: f32, cover: i32) -> bool {
    clear(a, b, radius)
        && !COVER.iter().enumerate().any(|(i, &c)| {
            cover & (1 << i) != 0 && segment_distance(c, a, b) < 0.8 + radius
        })
}

pub fn bull_notice(b: Point, player: Point, cover: i32) -> bool {
    player[1] < 10. && dist(b, player) < 7. && bull_lane(b, player, 0.1, cover)
}

// A near miss only teaches a side if the bull saw the escape. Left and
// right are relative to the horns so the memory survives a turn.
pub fn observed_dodge(b: Point, dir: Point, p: Point, cover: i32, streak: i32) -> i32 {
    let across = dir[0] * (p[1] - b[1]) - dir[1] * (p[0] - b[0]);
    if across.abs() < 1.18 || !bull_notice(b, p, cover) {
        return 0;
    }
    let side = across.signum() as i32;
    if side == streak.signum() { 2 * side } else { side }
}

// Guess once, before the hooves start stamping. A habitual sidestep can
// be punished, but changing direction or ringing the sign still beats it.
pub fn intercept(b: Point, p: Point, velocity: Point, cover: i32, streak: i32) -> Point {
    let d = dist(b, p);
    if streak.abs() < 2 || d < 1.8 {
        return p;
    }
    let k = streak.signum() as f32 / d;
    let side = [(b[1] - p[1]) * k, (p[0] - b[0]) * k];
    let drift = side[0] * velocity[0] + side[1] * velocity[1];
    let lead = (0.95 + 0.2 * drift).clamp(0., 1.75);
    let q = [p[0] + side[0] * lead, p[1] + side[1] * lead];
    if q[1] < 10. && bull_lane(b, q, 0.65, cover) && bull_lane(p, q, 0.32, cover) {
        q
    } else {
        p
    }
}

pub fn bull_room(b: Point, goal: Point, cover: i32) -> bool {
    let first = mix(b, goal, (2.2 / dist(b, goal).max(0.001)).min(1.));
    bull_lane(b, first, 0.65, cover)
}

// The bull goes round cover before lowering its horns. At a wall the mage
// can stand 33 cm closer to the stone than the bull, so reserve only the
// final half metre for horn reach and still require an unobstructed sightline.
pub fn charge_lane(b: Point, goal: Point, cover: i32) -> bool {
    let d = dist(b, goal).max(0.001);
    let stop = mix(b, goal, (1. - 0.52 / d).max(0.));
    bull_lane(b, goal, 0.1, cover) && bull_lane(b, stop, 0.65, cover)
}

// Keep indices 0..4 for patrol. The other nodes sit on the shoulders of
// the fountain, the openings between workshops and both sides of Terra.
const CORNERS: [Point; 18] = [
    [-4.4, -4.1], [4.4, -4.1], [4.4, 4.1], [-4.4, 4.1],
    [-13.5, -4.2], [13.5, -4.2], [-13.5, 4.1], [13.5, 4.1],
    [-24., -4.2], [24., -4.2], [-24., 4.1], [24., 4.1],
    [-24., -0.65], [24., 0.65],
    [-5.6, 6.7], [5.6, 6.7], [-5.6, -8.6], [5.6, -8.6],
];
pub fn waypoint(i: usize) -> Point {
    if i < PATROL.len() { PATROL[i] } else { CORNERS[i - PATROL.len()] }
}

// Shortest path to a clear charge lane. A greedy single corner can strand
// the bull between a workshop and the fountain. Search only on a new sound,
// a reached corner or changed cover, never during a committed charge.
pub fn investigate(b: Point, heard: Point, cover: i32) -> Option<usize> {
    const N: usize = PATROL.len() + CORNERS.len();
    let mut cost = [f32::INFINITY; N];
    let mut via = [0; N];
    let mut visited = [false; N];
    for i in 0..N {
        let q = waypoint(i);
        let d = dist(b, q);
        if d > 0.045 && bull_lane(b, q, 0.65, cover) {
            cost[i] = d;
            via[i] = i;
        }
    }
    // Euclidean distance is a lower bound on the remaining street length.
    let score = |i: usize, d: f32| d + dist(waypoint(i), heard);
    while let Some(i) = (0..N)
        .filter(|&i| !visited[i] && cost[i].is_finite())
        .min_by(|&a, &c| score(a, cost[a]).total_cmp(&score(c, cost[c])))
    {
        let q = waypoint(i);
        if charge_lane(q, heard, cover) {
            return Some(via[i]);
        }
        visited[i] = true;
        for j in 0..N {
            if visited[j] { continue; }
            let next = cost[i] + dist(q, waypoint(j));
            if next < cost[j] && bull_lane(q, waypoint(j), 0.65, cover) {
                cost[j] = next;
                via[j] = via[i];
            }
        }
    }
    None
}

pub const AIM_LOCK: i32 = 18;
pub const IMPRINT_TICKS: i32 = 54;

// The arcade mirrors only what it sees. Raised Terra cover has the same
// cross section for acquiring the cast and for blocking the bolt.
pub fn echo_sight(side: usize, player: Point, cover: i32) -> bool {
    echo_sight_from(ECHO[side], side, player, cover)
}

pub fn echo_sight_from(source: Point, side: usize, player: Point, cover: i32) -> bool {
    dist(source, player) < 9. && clear(source, player, 0.)
        && (cover & (1 << side) == 0 || segment_distance(COVER[side], source, player) >= 1.25)
}

pub fn echo_line(source: Point, footprint: Point) -> Point {
    mix(source, footprint, 12. / dist(footprint, source).max(0.1))
}
pub const BELLOWS: i32 = 240;
pub const RECOVERY: i32 = 150;

// Only a committed diversion arriving at the empty bellows earns the
// longer crossing. A hit on intervening stone is still an ordinary miss.
pub fn rest_after_rush(redirected: bool, blocked: bool, bull: Point) -> i32 {
    if redirected && !blocked && dist(bull, WORKS[6]) < 0.01 {
        BELLOWS
    } else {
        RECOVERY
    }
}

// Check both side steps perpendicular to the incoming shot.
pub fn escape_lane(
    p: Point,
    src: Point,
    charge: Option<(Point, Point)>,
    cover: i32,
    t: i32,
    bellows: i32,
) -> bool {
    // The player can walk back through the non-solid copy. Do not fire
    // while the first step of the bolt could already touch the player.
    let d = dist(p, src);
    if d < 1.1 {
        return false;
    }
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
                    jet(t + 2 * n, i, bellows - 2 * n) == 2
                        && (s[0] - g[0]).abs() < 1.97
                        && (s[1] - g[1]).abs() < 0.75
                })
            })
    })
}
