//! Side-on, Y-up traversal. Crystal support switches on input, independently
//! of the visible hover pose. No inventory or persistent progress lives here.

use crate::cavern_course::{DROP, HURDLES, SPANS, WALLS};
// Triggers fall on stable ground. The climber reaches ahead, the tunneler tracks briefly before locking.
// standing still or reversing is dangerous, walking through is always possible.
const MARKS: [(f32, u8); 8] = [
    (99., 2),
    (133., 2),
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
            velora: false,
            hovering: false,
            ducking: false,
            solved: false,
            phase: 0,
            threat: 0,
            giant: 18.,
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
        self.vx = approach(self.vx, axis * speed, acceleration * h);
        let old = self.x;
        self.x = (old + self.vx * h).clamp(0., if self.velora { DROP + 26. } else { 5.6 });
        for (wall, purple) in WALLS {
            if self.hovering == purple {
                // A change inside the crystal lets the player finish exiting
                // either side, but cannot enter the solid face from outside.
                let lo = wall - 0.34;
                let hi = wall + 0.78;
                if old <= lo && self.x > lo {
                    self.x = lo;
                    self.vx = 0.;
                }
                if old >= hi && self.x < hi {
                    self.x = hi;
                    self.vx = 0.;
                }
            }
        }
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
            for x in HURDLES {
                let lo = x - 0.42;
                let hi = x + 0.42;
                if old <= lo && self.x > lo {
                    self.x = lo;
                }
                if old >= hi && self.x < hi {
                    self.x = hi;
                }
            }
        }
        if self.x == old {
            self.vx = 0.;
        }
        if self.grounded {
            self.grace = 0.1;
        }
        if self.buffer > 0. && self.grace > 0. && !self.ducking {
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
            if self.x < 26. {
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
                    self.climber = x + 1.15;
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
            if self.threat == 3 && self.strike > 0.5 {
                self.tunneler += (self.x - self.tunneler).clamp(-2. * h, 2. * h);
            }
            let target = if self.threat == 2 {
                self.climber
            } else {
                self.tunneler
            };
            if was > 0. && self.strike <= 0. && (self.x - target).abs() < 1.3 {
                return true;
            }
            if self.strike < -0.65 {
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
        self.giant = (self.giant + speed * h).max(self.x - gap).min(DROP - 3.);
        self.x - self.giant < 1.6
    }
}
