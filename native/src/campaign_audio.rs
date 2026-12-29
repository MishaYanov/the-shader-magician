//! Read-only event projection. All clocks are committed 60 Hz ticks except the
//! runner's millisecond clocks. No counters are written into the 128-slot save.
#[allow(dead_code)]
#[path = "../../gameplay/areas/eternal-city/city_rules.rs"]
mod city;
#[allow(dead_code)]
#[path = "../../gameplay/areas/mirror-lake/lake_route.rs"]
mod lake;
#[allow(dead_code)]
#[path = "../../gameplay/areas/heart-of-creation/duet_score.rs"]
mod duet;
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
    horse_dead:"horse.dead", memory:"forest.memory", call:"forest.call", relay:"lake.relay",
    imprint:"city.imprint", steps_left:"city.trace", copy_shot:"city.bolt", caught_bull:"city.snare",
    gate:"valley.gate", solved:"valley_solved", reveal:"forest.reveal",
    tracings:"forest.tracings", held:"forest.held", fit:"forest.fit", wrong:"forest.reject", oak:"forest.solved",
    guard:"forest.defend", moving:"mountain.moving", settle:"terra.settle",
    heal:"lumina.cooldown", city_heal:"city.heal",
    bridge:"mountain.solved", bloom:"lumina.bloom", lost:"chapel.fade",
    relay_reject:"chapel.reject", shatter:"lake.echo", shield:"lake.mirror",
    lake_intro:"lake.intro", bolt:"lake.bolt", shards:"lake.shards", broken:"lake.broken",
    cav_clock:"cav.tick", chase:"cav.phase", threat:"cav.threat",
    hover:"cav.hover", floor:"cav.ground", vy:"cav.vy", x:"cav.x", caught:"caverns.deaths",
    city_clock:"city.tick", bellows:"city.bellows", city_x:"city.x", city_z:"city.z", cast:"city.cast",
    city_solved:"city.solved", city_jump:"city.jump", deflect:"city.flash",
    city_ward:"city.ward", city_failed:"city.deaths", city_jet:"city.burn",
    rejected:"city.fail", change:"city.change", evicted:"city.evicted",
    bells:"lake.bells", lake_flash:"lake.flash", erased:"heart.erased", span:"heart.bridge",
    phase:"heart.phase", cut:"heart.cut", ms:"heart.ms", travel:"heart.travel",
    hop:"heart.hop", kills:"heart.kills", shot:"heart.shot", cast_echo:"heart.cast", slide:"heart.slide",
    jump:"heart.jump", upper:"heart.upper", beat:"heart.beat", done:"heart.done", invoke:"heart.invoke",
    success:"heart.success", miss:"heart.miss", stumble:"heart.stumble",
    approach:"heart.approach", raise:"heart.raise", final_page:"painting.page",
    gate_contact:"cav.gate", tell:"lake.wind", lock:"lake.lock",
    mask:"ending.mask", painted:"painting.tick", pigment:"painting.rgb"
}

