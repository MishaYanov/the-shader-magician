use super::{Campaign, Cue};

fn cues(before: Campaign, after: Campaign) -> Vec<Cue> {
    let mut out = Vec::new();
    after.events(&before, |key, gain| out.push((key, gain)));
    out
}

#[test]
fn quiet_when_stationary_and_after_inputs_cancel() {
    let state = Campaign {
        pose: 19,
        guard: 1,
        page: 1,
        ..Default::default()
    };
    assert!(cues(state, state).is_empty());
    assert!(cues(state, Campaign::default()).is_empty());
}

#[test]
fn no_deer_in_lost_ending_and_no_replay_when_skipping() {
    for mask in 0..8 {
        let a = Campaign {
            time: 1,
            phase: 7,
            mask,
            painted: 58,
            ..Default::default()
        };
        let b = Campaign { painted: 62, ..a };
        assert_eq!(cues(a, b).len(), usize::from(mask & 1 == 0));
        assert!(cues(b, b).is_empty());
        assert_eq!(
            cues(b, Campaign { phase: 8, ..b }),
            [("audio-ah-14619571", 0.42)]
        );
    }
}

#[test]
fn tick_is_unique_and_ripple_survives_skipped_frames() {
    let blank = Campaign::default();
    let frozen = Campaign {
        phase: 4,
        cut: 177,
        time: 1,
        ..blank
    };
    let start = Campaign {
        phase: 5,
        cut: 1,
        ..frozen
    };
    assert_eq!(cues(frozen, start), [("audio-ah-14588441", 1.)]);
    assert!(cues(start, start).is_empty());
    let b = Campaign { cut: 241, ..start };
    assert_eq!(
        cues(b, Campaign { cut: 249, ..b })[0].0,
        "audio-ah-14584458"
    );
    assert!(
        cues(
            frozen,
            Campaign {
                phase: 6,
                cut: 0,
                ..frozen
            }
        )
        .is_empty()
    );
}

#[test]
fn potions_heard_only_on_successful_changes() {
    let a = Campaign {
        health: 1,
        ..Default::default()
    };
    let b = Campaign {
        health: 2,
        notice: 58,
        ..a
    };
    assert_eq!(cues(a, b)[0].0, "audio-ah-14490258-pickup");
    assert_eq!(
        cues(b, Campaign { notice: 59, ..a })[0].0,
        "audio-ah-14648400"
    );
    assert!(cues(b, a).is_empty());
}

#[test]
fn consecutive_chroma_hits_use_sample_edges_even_in_same_pose() {
    let empty = Campaign::default();
    let sample = Campaign {
        pose: 11,
        sample: 2,
        ..empty
    };
    let seal = Campaign {
        pose: 11,
        sample: 0,
        ..empty
    };
    assert_eq!(cues(empty, sample), [("audio-ah-14642341", 0.9)]);
    assert_eq!(cues(sample, seal), [("audio-ah-14663489", 0.8)]);
    assert!(cues(seal, seal).is_empty());
}

#[test]
fn warning_precedes_nearby_fire_and_distant_grates_stay_quiet() {
    let near = Campaign {
        city_x: -18900,
        city_z: -1000,
        city_clock: 203,
        ..Default::default()
    };
    let hiss = Campaign {
        city_clock: 204,
        ..near
    };
    let jet = Campaign {
        city_clock: 252,
        city_jet: 1,
        ..near
    };
    assert_eq!(cues(near, hiss)[0].0, "audio-ah-14507004");
    assert_eq!(cues(hiss, jet)[0].0, "audio-ah-14520844");
    assert!(cues(jet, jet).is_empty());
    assert!(cues(near, Campaign { city_x: 0, ..hiss }).is_empty());
}

#[test]
fn restoration_requires_time_not_color_and_excludes_reunion() {
    let village = "646b333c-b1c7-5c5b-a6ea-c4e0c7519c12";
    let color = Campaign::read(|k| i32::from(k == "valley_solved"));
    assert_eq!(color.atmosphere(village), None);
    let living = Campaign { time: 1, ..color };
    assert_eq!(living.atmosphere(village), Some("audio-ah-14509218"));
    for phase in 1..=5 {
        assert_eq!(Campaign { phase, ..living }.atmosphere(village), None);
    }
}

