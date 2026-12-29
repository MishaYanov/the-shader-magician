//! An incomplete carving can be read, but only the matching trail inks the book.
use super::{GOLD, INK, ScreenCanvas, Vec2, WHITE, atlas, inventory::text};

pub(super) fn guidance(guide: i32, get: impl Fn(&str) -> i32) -> &'static str {
    let seen = get("forest.tracings");
    match guide {
        -1 => "TURN BACK   FIRST MARK UNREAD",
        -2 => "TURN BACK   HORSE CROSSING UNREAD",
        -3 => "TURN BACK   LAST MARK UNREAD",
        2 | 4 if seen & 1 == 0 => "FIRST MARK MISSING   BACK TOWARD THE CABIN",
        2 | 4 if seen & 2 == 0 => "SECOND MARK MISSING   HORSE CROSSING",
        2 | 4 if seen & 4 == 0 => "LAST MARK MISSING   TWIN STONES",
        4 => "CIRCLE THE OAK TO THE BRANCH STANDS",
        2 => match get("forest.held") {
            1 => "CARRYING TRIANGLE",
            2 => "CARRYING CIRCLE",
            3 => "CARRYING DIAMOND",
            _ => "RESTORE THE CARVING",
        },
        // A committed charge takes priority over reading directions.
        _ if matches!(get("horse.ai.mode"), 4 | 5) => "",
        1 if get("forest.defend") == 1 => "AIM AT THE CARVING",
        5 if get("forest.defend") == 1 && get("forest.focus") < 0 => {
            "MARK READ   RELEASE RMB BETWEEN FORKS"
        }
        5 if seen == 0 && get("forest.consulted") == 0 => {
            "MATCH THE MISSING SHAPES TO A STONE   Q ORIGINAL"
        }
        5 => "MATCH THE MISSING SHAPES TO A STONE",
        6 => "RELEASE RMB   CAST AGAIN TO READ",
        _ => "",
    }
}

pub(super) fn imprint(c: &mut ScreenCanvas, scale: f32, get: impl Fn(&str) -> i32) {
    let imprint = get("forest.imprint");
    let fork = (imprint >> 7) as usize;
    if imprint <= 0 || fork >= 3 {
        return;
    }
    let seen = get("forest.tracings") & 7;
    let at = |x: f32, y: f32| Vec2::new(26. + x * scale, 86. + y * scale);
    c.rect([26., 86., 256. * scale, 104. * scale], INK);
    atlas::tracing(c, at(50., 52.), 67. * scale, fork);
    let label = format!("TRACING  {}/3", seen.count_ones());
    text(c, at(169., 35.), &label, WHITE, scale);
    for i in 0..3 {
        let p = at(104. + i as f32 * 45., 64.);
        let color = if seen & (1 << i) != 0 {
            GOLD
        } else {
            [0.19, 0.22, 0.25]
        };
        c.rect([p.x, p.y, 39. * scale, 5. * scale], color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_marks_are_named_by_their_empty_journal_slot() {
        for (seen, landmark) in [(6, "CABIN"), (5, "HORSE"), (3, "TWIN STONES")] {
            for side in [2, 4] {
                assert!(
                    guidance(side, |k| if k == "forest.tracings" { seen } else { 0 })
                        .contains(landmark)
                );
            }
        }
        assert!(guidance(4, |_| 7).starts_with("CIRCLE"));
        assert!(guidance(2, |_| 7).starts_with("RESTORE"));
        assert!(guidance(6, |_| 0).starts_with("RELEASE"));
        assert!(guidance(5, |_| 0).contains("Q ORIGINAL"));
        for key in ["forest.tracings", "forest.consulted"] {
            assert!(!guidance(5, |k| i32::from(k == key)).contains("Q ORIGINAL"));
        }
    }
}
