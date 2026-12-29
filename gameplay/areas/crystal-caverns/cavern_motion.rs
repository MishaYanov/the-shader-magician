//! Side-on, Y-up traversal. Crystal support switches on input, independently
//! of the visible hover pose. No inventory or persistent progress lives here.

use crate::cavern_course::{DROP, HURDLES, SPANS, WAKE, WALLS};
// Each ambush starts on basalt. Keep walking viable even at the last warning.
pub const STRIKE_HOLD: f32 = 0.14;
pub const BREACH_HEIGHT: f32 = 0.64;
// At the last shared landing the jaws release before the claw takes over.
// A walk from rest clears the fixed hook before the blue wall at x=229.
pub const HOOK_WARNING: f32 = 0.58;
pub const HOOK_X: f32 = 226.34;
pub fn paired(kind:u8, target:f32) -> bool {
    kind==3 && (225.9..227.2).contains(&target)
}
// The climber learns to cut across the runner instead of always
// striking in his wake. The fixed claw lands entirely on basalt.
const INTERCEPT_CUE: f32 = 148.;
const INTERCEPT: f32 = 150.3;
const MARKS: [(f32, u8); 9] = [
    (99., 2),
    (133., 2),
    (INTERCEPT_CUE, 2),
    (165., 2),
    (191., 3),
    (211., 2),
    (226., 3),
    (242., 2),
    (258., 3),
];
const LIFT: f32 = 0.08;
const SHELF: f32 = -3.9;

#[derive(Clone, Copy, Debug)]
pub struct Motion {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hover: f32,
    pub grace: f32,
    pub buffer: f32,
    pub grounded: bool,
    // Signed contact index. The sign remembers the entrance face even if
    // the player brakes or turns inside a permeable wall.
    pub gate: i32,
    pub velora: bool,
    pub hovering: bool,
    pub ducking: bool,
    pub solved: bool,
    pub phase: u8,
    pub threat: u8,
    pub giant: f32,
    pub climber: f32,
    pub tunneler: f32,
    pub strike: f32,
}
impl Default for Motion {
    fn default() -> Self {
        Self {
            x: 1.,
            y: 0.,
            vx: 0.,
            vy: 0.,
            hover: 0.,
            grace: 0.,
            buffer: 0.,
            grounded: true,
            gate: 0,
            velora: false,
            hovering: false,
            ducking: false,
            solved: false,
            phase: 0,
            threat: 0,
            giant: WAKE - 8.,
            climber: 99.,
            tunneler: 191.,
            strike: 0.,
        }
    }
}
fn approach(v: f32, goal: f32, amount: f32) -> f32 {
    v + (goal - v).clamp(-amount, amount)
}
impl Motion {
    pub fn return_hook(&self) -> bool {
        self.threat == 2 && (self.climber - HOOK_X).abs() < 0.001
    }
    pub fn restored() -> Self {
        Self {
            x: DROP + 18.,
            y: -4.,
            velora: true,
            solved: true,
            ..Self::default()
        }
    }
    /// Jump is an edge. Pass the retained Shift state while reading.
    /// Returns true on capture or a fatal fall, after resetting to the entrance.
    pub fn step(&mut self, dt: f32, axis: f32, shift: bool, jump: bool, duck: bool) -> bool {
        if jump {
            self.buffer = 0.1;
        }
        let mut left = dt.clamp(0., 0.25);
        while left > 0.000001 {
            let h = left.min(1. / 120.);
            let before = self.x;
            self.move_step(h, axis.clamp(-1., 1.), shift, duck);
            if self.y < -7. || self.chase(h, before) {
                *self = Self {
                    velora: self.velora,
                    solved: self.solved,
                    ..Self::default()
                };
                return true;
            }
            left -= h;
        }
        false
    }
    // The grounded test uses the result of the move, including any shift
    // or jump on this tick. Passing under a span never activates its face.
    pub fn touched_down(&self, previous: &Self) -> bool {
        if self.solved || !self.grounded {
            return false;
        }
        if !previous.grounded {
            return true;
        }
        if self.y < -0.08 {
            return false;
        }
        let entered = |a: f32, b: f32| {
            self.x > a && self.x < b && (previous.x <= a || previous.x >= b)
        };
        SPANS.iter().any(|&(a, b, purple)| self.hovering == purple && entered(a, b))
            || (!self.hovering && entered(DROP, DROP + 8.))
    }