#[test]
fn crystal_fall_is_not_a_jump_and_ambushes_are_edges() {
    let a = Campaign {
        cav_clock: 100,
        x: 20000,
        floor: 1,
        ..Default::default()
    };
    let fall = Campaign {
        floor: 0,
        vy: -130,
        ..a
    };
    let jump = Campaign { vy: 4800, ..fall };
    assert!(
        cues(a, fall)
            .iter()
            .any(|s| s.0 == "audio-ah-29984852-break")
    );
    assert!(
        !cues(a, jump)
            .iter()
            .any(|s| s.0 == "audio-ah-29984852-break")
    );
    let claws = Campaign { threat: 2, ..a };
    assert_eq!(cues(a, claws), [("audio-ah-14672735", 1.)]);
    assert!(cues(claws, claws).is_empty());
    assert_eq!(
        cues(a, Campaign { threat: 3, ..a }),
        [("audio-ah-14513833", 1.)]
    );
}

#[test]
fn bridge_opens_as_last_terra_move_settles() {
    let before = Campaign {
        moving: 1,
        ..Default::default()
    };
    let after = Campaign {
        bridge: 1,
        settle: 24,
        ..Default::default()
    };
    assert!(cues(before, after).contains(&("audio-ah-14492124", 0.7)));
    assert!(cues(after, after).is_empty());
}

#[test]
fn heal_requires_completed_channel_or_cooldown_not_passive_regen() {
    let hurt = Campaign {
        hp: 65,
        ..Default::default()
    };
    let full = Campaign { hp: 95, ..hurt };
    assert!(cues(hurt, full).is_empty());
    assert_eq!(
        cues(hurt, Campaign { heal: 180, ..full }),
        [("audio-local-22", 0.64)]
    );
    assert_eq!(
        cues(
            Campaign {
                city_heal: 59,
                ..hurt
            },
            full
        ),
        [("audio-local-22", 0.64)]
    );
}

#[test]
fn duet_hits_follow_the_cast_even_when_the_render_skips_the_contact_frame() {
    for (done, impact) in [
        (1, "audio-local-42"),
        (2, "audio-local-52"),
        (3, "audio-lumina"),
        (4, "audio-local-21"),
        (5, "audio-ah-14582001"),
    ] {
        let approach = Campaign {
            phase: 3,
            done: done - 1,
            ..Default::default()
        };
        let open = Campaign {
            beat: done,
            ..approach
        };
        assert_eq!(cues(approach, open)[0].0, "audio-transfer");
        assert!(cues(open, open).is_empty());
        let cast = Campaign {
            done,
            success: 1100,
            cast_echo: 350,
            ..approach
        };
        assert_eq!(cues(open, cast)[0].0, "audio-local-23");
        // A second click refreshes heart.cast but cannot delay the impact.
        let near = Campaign {
            success: 767,
            cast_echo: 17,
            ..cast
        };
        let hit = Campaign {
            success: 720,
            cast_echo: 333,
            ..cast
        };
        assert!(cues(cast, near).is_empty());
        assert!(cues(near, hit).iter().any(|cue| cue.0 == impact));
        assert!(cues(approach, hit).iter().any(|cue| cue.0 == impact));
        assert!(cues(hit, hit).is_empty());
        assert!(
            cues(
                hit,
                Campaign {
                    success: 0,
                    cast_echo: 0,
                    ..hit
                }
            )
            .is_empty()
        );
    }
}

#[test]
fn missed_handoff_rearms_and_the_reunion_stays_silent() {
    let open = Campaign {
        phase: 3,
        beat: 6,
        done: 5,
        ..Default::default()
    };
    let retry = Campaign {
        beat: 0,
        miss: 6,
        ..open
    };
    assert_eq!(cues(open, retry).len(), 1);
    assert!(cues(retry, retry).is_empty());
    assert_eq!(cues(retry, open).len(), 1);
    let reach = Campaign {
        time: 1,
        phase: 4,
        done: 6,
        success: 1100,
        cast_echo: 350,
        ..Default::default()
    };
    assert!(cues(open, reach).is_empty());
}

