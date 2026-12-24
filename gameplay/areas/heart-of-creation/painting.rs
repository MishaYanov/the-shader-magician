//! Chroma's last cast. Reunion has already decided the animal outcome.
use engine_script_sdk::Game;

fn pigment(index: usize, mix: bool) -> i32 {
    if mix {
        // Gold and blue, blue and red, red and gold.
        [0x19b256, 0xa12ae1, 0xff4709][index]
    } else {
        let [r, g, b, _] = crate::PALETTE[index].map(|v| (255. * v).round() as i32);
        (r << 16) | (g << 8) | b
    }
}

pub fn step(g: &mut Game<'_>) {
    let tick = g.get("painting.tick").saturating_add(1);
    match g.get("heart.phase") {
        6 => {
            let shift = g.pressed("page_right") as i32 - g.pressed("page_left") as i32;
            let index = (g.get("painting.index") + shift).rem_euclid(3);
            let mix = (shift == 0 && g.get("painting.mix") == 1) ^ g.pressed("defend");
            let aim = (g.get("painting.aim") + g.held("city_up") as i32
                - g.held("city_down") as i32)
                .clamp(-16, 55);
            let rgb = pigment(index as usize, mix);
            let cast = g.pressed("cast");
            if shift != 0 {
                g.set("painting.index", index);
            }
            if mix as i32 != g.get("painting.mix") {
                g.set("painting.mix", mix as i32);
            }
            if aim != g.get("painting.aim") {
                g.set("painting.aim", aim);
            }
            if g.get("painting.rgb") != rgb {
                g.set("painting.rgb", rgb);
            }
            if cast && aim.abs() <= 6 {
                g.set("flower.rgb", rgb);
                g.set("journey.complete", 1);
                g.set("heart.phase", 7);
                g.set("painting.tick", 0);
                g.save();
                return;
            }
            if cast || g.get("painting.miss") > 0 {
                g.set(
                    "painting.miss",
                    if cast { 24 } else { g.get("painting.miss") - 1 },
                );
            }
        }
        7 if tick >= 540 || g.pressed("skip_intro") => {
            g.set("heart.phase", 8);
            return;
        }
        7 => (),
        8 if g.pressed("interact") => {
            g.set("heart.phase", 9);
            return;
        }
        _ => return,
    }
    g.set("painting.tick", tick);
}