impl Campaign {
    pub(crate) fn events(&self, b: &Self, mut play: impl FnMut(&'static str, f32)) {
        if self.phase >= 4 {
            if self.phase == 8 && b.phase == 8 && self.final_page != b.final_page {
                play("audio-ah-14619571", 0.68);
            }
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
            play("audio-resonance-arc", 0.84);
            play("audio-local-23", 0.42);
        }
        if (self.memory > 0 && b.memory <= 0) || (self.call > 0 && b.call <= 0) {
            play("audio-resonance-whistle", 0.55);
        }
        // Leave the end of the second whistle clear for the answer.
        if (self.horse_dead == 0 && self.memory > 0 && self.memory <= 105 && b.memory > 105)
            || (self.call > 0 && self.call <= 239 && b.call > 239)
        {
            play("audio-ah-14558218", if self.call > 0 { 0.47 } else { 0.21 });
        }
        if self.relay > b.relay || self.imprint > b.imprint {
            play("audio-resonance-glass", 0.52);
        }
        if self.imprint > 0 && b.imprint > 0 {
            if b.steps_left > 24 && self.steps_left <= 24 {
                play("audio-foot-pavement-1", 0.32);
            }
            if b.steps_left > 8 && self.steps_left <= 8 {
                play("audio-staff-rock-1", 0.28);
            }
        }
        if self.copy_shot == 1 && b.copy_shot == 0 {
            play("audio-resonance-rush", 0.44);
        }
        if self.caught_bull > b.caught_bull {
            play("audio-resonance-rush", 0.84);
            play("audio-ah-14507004", 0.67);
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
        if self.tracings & !b.tracings != 0 && self.oak == 0 {
            play("audio-local-58", 0.48);
        } else if self.reveal & !b.reveal != 0 {
            play("audio-local-56", 0.45);
        }
        // A branch can move from slot 3 to 1 without clearing the packed
        // timer. Compare its low five bits, not the packed socket number.
        if self.oak > b.oak {
            play("audio-local-58", 0.78);
            play("audio-local-36", 0.84);
            play("audio-local-56", 0.65);
        } else if self.wrong > b.wrong {
            play("audio-local-52", 0.65);
        } else if self.fit & 31 > b.fit & 31 {
            play("audio-local-58", 0.59);
        } else if self.held != 0 && self.held != b.held {
            play("audio-local-57", 0.45);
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
        self.reflections(b, &mut play);
        if self.deflect > b.deflect {
            play("audio-ah-14490258-release", 0.9);
        }
        if self.phase == 2 {
            if self.approach > 0 && b.approach <= 0 {
                play("audio-resonance-glass", 0.82);
            }
            if self.raise > 18 && self.raise > b.raise {
                play("audio-resonance-arc", 0.7);
            }
            if self.approach / 27 > b.approach / 27 {
                play(ROCK_STEPS[(self.approach / 27) as usize % 3], 0.57);
            }
        }
        // CityAudio owns the Ignis launch. Leave space for the iron sign
        // and the bull's call, which can follow it almost immediately.
        if self.shot > b.shot && self.phase == 1 {
            play("audio-resonance-arc", 0.75);
        }
        if self.gate_contact != 0 && b.gate_contact == 0 {
            play("audio-resonance-rush", 0.48);
        }
        if self.cav_clock > 0 {
            self.caves(b, &mut play);
        }
        self.stones(b, &mut play);
        if self.city_solved == 0 {
            // The rejection timer starts at cast. Its shutters answer on
            // impact, twelve ticks later. Never play on a clear or reset.
            if b.rejected > 108 && (1..=108).contains(&self.rejected) {
                play("audio-local-42", 0.52);
            } else if self.change > b.change && self.evicted > 0 {
                play("audio-local-58", 0.57);
            }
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

    // The actor is visible in the water before it steps out of the player's
    // rhythm. Its extra contact has water and a boot but no answering staff.
    fn extra_step(&self, b: &Self, play: &mut Emit<'_>) {
        if self.bells != 1 || self.lake_intro <= 0 || self.lake_intro >= b.lake_intro {
            return;
        }
        let before = lake::INTRO - b.lake_intro;
        let now = lake::INTRO - self.lake_intro;
        let crossed = |tick| before < tick && tick <= now;
        // Trigger the nearest sound only on a slow frame. E and reset drop
        // the clock to zero and never play the remainder of the cut.
        if crossed(388) {
            play("audio-ah-14620520", 0.42);
        } else if crossed(320) {
            play("audio-ah-14619571-back", 0.34);
        } else if crossed(260) {
            // Rush reaches its crest 0.67 seconds after onset.
            play("audio-resonance-rush", 0.34);
        } else if crossed(231) {
            play("audio-ah-14642341", 0.42);
        } else if crossed(223) {
            play("audio-ah-14584458", 0.94);
        } else if crossed(216) {
            play("audio-foot-rock-1", 0.92);
        } else {
            // Boots have 110 ms of lead-in. The longer lead-in on a staff
            // sample puts its tap a little behind the boot on the same tick.
            const CONCRETE: [&str; 3] = [
                "audio-foot-concrete-0",
                "audio-foot-concrete-1",
                "audio-foot-concrete-2",
            ];
            let steps = [20, 57, 93, 130, 166];
            if let Some(i) = steps.into_iter().rposition(crossed) {
                play(CONCRETE[i % 3], 0.88);
                play(ROCK_STAFF[(i + 2) % 3], if i % 2 == 0 { 0.84 } else { 0.46 });
            }
        }
    }

    fn reflections(&self, b: &Self, play: &mut Emit<'_>) {
        self.extra_step(b, play);
        // A handoff already has its own glass cue. Avoid doubling it when
        // the new sender starts a fresh windup in the same update.
        let gathering = self.tell > b.tell && self.tell > 40 && self.relay <= b.relay;
        if gathering || (self.lock > 0 && b.lock == 0) {
            play("audio-resonance-glass", 0.49);
        }
        if !matches!(self.bells, 1 | 2) || self.bells != b.bells {
            return;
        }
        if self.bolt != b.bolt {
            match self.bolt {
                1 => {
                    play("audio-local-23", 0.87);
                    play("audio-resonance-rush", 0.44);
                }
                // LakeAudio owns Specula's release. Add the impact at the
                // mirror and only send the whistling tail back on a direct hit.
                2 => {
                    play("audio-local-42", 0.61);
                    play("audio-local-21", 0.62);
                }
                3 => play("audio-local-42", 0.36),
                _ => {}
            }
        }
        // Changing spans replaces the whole mask. Only a loss on the same
        // span means a body broke, by stream or by returned projectile.
        if b.shatter & !self.shatter != 0 {
            play("audio-ah-29984852", 0.92);
        }
        if self.broken == 1 && b.broken == 1 && self.shards > 0 {
            if b.shards > 11 && self.shards <= 11 {
                play("audio-ah-14562559", 0.18);
            } else if b.shards > 35 && self.shards <= 35 {
                play("audio-ah-14642341", 0.44);
            } else if b.shards > 55 && self.shards <= 55 {
                play("audio-ah-14584458", 0.82);
            }
        }
    }

    fn stones(&self, b: &Self, play: &mut Emit<'_>) {
        // LakeAudio supplies the bell. Use the same seat times and slab
        // counts as collision. A page flash has no completed span.
        if !(1..=3).contains(&self.bells)
            || b.bells != self.bells
            || self.lake_flash >= b.lake_flash
        {
            return;
        }
        let count = lake::SPANS[(self.bells - 1) as usize].4;
        let before = lake::CHIME - b.lake_flash;
        let now = lake::CHIME - self.lake_flash;
        // If several stones arrived between frames, play the nearest
        // contact only. Let the bell ring over these receding knocks.
        for i in (0..count).rev() {
            let at = lake::seat_tick(i);
            if before < at && now >= at {
                let contact = if i == 0 {
                    "audio-local-53"
                } else {
                    "audio-local-52"
                };
                play(contact, 0.37 - 0.045 * i as f32);
                break;
            }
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
            let warned = |s: &Self| city::jet(s.city_clock, i, s.bellows) == 1;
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
        // No projectile or footsteps once both hands meet. The first
        // clock tick belongs to the tree after the silent reunion.
        if self.done == 3 {
            return;
        }
        if self.invoke > b.invoke && self.done < 2 {
            play(if self.done == 0 { "audio-local-52" } else { "audio-ah-14582001" }, 0.48);
        }
        if self.beat > 0 && self.beat != b.beat {
            play("audio-transfer", if self.beat == 3 { 0.33 } else { 0.63 });
        }
        if self.done > b.done {
            play("audio-local-23", 0.68);
        } else if self.cast_echo > b.cast_echo && self.success == 0 {
            play("audio-local-23", 0.27);
        }
        // Mutations occur on impact. Use them instead of replaying a
        // timer for every click, including on the retried approach.
        let struck = self.erased & !b.erased;
        let crossed = |at| b.ms < at && self.ms >= at;
        let knock = self.erased & duet::CLAMP == 0 && (crossed(15700) || crossed(16700));
        let through = self.erased & duet::FILM != 0 && crossed(36500);
        if struck & duet::FILM != 0 {
            play("audio-ah-14663489", 0.55);
        } else if struck & duet::CLAMP != 0 {
            play("audio-local-42", 0.74);
        } else if knock {
            play("audio-local-52", if self.ms < 16700 { 0.65 } else { 0.46 });
        }
        if self.span > b.span {
            match self.span {
                1 => play("audio-local-53", 0.64),
                2 => play("audio-local-36", 0.65),
                _ => {}
            }
        }
        if through {
            play("audio-ah-14582001", 0.67);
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
        // A stone footfall on the same frame can obscure what just moved.
        let contact = knock || struck != 0 || self.span > b.span || through;
        if !contact && self.beat == 0 && self.success == 0 && self.stumble == 0 && self.ms < 45000 {
            self.duet_steps(b, play);
        }
    }

    fn duet_steps(&self, b: &Self, play: &mut Emit<'_>) {
        // Two contacts per 1.95 Hz run cycle, with the partner 0.34 cycles
        // ahead. The peak in these footstep cuts follows the onset by 110 ms.
        let step = |s: &Self, offset| ((s.travel + 110) * 39 + offset) / 10000;
        let near = step(self, 0);
        let far = step(self, 6800);
        let planted = crate::scene_rendering::heart::score::brace(self.ms as f32 * 0.001) > 0.5;
        if !planted && near > step(b, 0) && self.jump == 0 && b.jump == 0 && self.slide == 0 && b.slide == 0 {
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
