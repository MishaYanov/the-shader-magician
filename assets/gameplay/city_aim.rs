//! Absolute paving target, relative to the mage. See native/src/city_pointer.rs.
use engine_script_sdk::Game;
pub fn aim(g: &Game<'_>) -> [i32; 2] {
    if !g.held("atlas_confirm") {
        return [0, -4000];
    }
    let keys = [
        "terra_up",
        "terra_down",
        "crouch",
        "skip_intro",
        "equip_chroma",
        "equip_terra",
        "equip_specula",
        "equip_textura",
        "equip_lumina",
        "equip_ignis",
    ];
    let mut code = 0;
    for (bit, key) in keys.iter().enumerate() {
        if g.held(key) {
            code |= 1 << bit;
        }
    }
    // The final column and row encode bearings beyond the paving grid.
    // Keep even the nearest legal workshop outside the 1.9 m snap radius.
    match (code & 31, code >> 5) {
        (31, z) => [17000, (z - 15) * 800],
        (z, 31) => [-17000, (z - 15) * 800],
        (x, z) => [(x - 15) * 1000, (z - 15) * 800],
    }
}
