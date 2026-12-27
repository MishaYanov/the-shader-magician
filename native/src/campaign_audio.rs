//! Read-only event projection. All clocks are committed 60 Hz ticks except the
//! runner's millisecond clocks. No counters are written into the 128-slot save.
#[allow(dead_code)]
#[path = "../../gameplay/areas/eternal-city/city_rules.rs"]
mod city;
#[allow(dead_code)]
#[path = "../../gameplay/areas/crystal-caverns/cavern_course.rs"]
mod course;

#[cfg(test)]
type Cue = (&'static str, f32);
type Emit<'a> = dyn FnMut(&'static str, f32) + 'a;

const ROCK_STEPS: [&str; 3] = [
    "audio-foot-rock-0",
    "audio-foot-rock-1",
    "audio-foot-rock-2",
];
const ROCK_STAFF: [&str; 3] = [
    "audio-staff-rock-0",
    "audio-staff-rock-1",
    "audio-staff-rock-2",
];

macro_rules! snapshot {
    ($($name:ident:$field:literal),* $(,)?) => {
        #[derive(Clone, Copy, Default)]
        pub(crate) struct Campaign { $( $name: i32, )* }
        impl Campaign {
            pub(crate) fn read(value:impl Fn(&str)->i32)->Self {
                Self { $($name:value($field),)* }
            }
        }
    };
}

snapshot! {
    time:"time_restored", hp:"player.hp", pose:"fps.pose", page:"fps.page",
    health:"inventory.health", mana:"inventory.mana", notice:"inventory.ticks",
    full:"inventory.near", reject:"hud.reject", ward_hit:"ward.absorbed",
    chroma:"chroma_unlocked", sample:"chroma.sample", stream:"stream.active",
    gate:"valley.gate", solved:"valley_solved", reveal:"forest.reveal",
    guard:"forest.defend", moving:"mountain.moving", settle:"terra.settle",
    heal:"lumina.cooldown", city_heal:"city.heal",
    bridge:"mountain.solved", bloom:"lumina.bloom", lost:"chapel.fade",
    relay_reject:"chapel.reject", shatter:"lake.echo", shield:"lake.mirror",
    cav_clock:"cav.tick", chase:"cav.phase", threat:"cav.threat",
    hover:"cav.hover", floor:"cav.ground", vy:"cav.vy", x:"cav.x", caught:"caverns.deaths",
    city_clock:"city.tick", city_x:"city.x", city_z:"city.z", cast:"city.cast",
    city_solved:"city.solved", city_jump:"city.jump", deflect:"city.flash",
    city_ward:"city.ward", city_failed:"city.deaths", city_jet:"city.burn",
    phase:"heart.phase", cut:"heart.cut", ms:"heart.ms", travel:"heart.travel",
    hop:"heart.hop", kills:"heart.kills", shot:"heart.shot", cast_echo:"heart.cast", slide:"heart.slide",
    jump:"heart.jump", upper:"heart.upper", beat:"heart.beat", done:"heart.done",
    success:"heart.success", miss:"heart.miss", stumble:"heart.stumble",
    mask:"ending.mask", painted:"painting.tick", pigment:"painting.rgb"
}

