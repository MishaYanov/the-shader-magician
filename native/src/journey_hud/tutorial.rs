use super::{GOLD, INK, ScreenCanvas, Vec2, WHITE, inventory::text};

// The level script selects a cue. Keep the reticle and the landing area clear.
pub(super) fn draw(c: &mut ScreenCanvas, cue: i32, s: f32) {
    let (keys, action): (&[&str], _) = match cue {
        1 => (&["W", "A", "S", "D"], "MOVE"),
        2 => (&["SPACE"], "JUMP"),
        3 => (&["C"], "CROUCH"),
        4 => (&["SHIFT"], "SPRINT"),
        5 => (&["Q"], "OPEN GRIMOIRE"),
        6 => (&["F"], "TAKE TEXTURA"),
        7 => (&["RMB", "F"], "PLACE BRANCH"),
        8 => (&["F"], "TAKE WHISTLE"),
        9 => (&["E"], "SKIP"),
        10 => (&["F"], "TAKE TERRA"),
        11 => (&["F"], "RESET CROSSING"),
        12 => (&["F"], "TAKE STONE EAR"),
        13 => (&["RMB"], "HOLD FOR ARMOR AND HIDDEN MARKS"),
        14 => (&["RMB"], "REVEAL CARVING"),
        16 => (&["E"], "HOLD FOR SPELL WHEEL"),
        17 => (&["RMB"], "HOLD TO REVEAL   Q TO COMPARE"),
        18 => (&["Q"], "COMPARE WITH THE ORIGINAL"),
        19 => (&["RMB", "F"], "TAKE BRANCH"),
        20 => (&["RMB", "F"], "REMOVE BRANCH"),
        21 => (&["RMB", "F"], "RETURN BRANCH"),
        22 => (&["RMB", "F"], "SWAP BRANCH"),
        23 => (&["F"], "TAKE LUMINA"),
        24 => (&["F"], "TAKE CHISEL"),
        25 => (&["RMB"], "SEND LIGHT"),
        26 => (&["E"], "EQUIP LUMINA"),
        27 => (&["Q"], "OPEN ATLAS TO RETURN"),
        28 => (&["F"], "TAKE SPECULA"),
        29 => (&["F"], "TAKE FISHING FLOAT"),
        30 => (&["E"], "EQUIP SPECULA"),
        31 => (&["RMB"], "HOLD TO REFLECT MOONLIGHT"),
        _ => return,
    };
    let width = |key: &str| 18. + 12. * key.len() as f32;
    let label = action.len() as f32 * 12.;
    let total = keys.iter().map(|key| width(key) + 4.).sum::<f32>() + label + 24.;
    let y = 600.;
    let mut x = 640. - total * s * 0.5;
    c.rect([x, y - 20. * s, total * s, 40. * s], INK);
    x += 5. * s;
    for key in keys {
        let w = width(key) * s;
        c.rect([x, y - 15. * s, w, 30. * s], GOLD);
        c.rect([x + 2. * s, y - 13. * s, w - 4. * s, 26. * s], INK);
        text(c, Vec2::new(x + w * 0.5, y), key, WHITE, s);
        x += w + 4. * s;
    }
    text(
        c,
        Vec2::new(x + (7. + label * 0.5) * s, y),
        action,
        WHITE,
        s,
    );
}
