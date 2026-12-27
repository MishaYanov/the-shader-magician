//! A short, bounded change of pace on confirmed magical contacts. Live play
//! only: portable replays already specify exactly how many steps to advance.
use runtime::scene_audio::SceneAudioOwner;

const DURATION: f32 = 4. / 60.;

#[derive(Clone, Copy, Default)]
struct Contact {
    hp: [i32; 3],
    stream: bool,
    guard: bool,
    bolts: [i32; 2],
    bull: i32,
    redirected: bool,
}

impl Contact {
    fn read(get: impl Fn(&str) -> i32) -> Self {
        Self {
            hp: [get("deer.hp"), get("horse.hp"), get("goat.hp")],
            stream: get("stream.hit") == 1,
            guard: get("ward.absorbed") > 0 && get("player.invuln") > 0,
            bolts: [get("lake.bolt"), get("city.bolt")],
            bull: get("city.bull"),
            redirected: get("city.redirect") == 1,
        }
    }
    fn landed(self, last: Self) -> bool {
        (self.guard && !last.guard)
            || (last.bull == 2 && last.redirected && self.bull == 3)
            || last
                .bolts
                .into_iter()
                .zip(self.bolts)
                .any(|(a, b)| a == 1 && b == 2)
            || (self.stream
                && [30, 40, 50]
                    .into_iter()
                    .enumerate()
                    .any(|(i, max)| fractured(last.hp[i], self.hp[i], max)))
    }
}

// One accent per broken layer. The other stream ticks still peel away mist.
pub(crate) fn fractured(previous: i32, hp: i32, max: i32) -> bool {
    previous > hp
        && hp > 0
        && [max * 2 / 3, max / 3]
            .into_iter()
            .any(|edge| previous > edge && hp <= edge)
}

#[derive(Default)]
pub(crate) struct Impact {
    owner: Option<SceneAudioOwner>,
    last: Contact,
    remaining: f32,
}

impl Impact {
    pub fn observe(
        &mut self,
        owner: &SceneAudioOwner,
        get: impl Fn(&str) -> i32,
        travelling: bool,
    ) {
        let next = Contact::read(get);
        if travelling || self.owner.as_ref() != Some(owner) {
            self.remaining = 0.;
            self.owner = (!travelling).then(|| owner.clone());
        } else if next.landed(self.last) && self.remaining <= 0. {
            self.remaining = DURATION;
        }
        self.last = next;
    }

    pub fn scale(&mut self, elapsed: f32, active: bool) -> f32 {
        if !active {
            self.remaining = 0.;
            return elapsed;
        }
        // Integrate a linear ramp from half speed to normal. A low frame
        // rate only slows the fraction of the frame inside this window.
        let start = self.remaining;
        let used = elapsed.clamp(0., start);
        self.remaining -= used;
        elapsed - used * (start + self.remaining) / (4. * DURATION)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_confirmed_contacts_and_thresholds_count() {
        for max in [30, 40, 50] {
            assert_eq!((1..=max).filter(|n| fractured(*n, *n - 1, max)).count(), 2);
            assert!(!fractured(max, 0, max));
        }
        let start = Contact {
            hp: [21, 0, 0],
            bolts: [1, 0],
            ..Default::default()
        };
        let damage = Contact {
            hp: [20, 0, 0],
            stream: true,
            ..start
        };
        assert!(damage.landed(start));
        assert!(!damage.landed(damage));
        assert!(
            !Contact {
                stream: false,
                ..damage
            }
            .landed(start)
        );
        assert!(
            Contact {
                bolts: [2, 0],
                ..start
            }
            .landed(start)
        );
        assert!(
            !Contact {
                bolts: [3, 0],
                ..start
            }
            .landed(start)
        );
        let guard = Contact {
            guard: true,
            ..start
        };
        assert!(guard.landed(start));
        assert!(!guard.landed(guard));
    }
    #[test]
    fn contact_never_stops_input_or_stacks_with_the_wheel() {
        for hz in [10, 30, 60, 120, 144] {
            let mut pulse = Impact {
                remaining: DURATION,
                ..Default::default()
            };
            let dt = 1. / hz as f32;
            let mut sum = 0.;
            for _ in 0..hz {
                let t = pulse.scale(dt, true);
                assert!((dt * 0.5..=dt).contains(&t));
                sum += t;
            }
            assert!((sum - (1. - DURATION * 0.25)).abs() < 0.00001);
        }
        let mut pulse = Impact {
            remaining: DURATION,
            ..Default::default()
        };
        assert_eq!(pulse.scale(0.01, false), 0.01);
        assert_eq!(pulse.scale(0.01, true), 0.01);
    }
}