impl Campaign {
    pub(crate) fn events(&self, b: &Self, mut play: impl FnMut(&'static str, f32)) {
        if self.phase >= 4 {
            self.epilogue(b, &mut play);
            return;
        }
        if self.caught > b.caught || self.city_failed > b.city_failed {
            play("audio-ah-30014971", 0.8);
            if self.caught > b.caught {
                play("audio-local-28", 0.48);
            }
            return;
        }
        if self.hp < b.hp {
            play("audio-ah-30014971", 1.);
        }
        if self.pose != b.pose {
            match self.pose {
                3 | 4 if !matches!(b.pose, 3..=5) => play("audio-ah-30002843", 0.55),
                6 if b.pose == 5 => play("audio-local-52", 0.6),
                7 | 8 if !matches!(b.pose, 7..=10 | 13) => play("audio-ah-14619571", 0.58),
                9 | 0 if b.pose == 8 => play("audio-local-52", 0.7),
                _ => {}
            }
        }
        if self.page != b.page && matches!(self.pose, 8 | 10 | 13) && b.pose == 8 {
            play(
                if self.pose == 13 || self.pose == 8 && self.page < b.page {
                    "audio-ah-14619571-back"
                } else {
                    "audio-ah-14619571"
                },
                0.75,
            );
        }
        if self.notice > 0 {
            if self.mana > b.mana || self.health > b.health {
                play("audio-ah-14490258-pickup", 0.8);
            }
            if self.mana < b.mana || self.health < b.health {
                play("audio-ah-14648400", 0.9);
            }
        }
        if self.reject > b.reject || self.full >= 3 && self.full != b.full {
            play("audio-local-57", 0.4);
        }
        if self.chroma > b.chroma
            || self.solved > b.solved
            || self.bloom > b.bloom
            || self.heal > b.heal
            || (b.city_heal >= 50 && self.city_heal == 0 && self.hp > b.hp)
        {
            play("audio-local-22", 0.64);
        }
        if self.pose == 11 && (b.pose != 11 || self.sample != b.sample) {
            if self.sample != 0 {
                play("audio-ah-14642341", 0.9);
            } else if b.sample != 0 {
                play("audio-ah-14663489", 0.8);
            }
        }
        if self.stream > b.stream {
            play("audio-local-23", 0.72);
        }
        if self.gate > b.gate && b.solved != 0 {
            play("audio-local-58", 0.9);
        }
        let ward = |s: &Self| s.pose == 19 || s.guard != 0;
        if ward(self) && !ward(b) {
            play("audio-ah-14620520", 0.78);
        }
        if self.ward_hit > b.ward_hit {
            play("audio-local-42", 0.82);
        }
        if self.reveal & !b.reveal != 0 {
            play("audio-local-56", 0.45);
        }
        if self.moving > b.moving {
            play("audio-local-0", 0.4);
            play("audio-ah-14492124", 0.92);
        }
        if self.settle > b.settle {
            play("audio-local-52", 0.85);
            play("audio-local-57", 0.47);
        }
        if self.bridge > b.bridge && self.moving == 0 && self.settle > b.settle {
            play("audio-ah-14492124", 0.7);
        }
        if self.relay_reject > b.relay_reject || self.lost > b.lost {
            play("audio-local-37", 0.48);
        }
        if self.shield > b.shield || self.city_ward > b.city_ward {
            play("audio-ah-14490258", 0.58);
        }
        if self.shatter & b.shatter != b.shatter {
            play("audio-ah-29984852", 0.85);
        }
        if self.deflect > b.deflect {
            play("audio-ah-14490258-release", 0.9);
        }
        if self.cav_clock > 0 {
            self.caves(b, &mut play);
        }
        if self.city_clock > 0 && self.city_solved == 0 {
            self.grates(b, &mut play);
        }
        if self.city_jump > b.city_jump {
            play("audio-ah-30002843", 0.6);
        }
        if self.cast > b.cast && self.cast <= 25 {
            play(
                if self.cast > 16 {
                    "audio-local-52"
                } else {
                    "audio-local-23"
                },
                0.6,
            );
        }
        if self.phase == 1 {
            self.stairs(b, &mut play);
        } else if self.phase == 3 {
            self.duet(b, &mut play);
        } else if self.phase == 0 && b.phase == 3 {
            play("audio-ah-30014971", 0.8);
        }
    }

    fn caves(&self, b: &Self, play: &mut Emit<'_>) {
        if self.threat != b.threat {
            match self.threat {
                2 => play("audio-ah-14672735", 1.),
                3 => play("audio-ah-14513833", 1.),
                _ => {}
            }
        }
        if self.chase > 0 && (b.chase == 0 || self.cav_clock / 49 > b.cav_clock / 49) {
            play(
                "audio-ah-14564915",
                if self.threat == 0 { 0.72 } else { 0.28 },
            );
        }
        if self.hover > b.hover {
            play("audio-ah-14591755-glide", 0.55);
        }
        if self.floor < b.floor && self.hover == 0 {
            play("audio-ah-30002843", 0.45);
        }
        if b.x.abs_diff(self.x) > 2000 {
            return;
        }
        // A wrong stance drops through the span. Detect the actual fall, not
        // a jump over a crystal or a successful phase change through a wall.
        if b.floor == 1
            && self.floor == 0
            && self.vy <= 0
            && course::SPANS.iter().any(|&(a, z, purple)| {
                (a..z).contains(&(self.x as f32 * 0.001)) && purple != (self.hover == 1)
            })
        {
            play("audio-ah-29984852-break", 0.74);
        }
        if self.floor > b.floor
            && course::SPANS
                .iter()
                .any(|&(a, z, purple)| !purple && (a..z).contains(&(self.x as f32 * 0.001)))
        {
            play("audio-local-6", 0.32);
        }
        if self.x >= course::DROP as i32 * 1000 && b.x < course::DROP as i32 * 1000 {
            play("audio-local-16", 0.54);
        }
    }

    fn grates(&self, b: &Self, play: &mut Emit<'_>) {
        // Warn only the lane within earshot. Use the same authored offsets as
        // the collision test so the hiss never predicts a different grate.
        let p = [self.city_x as f32 * 0.001, self.city_z as f32 * 0.001];
        for (i, q) in city::GRATES.into_iter().enumerate() {
            let distance = city::dist(p, q);
            if distance > 9. {
                continue;
            }
            let gain = (1. - distance / 12.).clamp(0.24, 0.95);
            let warned = |s: &Self| city::jet(s.city_clock, i) == 1;
            let was_near = city::dist([b.city_x as f32 * 0.001, b.city_z as f32 * 0.001], q) <= 9.;
            if warned(self) && (!warned(b) || !was_near) {
                play("audio-ah-14507004", gain);
            }
            if self.city_jet & !b.city_jet & (1 << i) != 0 {
                play("audio-ah-14520844", gain);
            }
        }
    }

    fn stairs(&self, b: &Self, play: &mut Emit<'_>) {
        if self.shot > b.shot {
            play("audio-ah-14582001", 0.7);
        }
        if b.phase != 1 || self.ms < b.ms {
            return;
        }
        if self.kills & !b.kills != 0 {
            play("audio-local-22", 0.48);
        }
        // Both Echoes start together at the glass. One launch per row,
        // louder as the remaining distance to the mirror decreases.
        for (row, at, lanes, _) in crate::scene_rendering::ASCENT_ECHOES {
            let contact = (at * 1000.) as i32;
            let release = contact - 2000;
            if b.ms < release
                && (release..contact).contains(&self.ms)
                && lanes & !(self.kills >> (3 * row)) != 0
            {
                let distance = 69. - release as f32 * (0.064 / 24.);
                play("audio-local-21", 0.64 - 0.005 * distance);
            }
        }

        if self.hop > b.hop {
            play("audio-ah-30002843", 0.54);
        } else if b.hop > 0 && self.hop == 0 {
            play("audio-local-53", 0.52);
        } else if self.hop == 0 && self.stumble == 0 {
            // Rock transients peak 110 ms into each cut. Don't queue a
            // catch-up sequence after a dropped frame or a lateral leap.
            let step = |ms| crate::scene_rendering::heart::stride(ms + 110).floor() as usize;
            let n = step(self.ms);
            let fade = ((23600 - self.ms) as f32 / 950.).clamp(0., 1.);
            if n > step(b.ms) && fade > 0. {
                let gain = if self.shot > 0 { 0.23 } else { 0.43 };
                play(ROCK_STEPS[n % 3], fade * gain);
                if n % 4 == 0 && self.shot == 0 {
                    play(ROCK_STAFF[(n / 4) % 3], fade * 0.31);
                }
            }
        }
    }

    fn duet(&self, b: &Self, play: &mut Emit<'_>) {
        if b.phase == 2 {
            play("audio-local-36", 0.8);
        }
        if self.stumble > b.stumble {
            play("audio-ah-30014971", 0.76);
            return;
        }
        if self.miss > b.miss {
            play("audio-local-57", 0.78);
            return;
        }
        if self.beat > 0 && self.beat != b.beat {
            play("audio-transfer", 0.92);
        }
        // The successful cast has its own 350 ms flight and 750 ms recovery.
        // Extra clicks restart the hand pose, never the spell's contact.
        if self.done > b.done {
            play("audio-local-23", 0.92);
        } else if self.cast_echo > b.cast_echo && self.success == 0 {
            play("audio-local-23", 0.46);
        }
        if self.success <= 750 && (b.success > 750 || self.done > b.done) {
            match self.done {
                1 => {
                    // Break the binding.
                    play("audio-local-42", 0.95);
                    play("audio-ah-14663489", 0.72);
                }
                2 => {
                    // Seat Terra's prism and raise the bridge.
                    play("audio-local-52", 1.);
                    play("audio-local-36", 0.84);
                }
                3 => play("audio-lumina", 1.),
                4 => {
                    play("audio-local-42", 0.83);
                    play("audio-local-21", 1.);
                }
                5 => play("audio-ah-14582001", 1.),
                _ => {}
            }
        }
        if self.jump > b.jump {
            play("audio-ah-30002843", 0.85);
        } else if self.slide > b.slide {
            play("audio-ah-30002843", 0.65);
            play("audio-local-50", 0.95);
        } else if self.jump == 0 && b.jump > 0 {
            play("audio-local-53", 0.84);
        }
        if self.upper == 0 && b.upper > 0 {
            play("audio-local-52", 0.52);
        }
        if self.beat == 0 && self.success == 0 && self.stumble == 0 {
            self.duet_steps(b, play);
        }
    }

    fn duet_steps(&self, b: &Self, play: &mut Emit<'_>) {
        // Two contacts per 1.95 Hz run cycle, with the partner 0.34 cycles
        // ahead. The peak in these footstep cuts follows the onset by 110 ms.
        let step = |s: &Self, offset| ((s.travel + 110) * 39 + offset) / 10000;
        let near = step(self, 0);
        let far = step(self, 6800);
        if near > step(b, 0) && self.jump == 0 && b.jump == 0 && self.slide == 0 && b.slide == 0 {
            play(ROCK_STEPS[near as usize % 3], 0.34);
        }
        if far > step(b, 6800) && self.upper == 0 && b.upper == 0 {
            let road = [
                "audio-foot-road-0",
                "audio-foot-road-1",
                "audio-foot-road-2",
            ];
            play(road[far as usize % 3], 0.24);
        }
    }

    fn epilogue(&self, b: &Self, play: &mut Emit<'_>) {
        if self.time == 0 {
            return;
        }
        // Reunion (phase 4) is silent. Skipping never flushes queued sounds.
        match self.phase {
            5 => {
                let last = if b.phase == 5 { b.cut } else { -1 };
                for (at, key, gain) in [
                    (0, "audio-ah-14588441", 1.),
                    (30, "audio-ah-14639725", 0.84),
                    (62, "audio-ah-14685929", 0.65),
                    (86, "audio-local-56", 0.4),
                    (106, "audio-ah-14652757", 0.55),
                    (151, "audio-local-56", 0.53),
                    (247, "audio-ah-14584458", 0.8),
                    (288, "audio-ah-14633503", 0.58),
                    (345, "audio-ah-14509218", 0.52),
                ] {
                    if last < at && self.cut >= at {
                        play(key, gain);
                    }
                }
            }
            6 if b.phase == 6 && self.pigment != b.pigment && b.pigment != 0 => {
                play("audio-ah-14642341", 0.5)
            }
            7 => {
                if b.phase == 6 {
                    play("audio-ah-14663489", 0.62);
                }
                if self.mask & 1 == 0 {
                    for (at, key, gain) in [
                        (60, "audio-ah-14683903", 0.64),
                        (96, "audio-ah-14683903", 0.79),
                        (129, "audio-local-50", 0.44),
                        (408, "audio-ah-14683903", 0.30),
                        (439, "audio-ah-14683903", 0.21),
                    ] {
                        if b.painted < at && self.painted >= at {
                            play(key, gain);
                        }
                    }
                }
            }
            8 if b.phase == 7 => play("audio-ah-14619571", 0.42),
            _ => {}
        }
    }

    pub(crate) fn atmosphere(&self, scene: &str) -> Option<&'static str> {
        if self.time == 0 || (1..=5).contains(&self.phase) {
            return None;
        }
        Some(match scene {
            "646b333c-b1c7-5c5b-a6ea-c4e0c7519c12" | "94e5f738-3bba-4e53-97c4-9245c135e403" => {
                "audio-ah-14509218"
            }
            "35b6c41b-38cb-4889-90e8-6da264305faa" => "audio-ah-14591755",
            "86f09d8d-792b-4314-b152-23f6f044e679" => "audio-ah-14652757",
            "8e27ffaf-80b2-4246-9b8e-a5e20d66adcf" => "audio-local-47",
            "319ced26-f74a-4b3e-8f35-4aac7102797e" => "audio-ah-19899949",
            "fd94bb67-c207-4d27-ada0-7b66316288a4" => "audio-ah-14543328",
            "3bcc7424-6421-5eb4-b6b4-6a788c14f768" if self.phase >= 6 => "audio-ah-14633503",
            "3bcc7424-6421-5eb4-b6b4-6a788c14f768" => "audio-ah-14591755",
            _ => return None,
        })
    }
}

#[cfg(test)]
#[path = "campaign_audio_tests.rs"]
mod tests;