    fn floor(&self, feet: f32) -> Option<f32> {
        if self.x > DROP {
            if self.solved {
                return Some(-((self.x - DROP) * 0.5).min(4.));
            }
            if self.x >= DROP + 12. || self.hovering {
                return Some(-4.);
            }
            return (self.x <= DROP + 8. && feet >= -0.08).then_some(0.);
        }
        for (a, b, purple) in SPANS {
            if self.x > a && self.x < b {
                if purple == self.hovering && feet >= -0.08 {
                    return Some(0.);
                }
                return ((self.x - (a + b) * 0.5).abs() <= 2.5).then_some(SHELF);
            }
        }
        Some(0.)
    }
    fn crystal_walls(&mut self, old: f32, h: f32) {
        let previous = self.gate;
        self.gate = 0;
        for (i, (wall, purple)) in WALLS.into_iter().enumerate() {
            // Baked teeth extend 1.196 m (stripes) or 1.113 m (diamonds).
            // Include the body radius on both sides, on the same millimetre
            // grid as the script state so a resting touch stays a touch.
            let lo = ((wall - 0.34) * 1000.).round() / 1000.;
            let hi = ((wall + if purple { 1.42 } else { 1.50 }) * 1000.).round() / 1000.;
            if (old <= lo && self.x < lo) || (old >= hi && self.x > hi) {
                continue;
            }
            let id = i as i32 + 1;
            let from_left = if old > lo && old < hi && previous.abs() == id {
                previous > 0
            } else {
                old < (lo + hi) * 0.5
            };
            if self.hovering == purple {
                // Catch a swept entry even during a fast leap. Switching back
                // inside closes this wall and eases the mage out the same way.
                let face = if from_left { lo } else { hi };
                self.x = approach(old.clamp(lo, hi), face, 6. * h);
                self.vx = 0.;
            }
            if (lo..=hi).contains(&self.x) {
                self.gate = if from_left { id } else { -id };
            }
            return;
        }
    }

