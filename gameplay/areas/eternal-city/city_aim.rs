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
    [((code & 31) - 15) * 1000, ((code >> 5) - 15) * 800]
}
