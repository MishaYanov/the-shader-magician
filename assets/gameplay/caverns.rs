use crate::cavern_course::{DROP, HOURGLASS, WAKE};
// Fixed-step side-on chapter. The script owns collision, input and pursuit;
// the presentation rig can crossfade freely without changing a landing.
use crate::{
    cavern_motion::Motion,
    movement_audio::{self, Surface},
};
use engine_script_sdk::Game;
const CAMERA: &str = "934d0b4f-a75a-54af-89f9-27f41183e2da";
const PARK: [f32; 3] = [0., -120., 0.];
fn set(g: &mut Game<'_>, k: &str, v: i32) {
    if g.get(k) != v {
        g.set(k, v)
    }
}
fn pos(g: &mut Game<'_>, k: &str, v: [f32; 3]) {
    if g.local_position(k) != Some(v) {
        g.position(k, v)
    }
}
fn val(g: &Game<'_>, key: &str) -> f32 {
    g.get(key) as f32 * 0.001
}
fn put(g: &mut Game<'_>, key: &str, v: f32) {
    set(g, key, (v * 1000.).round() as i32)
}
fn read(g: &Game<'_>) -> Motion {
    Motion {
        x: val(g, "cav.x"),
        y: val(g, "cav.y"),
        vx: val(g, "cav.vx"),
        vy: val(g, "cav.vy"),
        hover: val(g, "cav.lift"),
        grace: val(g, "cav.grace"),
        buffer: val(g, "cav.buffer"),
        grounded: g.get("cav.ground") == 1,
        gate: g.get("cav.gate"),
        velora: g.get("velora.unlocked") == 1,
        hovering: g.get("cav.hover") == 1,
        ducking: g.get("cav.duck") == 1,
        solved: g.get("caverns.solved") == 1,
        phase: g.get("cav.phase") as u8,
        threat: g.get("cav.threat") as u8,
        giant: val(g, "cav.giant"),
        climber: val(g, "cav.climb"),
        tunneler: val(g, "cav.breach"),
        strike: val(g, "cav.strike"),
    }
}
fn write(g: &mut Game<'_>, m: &Motion) {
    for (k, v) in [
        ("cav.x", m.x),
        ("cav.y", m.y),
        ("cav.vx", m.vx),
        ("cav.vy", m.vy),
        ("cav.lift", m.hover),
        ("cav.grace", m.grace),
        ("cav.buffer", m.buffer),
        ("cav.giant", m.giant),
        ("cav.climb", m.climber),
        ("cav.breach", m.tunneler),
        ("cav.strike", m.strike),
    ] {
        put(g, k, v)
    }
    for (k, v) in [
        ("cav.phase", m.phase as i32),
        ("cav.threat", m.threat as i32),
        ("cav.ground", m.grounded as i32),
        ("cav.gate", m.gate),
        ("cav.hover", m.hovering as i32),
        ("cav.duck", m.ducking as i32),
        ("velora.unlocked", m.velora as i32),
        ("caverns.solved", m.solved as i32),
    ] {
        set(g, k, v)
    }
}
fn ease(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn stage(g: &mut Game<'_>, m: &Motion, snap: bool) {
    let x = m.x;
    let t = g.get("cav.tick") as f32 * g.step_seconds();
    let reduced = g.held("reduce_motion");
    let bob = if reduced { 0. } else { 1. };
    pos(g, "cavern-hero", [x, m.y, 0.]);
    pos(g, "cavern-eye", [x - 0.5, m.y + 1.95, 1.85]);
    pos(g, "cavern-rim", [x + 0.3, m.y + 1.9, -1.2]);
    pos(
        g,
        "cavern-spark",
        if !m.velora {
            [3.8, 2., 1.]
        } else if m.hovering {
            [x, 0.32 + m.y, 0.6]
        } else {
            PARK
        },
    );
    pos(
        g,
        "cavern-stone",
        if m.velora {
            PARK
        } else {
            [3.8, 1.85 + 0.13 * bob * (t * 2.).sin(), 0.]
        },
    );
    pos(
        g,
        "cavern-sand",
        if g.get("caverns.hourglass") == 1 {
            PARK
        } else {
            [HOURGLASS, 1., 0.]
        },
    );
    // Lead changes over time, independent of the collision mode. Anticipate the
    // shelf before the drop and keep it in frame with the upper blue span.
    let dt = g.step_seconds();
    let target = if reduced {
        0.
    } else if m.phase != 0 {
        // Allow room for the rear silhouette while keeping the next landing visible.
        0.65 + 0.245 * m.vx
    } else {
        1. + 0.36 * m.vx
    };
    let smooth = |a: f32, b: f32, k: f32| {
        if snap {
            b
        } else {
            a + (b - a) * (1. - (-dt * k).exp())
        }
    };
    // Filter velocity before shifting the frame. The camera then eases in and
    // out even on a hard collision, a reversal or a sudden release of Shift.
    // Collision changes on the input edge. The crystalline faces follow
    // independently of the hovering pose, including during a jump.
    let polarity = smooth(val(g, "cav.polarity"), if m.hovering {1.} else {0.}, 24.);
    put(g, "cav.polarity", polarity);
    let aim = smooth(val(g, "cav.aim"), target, 13.);
    put(g, "cav.aim", aim);
    let lead = smooth(
        val(g, "cav.lead"),
        aim,
        if m.vx.abs() < 0.1 { 6. } else { 9. },
    );
    put(g, "cav.lead", lead);
    let drop = ease((x - (DROP - 8.)) / 8.);
    let base = 1.52 - 1.52 * drop - 2.52 * ease((x - (DROP + 8.)) / 7.);
    let relief = if x < (DROP - 8.) {
        (m.y + 0.6).min(0.) * 0.56
    } else {
        0.
    };
    let cy = smooth(val(g, "cav.cy"), base + relief, 6.);
    put(g, "cav.cy", cy);
    let fade = ease(g.get("cav.restore") as f32 / 90.);
    // Widen as the shelf comes into view. Keep the disappearing hunters
    // and the route they leave together, even when D is still held.
    let wide = ease((x - DROP) / 12.) * if m.solved { fade } else { bob };
    let follow_up = m.return_hook();
    let delay = m.strike;
    // Ease the lens out with the filtered lead. Preserve the fixed framing
    // before the first chase and during the full upper-to-lower shelf shot.
    let run = if m.phase > 0 {
        bob * ease((x - WAKE) / 7.) * (1. - drop)
    } else { 0. };
    let lens = 23. + 5. * wide + run * (2.45 * ease((lead - 1.4) / 1.1) - 1.55);
    // A single short impulse on impact, with a second beat for the hook.
    // Neither velocity nor floor contact participates in this displacement.
    let hit = |remaining: f32| {
        let age = (-remaining / 0.24).clamp(0., 1.);
        (age * 7.9).sin() * (1. - age) * (1. - age)
    };
    let kick = match m.threat {
        2 => -hit(delay),
        3 => hit(delay),
        _ => 0.,
    };
    // On the paired landing a full sprint would leave the returning claw
    // off the left edge. Ease the orthographic view back over the approach,
    // then recover the lead across the bridge before the next jump.
    // Distance keeps the camera still when the player stops at the gate.
    let hook_frame = if m.phase == 3 {
        3.7 * bob * ease((x - 225.) / 10.) * ease((243. - x) / 8.)
    } else { 0. };
    pos(g, CAMERA, [x + lead - hook_frame - 5. * wide, cy + 1.91 + run * 0.13 * kick, lens]);
    pos(g, "walker", [x, m.y + 1., 0.]);
    pos(
        g,
        "cavern-drop",
        if m.solved { PARK } else { [DROP + 4., 0., 0.] },
    );
    for k in ["cavern-step", "cavern-arch", "cavern-tunnel"] {
        pos(
            g,
            k,
            if m.solved {
                [
                    DROP + 4.,
                    if k == "cavern-tunnel" {
                        2. * fade
                    } else {
                        -3. * fade
                    },
                    0.,
                ]
            } else {
                PARK
            },
        )
    }
    let release = -crate::cavern_motion::STRIKE_HOLD;
    // Let the tunneler sink below the floor during the claw windup.
    // Its retreat is cosmetic. All active cues now follow the claw.
    let breach_time = if follow_up {
        delay - crate::cavern_motion::HOOK_WARNING + release
    } else {
        delay
    };
    let weight = ease(1. - breach_time.max(release - breach_time) / 0.34);
    let behind = (x - 3.8).min(DROP + 8.);
    let dissolve = 1. - fade;
    // The giant cannot chase onto this shelf. Beyond the lip only the
    // rock silhouette advances, sliding into the emerging stair.
    let slide = ease((x - DROP) / 12.);
    let giant = m.giant + (DROP + 2. - m.giant) * slide;
    pos(
        g,
        "cavern-giant",
        if m.phase > 0 {
            [giant, -1.25 * slide, -0.85 * slide]
        } else if !m.solved && x > WAKE - 5. {
            // The guardian stirs behind the practice bridge before the
            // red seam. Backing off is safe until the seam is crossed.
            let rise = ease((x - (WAKE - 5.)) / 5.);
            [m.giant, -5.5 * (1. - rise), -2. * (1. - rise)]
        } else if fade > 0. {
            [DROP + 2. + 2.1 * dissolve, -1.25 - 3.4 * dissolve, -0.85]
        } else {
            PARK
        },
    );
    let hook = ease(1. - delay.max(release - delay) / 0.29);
    // Enter from above on the first mark. Pull the talons up a beat before
    // every plunge, then let the silhouette clear the floor after contact.
    let entrance = if m.threat == 2 && m.climber < 104. {
        6.7 * ease((delay - 0.89) / 0.43)
    } else { 0. };
    let windup = if follow_up {
        ease((crate::cavern_motion::HOOK_WARNING - delay) / 0.18)
    } else { 1. };
    let recoil = windup * ease((0.65 - delay) / 0.3) * ease(delay / 0.33);
    let recovery = if follow_up {
        ease((-delay - 0.18) / 0.25)
    } else {
        ease((-delay - 0.29) / 0.34)
    };
    let marked = m.threat == 2;
    let cx = if marked {
        m.climber + (behind - m.climber) * recovery
    } else { behind };
    let follow = smooth(val(g, "cav.cx"), cx, if marked { 13. } else { 3.8 });
    let cx = follow + (cx - follow) * if marked { hook } else { 0. };
    put(g, "cav.cx", cx);
    pos(
        g,
        "cavern-climber",
        if m.phase >= 2 {
            [
                cx,
                4.2 + 0.21 * bob * (3. * t).sin() + entrance
                    + if marked { bob * 0.84 * recoil } else { 0. }
                    - if marked {
                        0.65 * windup * ease((1.05 - delay) / 0.46) * ease((delay + 0.6) / 0.3)
                            * (1. - recovery) + 2.5 * hook
                    } else {
                        0.
                    },
                -slide,
            ]
        } else if fade > 0. {
            [DROP + 8. + 3. * dissolve, 4.2 - 5.1 * dissolve, -1. - dissolve]
        } else {
            PARK
        },
    );
    let breach = m.threat == 3;
    // The tunneler used to teleport from follow to its footprint and
    // back. Dive below the basalt first, then break through behind the
    // playable lane. The glowing teeth remain low enough to jump over.
    let tail = (x - 2.9).min(DROP + 9.);
    let dive = if breach || follow_up {
        ease((0.95 - breach_time) / 0.44) * ease((breach_time + 0.65) / 0.38)
    } else { 0. };
    let wx = tail + (m.tunneler - tail) * dive;
    let swim = -2.24 - 2.37 * slide + 0.27 * bob * (t * 4.).sin();
    let emerge = if breach && m.tunneler < 194. {
        3.6 * ease((m.strike - 0.59) / 0.36)
    } else { 0. };
    pos(
        g,
        "cavern-worm",
        if m.phase >= 3 {
            [
                wx,
                swim + (-3.12 - swim + 2.80 * weight) * dive - emerge,
                -1.72 * slide - 1.45 * dive,
            ]
        } else if fade > 0. {
            [DROP + 9. + 8. * dissolve, -4.61 + 1.58 * dissolve, -1.72 - 2.4 * dissolve]
        } else {
            PARK
        },
    );
    let point = if breach { m.tunneler } else { m.climber };
    set(g, "cav.paired", follow_up as i32);
    put(g, "cav.hook", if marked {delay} else {0.});
    pos(
        g,
        "cavern-crack",
        if breach && delay >= release { [point, 0., 0.] } else { PARK },
    );
    pos(
        g,
        "cavern-mark",
        if m.threat != 0 && delay >= release {
            [point, 0.6, 1.]
        } else {
            PARK
        },
    );
    let prompt = if !m.velora && (x - 3.8).abs() <= 1.9 {
        1
    } else if (x - HOURGLASS).abs() < 1.45 && m.grounded && m.y >= 0. && g.get("caverns.hourglass") == 0 {
        2
    } else {
        0
    };
    set(g, "cav.offer", prompt);
}
pub fn init(g: &mut Game<'_>) -> Result<(), String> {
    g.position("walker", PARK);
    Ok(())
}
fn arrive(g: &mut Game<'_>) -> Result<(), String> {
    set(g, "caverns.visited", 1);
    for k in [
        "lake.active",
        "chapel.active",
        "mountain.active",
        "forest.active",
        "fps.pose",
        "fps.page",
        "chapter.end",
        "atlas.target",
        "cav.restore",
        "cav.chime",
        "cav.tick",
        "cav.lock",
        "audio.distance",
        "motor.stance",
    ] {
        set(g, k, 0)
    }
    for k in [
        "valley_solved",
        "chroma_unlocked",
        "forest.visited",
        "forest.solved",
        "textura_unlocked",
        "mountain.visited",
        "mountain.solved",
        "terra_unlocked",
        "chapel.visited",
        "chapel.solved",
        "lumina_unlocked",
        "caverns.active",
    ] {
        set(g, k, 1)
    }
    if g.get("player.hp") <= 0 {
        set(g, "player.hp", 100)
    }
    set(g, "player.mana", 100);
    let m = if g.get("caverns.solved") == 1 {
        if !crate::chapters::LAKE {
            set(g, "chapter.end", 1);
        }
        Motion::restored()
    } else {
        Motion {
            velora: g.get("velora.unlocked") == 1,
            ..Motion::default()
        }
    };
    write(g, &m);
    stage(g, &m, true);
    g.save();
    Ok(())
}
pub fn step(g: &mut Game<'_>) -> Result<(), String> {
    if g.local_position("walker").ok_or("Missing cavern anchor")?[1] < -100. {
        return arrive(g);
    }
    let mut m = read(g);
    let prev = m;
    let tick = g.get("cav.tick") + 1;
    set(g, "cav.tick", tick);
    if g.pressed("journal") {
        let opening = g.get("fps.pose") != 8;
        set(g, "fps.pose", if opening { 8 } else { 0 });
        if g.get("journey.complete") == 0 {
            set(g, "fps.page", 0);
        }
        set(g, "cav.lock", 1)
    }
    let reading = g.get("fps.pose") == 8;
    if reading && !g.pressed("journal") {
        let d = g.pressed("page_right") as i32 - g.pressed("page_left") as i32;
        let page = (g.get("fps.page") + d).rem_euclid(if g.get("journey.complete")==1 {6} else {4});
        set(g, "fps.page", page);
    } else if !g.pressed("journal") && (g.pressed("page_left")
        || g.pressed("page_right")
        || g.pressed("jump")
        || g.pressed("sprint")
        || g.pressed("crouch"))
    {
        set(g, "cav.lock", 0)
    }
    let locked = reading || g.get("cav.lock") == 1;
    if locked {
        // A jump tapped before opening the journal must not launch on landing.
        m.buffer = 0.;
    }
    let mut save = false;
    if !reading && g.pressed("interact") {
        match g.get("cav.offer") {
            1 => {
                m.velora = true;
                save = true;
            }
            2 => {
                set(g, "caverns.hourglass", 1);
                save = true;
            }
            _ => {}
        }
    }
    let axis = if locked {
        0.
    } else {
        (g.held("page_right") as i32 - g.held("page_left") as i32) as f32
    };
    let shift = if locked { m.hovering } else { g.held("sprint") };
    let died = m.step(
        g.step_seconds(),
        axis,
        shift,
        !locked && g.pressed("jump"),
        !locked && g.held("crouch"),
    );
    if died {
        let count = g.get("caverns.deaths") + 1;
        set(g, "caverns.deaths", count);
        for key in ["fps.pose", "fps.page", "cav.lock", "cav.tick", "cav.chime"] {
            set(g, key, 0)
        }
        set(g, "player.mana", 100)
    }
    // Keep the impact fixed to the exact landing even when the mage has
    // already travelled several metres by the time the wave reaches the rim.
    if !died && m.touched_down(&prev) {
        set(g, "cav.chime", tick);
        put(g, "cav.chimex", m.x);
        put(g, "cav.chimey", m.y);
    }
    let remaining = g.get("cav.restore");
    if remaining > 0 {
        set(g, "cav.restore", remaining - 1)
    }
    if m.solved && !prev.solved {
        set(g, "chapter.end", (!crate::chapters::LAKE) as i32);
        set(
            g,
            "cav.restore",
            if g.held("reduce_motion") { 0 } else { 90 },
        );
        save = true;
    }
    if !died {
        movement_audio::update(
            g,
            (m.x - prev.x).abs(),
            m.grounded && !m.hovering,
            !prev.grounded && m.grounded && !m.hovering,
            false,
            Surface::Stone,
        )
    }
    write(g, &m);
    stage(g, &m, died);
    // Revisited players arrive at DROP + 18, with room to turn back before the arch.
    if crate::chapters::LAKE && m.solved && !reading && m.x >= DROP + 23. {
        crate::inventory::commit(g);
        set(g, "caverns.active", 0);
        g.travel(crate::LAKE);
        return Ok(());
    }
    if save {
        g.save()
    }
    Ok(())
}