    fn move_step(&mut self, h: f32, axis: f32, shift: bool, duck: bool) {
        let mut feet = self.y - self.hover * LIFT;
        self.ducking = duck && self.grounded;
        self.hovering = self.velora && shift && !self.ducking;
        let speed = if self.hovering {
            7.2
        } else if self.ducking {
            1.6
        } else {
            3.2
        };
        let acceleration = if !self.grounded {
            9.
        } else if axis == 0. {
            self.vx.abs().max(3.2) / 0.08
        } else if self.hovering {
            48.
        } else {
            32.
        };
        // Shift changes crystal support immediately. Only a brake or turn should
        // cut a leap short, even when Shift is released on the takeoff tick.
        let launching = self.buffer > 0. && (self.grounded || self.grace > 0.) && !self.ducking;
        let target = axis * speed;
        let coasting = (!self.grounded || launching)
            && target * self.vx >= 0.
            && target.abs() < self.vx.abs();
        if !coasting {
            self.vx = approach(self.vx, target, acceleration * h);
        }
        let old = self.x;
        self.x = (old + self.vx * h).clamp(0., if self.velora { DROP + 26. } else { 5.6 });
        self.crystal_walls(old, h);
        if feet < -0.08 {
            for (a, b, _) in SPANS {
                if old > a && old < b {
                    self.x = self.x.clamp(a + 0.001, b - 0.001);
                }
            }
            if !self.solved && old > DROP {
                self.x = self.x.max(DROP + 0.001);
            }
        }
        if !self.solved && old <= DROP + 8. && self.x > DROP + 8. && feet >= -0.08 && !self.hovering
        {
            self.x = DROP + 8.;
            self.vx = 0.;
        }
        // Contact stops the magician at the lip, leaving jump available.
        // Entering above a ridge never catches a heel on the way down.
        if feet < 0.49 {
            for (i, x) in HURDLES.into_iter().enumerate() {
                let lo = x - 0.42;
                let hi = x + 0.42;
                let id = (WALLS.len() + i + 1) as i32;
                if old <= lo && self.x >= lo {
                    self.x = lo;
                    self.vx = 0.;
                    self.gate = id;
                }
                if old >= hi && self.x <= hi {
                    self.x = hi;
                    self.vx = 0.;
                    self.gate = -id;
                }
            }
        }
        if self.x == old {
            self.vx = 0.;
        }
        if self.grounded {
            self.grace = 0.1;
        }
        // A bridge closing around the runner should lift him into view.
        // Release Shift under blue or hold it under violet. The same short
        // arc works midway down and on the basalt shelf. Never rescue a
        // fall past that shelf or reverse the intended final descent.
        let rebound = (SHELF - 0.06..-0.08).contains(&feet)
            && self.vy <= 0.
            && SPANS.iter().any(|&(a, b, purple)| {
                self.x > a && self.x < b && purple == self.hovering
            });
        if rebound && !launching {
            self.vy = (2. * 19.75 * (0.32 - feet)).sqrt();
            self.grounded = false;
            self.grace = 0.;
        }
        if launching {
            // A missed crossing has one lower recovery shelf. Its launch
            // clears the underside, then the selected support must catch us.
            self.vy = if (feet - SHELF).abs() < 0.06 && self.x < DROP {
                13.7
            } else {
                6.32
            };
            self.buffer = 0.;
            self.grace = 0.;
            self.grounded = false;
        }
        self.grace = (self.grace - h).max(0.);
        self.buffer = (self.buffer - h).max(0.);
        let floor = self.floor(feet);
        self.vy -= 19.75 * h;
        let next = feet + self.vy * h;
        if let Some(y) =
            floor.filter(|y| self.vy <= 0. && (next <= *y || (self.grounded && feet - *y < 0.075)))
        {
            self.grounded = true;
            self.vy = 0.;
            feet = y;
        } else {
            self.grounded = false;
            feet = next;
        }
        self.hover = approach(
            self.hover,
            if self.hovering && self.grounded {
                1.
            } else {
                0.
            },
            h / 0.12,
        );
        self.y = feet + self.hover * LIFT;
    }
    fn chase(&mut self, h: f32, before: f32) -> bool {
        if self.solved {
            return false;
        }
        if self.x >= DROP + 12. && self.grounded && self.y <= -3.8 {
            self.solved = true;
            self.phase = 0;
            self.threat = 0;
            self.strike = 0.;
            return false;
        }
        if self.phase == 0 {
            if self.x < WAKE {
                return false;
            }
            self.phase = 1;
            self.giant = self.x - 8.;
        }
        for (x, kind) in MARKS {
            if before <= x && self.x >= x && (before < x || self.phase < kind) && self.threat == 0 {
                self.phase = self.phase.max(kind);
                self.threat = kind;
                if kind == 2 {
                    self.climber = if x == INTERCEPT_CUE { INTERCEPT } else { x };
                } else {
                    self.tunneler = x;
                }
                self.strike = if self.phase == 2 {
                    1.32
                } else if kind == 2 {
                    1.05
                } else {
                    0.95
                };
            }
        }
        if self.threat != 0 {
            let was = self.strike;
            self.strike -= h;
            // The climber takes a quick sighting and commits to that footprint.
            // The slower underground hunter follows vibrations for longer.
            let overhead = self.threat == 2;
            let target = if overhead {
                let lock = if self.phase == 2 { 1.10 } else { 0.83 };
                if self.strike > lock && (self.climber - INTERCEPT).abs() > 0.001 {
                    let limit = match self.climber {
                        x if (132. ..134.).contains(&x) => 133.22,
                        x if (164. ..166.).contains(&x) => 164.14,
                        x if (210. ..212.).contains(&x) => 211.23,
                        x if (241. ..243.).contains(&x) => 242.0,
                        _ => f32::INFINITY,
                    };
                    self.climber = approach(self.climber, self.x, 5.2 * h).min(limit);
                }
                self.climber
            } else {
                if self.strike > 0.5 {
                    self.tunneler = approach(self.tunneler, self.x, 2. * h);
                    // Reversing during the listening window cannot cancel
                    // the paired warning or drag either edge onto the span.
                    if (225. ..227.2).contains(&self.tunneler) {
                        self.tunneler = self.tunneler.clamp(HOOK_X,226.94);
                    }
                    if (257. ..260.).contains(&self.tunneler) {
                        self.tunneler = self.tunneler.min(258.0);
                    }
                }
                self.tunneler
            };
            // The mouth stays open briefly, including on a reversal. A real
            // jump clears the lower teeth. Hovering barely lifts the boots.
            if was > -STRIKE_HOLD && self.strike <= 0.
                && before.min(self.x) < target + 1.3 && before.max(self.x) > target - 1.3
                && (overhead || self.y < BREACH_HEIGHT)
            {
                return true;
            }
            if paired(self.threat, self.tunneler) && self.strike < -STRIKE_HOLD {
                // Carry sub-step overshoot across the handoff. One active
                // threat owns collision, the world mark and the sound cue.
                self.threat = 2;
                self.climber = HOOK_X;
                self.strike += STRIKE_HOLD + HOOK_WARNING;
            }
            // Clear the return stroke before even a full-speed runner
            // reaches the next ambush at 242 m.
            let recovery = if self.return_hook() { 0.44 } else { 0.65 };
            if self.strike < -recovery {
                self.threat = 0;
                self.strike = 0.;
            }
        }
        // Pace by mandatory surface, not the held key. Keep the rear threat
        // off the mandatory drop and its landing.
        let sprint = SPANS
            .iter()
            .any(|&(a, b, hover)| hover && self.x > a && self.x < b);
        let speed = if sprint { 6.8 } else { 3.12 };
        let gap = match self.phase {
            1 => 6.9,
            2 => 6.6,
            _ => 6.3,
        };
        // Chase a lead with bounded strides. A clean sprint really banks
        // time for the next gate, and the eight metre wake gap is genuine.
        let close = ((self.x - self.giant - gap) * 1.85).clamp(0., 4.8);
        self.giant = (self.giant + (speed + close) * h).min(DROP - 3.);
        self.x - self.giant < 1.6
    }
}