#[test]
fn duet_footsteps_follow_travel_and_stop_during_jumps_slides_and_magic() {
    let stand = Campaign {
        phase: 3,
        ..Default::default()
    };
    let step = Campaign {
        travel: 256,
        ..stand
    };
    assert!(
        cues(stand, step)
            .iter()
            .any(|cue| cue.0.starts_with("audio-foot-"))
    );
    assert!(cues(step, Campaign { ms: 900, ..step }).is_empty());
    let jump = Campaign {
        jump: 900,
        upper: 1,
        ..stand
    };
    let slide = Campaign {
        slide: 900,
        upper: -1,
        ..stand
    };
    assert_ne!(cues(stand, jump), cues(stand, slide));
    assert!(cues(jump, step).iter().any(|cue| cue.0 == "audio-local-53"));
    for state in [jump, slide, Campaign { beat: 1, ..stand }] {
        assert!(
            cues(
                state,
                Campaign {
                    travel: 560,
                    ..state
                }
            )
            .is_empty()
        );
    }
}

#[test]
fn stairs_rotate_rock_contacts_and_quiet_before_the_glass() {
    let mut before = Campaign {
        phase: 1,
        ..Default::default()
    };
    let mut contacts = [0; 2];
    let mut steps = Vec::new();
    let mut staff = Vec::new();
    for ms in (16..24000).step_by(16) {
        let after = Campaign { ms, ..before };
        for (key, _) in cues(before, after) {
            if key.starts_with("audio-foot-") {
                assert!(ms < 23600);
                steps.push(key);
                contacts[usize::from(ms >= 12000)] += 1;
            } else if key.starts_with("audio-staff-") {
                staff.push(key);
            }
        }
        before = after;
    }
    assert!(contacts[1] > contacts[0] && contacts[0] > 30);
    assert!(steps.windows(2).all(|pair| pair[0] != pair[1]));
    assert!(super::ROCK_STEPS.iter().all(|key| steps.contains(key)));
    assert!(super::ROCK_STAFF.iter().all(|key| staff.contains(key)));
    assert!(staff.len() < steps.len() / 2);
    assert!(
        cues(
            before,
            Campaign {
                phase: 2,
                ..Default::default()
            }
        )
        .is_empty()
    );
}

#[test]
fn stair_hops_replace_contacts_and_landing_plays_once() {
    let foot = Campaign {
        phase: 1,
        ms: 190,
        ..Default::default()
    };
    let launch = Campaign {
        ms: 220,
        hop: 350,
        ..foot
    };
    let air = Campaign {
        ms: 550,
        hop: 20,
        ..launch
    };
    let land = Campaign { ms: 570, ..foot };
    assert_eq!(cues(foot, launch), [("audio-ah-30002843", 0.54)]);
    assert!(cues(launch, air).is_empty());
    assert_eq!(cues(air, land), [("audio-local-53", 0.52)]);
    assert!(cues(land, land).is_empty());
}

#[test]
fn stair_warnings_follow_the_seven_releases_and_only_hits_shimmer() {
    let mut gain = 0.;
    for ms in [1000, 7000, 9000, 14000, 16000, 18000, 20000] {
        let before = Campaign {
            phase: 1,
            ms: ms - 14,
            ..Default::default()
        };
        let after = Campaign {
            ms: ms + 11,
            ..before
        };
        let mut warnings = cues(before, after)
            .into_iter()
            .filter(|cue| cue.0 == "audio-local-21");
        let (_, next) = warnings.next().unwrap();
        assert!(next > gain && next < 0.65 && warnings.next().is_none());
        gain = next;
        assert!(cues(after, after).is_empty());
    }
    let foot = Campaign {
        phase: 1,
        ms: 1500,
        ..Default::default()
    };
    let miss = Campaign { shot: 300, ..foot };
    let hit = Campaign { kills: 2, ..miss };
    assert_eq!(cues(foot, miss), [("audio-ah-14582001", 0.7)]);
    assert_eq!(cues(miss, hit), [("audio-local-22", 0.48)]);
    assert!(cues(hit, hit).is_empty());
    assert!(cues(hit, foot).is_empty());
}
