use super::{Campaign, Cue};

fn cues(before: Campaign, after: Campaign) -> Vec<Cue> {
    let mut out = Vec::new();
    after.events(&before, |key, gain| out.push((key, gain)));
    out
}

#[test]
fn calls_survive_skipped_ticks_and_cancel_without_an_answer() {
    let quiet = Campaign::default();
    let heard = Campaign { call: 300, ..quiet };
    let answer = Campaign { call: 232, ..quiet };
    let cooldown = Campaign { call: -360, ..quiet };
    assert_eq!(cues(quiet, heard), [("audio-resonance-whistle", 0.55)]);
    assert_eq!(cues(heard, answer), [("audio-ah-14558218", 0.47)]);
    assert!(cues(answer, answer).is_empty());
    assert!(cues(heard, cooldown).is_empty());
    assert!(cues(cooldown, quiet).is_empty());
    let marked = Campaign { imprint: 1, ..quiet };
    assert_eq!(cues(quiet, marked), [("audio-resonance-glass", 0.52)]);
    assert!(cues(marked, marked).is_empty());
}

#[test]
fn the_copy_taps_once_per_step_and_fires_only_on_release() {
    let start = Campaign { imprint: 1, steps_left: 36, ..Default::default() };
    let foot = Campaign { steps_left: 22, ..start };
    let staff = Campaign { steps_left: 6, ..start };
    let released = Campaign { copy_shot: 1, ..Default::default() };
    assert_eq!(cues(start, foot), [("audio-foot-pavement-1", 0.32)]);
    assert_eq!(cues(foot, staff), [("audio-staff-rock-1", 0.28)]);
    assert!(cues(foot, foot).is_empty());
    assert!(cues(foot, Campaign::default()).is_empty());
    assert_eq!(cues(staff, released), [("audio-resonance-rush", 0.44)]);
    assert!(cues(released, released).is_empty());
}

#[test]
fn oak_sockets_follow_attempts_and_play_once_on_solve() {
    let first = Campaign { fit: 2 * 32 + 9, ..Default::default() };
    let moved = Campaign { fit: 24, ..first };
    let solved = Campaign { oak: 1, fit: 0, ..first };
    assert_eq!(cues(first, moved), [("audio-local-58", 0.59)]);
    assert!(cues(moved, Campaign { fit: 23, ..moved }).is_empty());
    assert_eq!(cues(moved, Campaign { wrong: 96, ..moved }), [("audio-local-52", 0.65)]);
    assert_eq!(cues(moved, solved).len(), 3);
    assert!(cues(solved, solved).is_empty());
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
        (2, "audio-ah-14663489"),
    ] {
        let approach = Campaign {
            phase: 3,
            done: done - 1,
            erased: done - 1,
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
            erased: if done == 1 { 1 } else { 3 },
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
        beat: 3,
        done: 2,
        ..Default::default()
    };
    let retry = Campaign {
        beat: 0,
        miss: 3,
        ..open
    };
    assert_eq!(cues(open, retry).len(), 1);
    assert!(cues(retry, retry).is_empty());
    assert_eq!(cues(retry, open).len(), 1);
    let reach = Campaign {
        time: 1,
        phase: 4,
        done: 3,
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
    assert_eq!(cues(foot, miss), [("audio-resonance-arc", 0.75), ("audio-ah-14582001", 0.7)]);
    assert_eq!(cues(miss, hit), [("audio-local-22", 0.48)]);
    assert!(cues(hit, hit).is_empty());
    assert!(cues(hit, foot).is_empty());
}

#[test]
fn lake_double_takes_one_wet_step_and_never_finishes_a_skipped_cut() {
    let at = |ticks| Campaign {
        bells: 1,
        shatter: 1,
        lake_intro: super::lake::INTRO - ticks,
        ..Default::default()
    };
    let mut played = Vec::new();
    for tick in 1..=super::lake::INTRO {
        for (key, _) in cues(at(tick - 1), at(tick)) {
            played.push((tick, key));
        }
    }
    assert_eq!(played.len(), 16);
    assert_eq!(played.iter().filter(|(_, key)| key.starts_with("audio-staff-")).count(), 5);
    assert_eq!(played[10..13], [
        (216, "audio-foot-rock-1"),
        (223, "audio-ah-14584458"),
        (231, "audio-ah-14642341"),
    ]);
    assert_eq!(cues(at(221), at(226)), [("audio-ah-14584458", 0.94)]);
    assert!(cues(at(226), at(226)).is_empty());
    assert!(cues(at(119), at(super::lake::INTRO)).is_empty());
    assert!(cues(at(119), Campaign::default()).is_empty());
    assert!(cues(at(119), at(0)).is_empty());
    let warning = Campaign {
        tell: super::lake::WIND,
        ..at(super::lake::INTRO)
    };
    for before in [at(119), at(super::lake::INTRO - 1)] {
        assert_eq!(cues(before, warning), [("audio-resonance-glass", 0.49)]);
    }
    assert!(cues(warning, Campaign { tell: warning.tell - 1, ..warning }).is_empty());
}

#[test]
fn lake_counterplay_follows_the_projectile_not_the_mirror_button() {
    let watch = Campaign {
        bells: 1,
        shatter: 1,
        tell: 1,
        ..Default::default()
    };
    let in_air = Campaign { tell: 0, bolt: 1, ..watch };
    assert_eq!(cues(watch, in_air), [
        ("audio-local-23", 0.87), ("audio-resonance-rush", 0.44),
    ]);
    assert!(cues(in_air, in_air).is_empty());
    let reflected = Campaign { bolt: 2, ..in_air };
    let deflected = Campaign { bolt: 3, ..in_air };
    assert_eq!(cues(in_air, reflected), [
        ("audio-local-42", 0.61), ("audio-local-21", 0.62),
    ]);
    assert_eq!(cues(in_air, deflected), [("audio-local-42", 0.36)]);
    let fallen = Campaign { bells: 1, shards: super::lake::SHARDS, broken: 1, ..Default::default() };
    assert_eq!(cues(reflected, fallen), [("audio-ah-29984852", 0.92)]);
    let ripple = Campaign { shards: 53, ..fallen };
    let drop = Campaign { shards: 30, ..fallen };
    let tail = Campaign { shards: 9, ..fallen };
    assert_eq!(cues(fallen, ripple), [("audio-ah-14584458", 0.82)]);
    assert_eq!(cues(ripple, drop), [("audio-ah-14642341", 0.44)]);
    assert_eq!(cues(drop, tail), [("audio-ah-14562559", 0.18)]);
    assert!(cues(fallen, Campaign::default()).is_empty());
    assert!(cues(in_air, Campaign::default()).is_empty());
    let twins = Campaign { bells: 2, shatter: 6, ..Default::default() };
    assert!(cues(watch, twins).is_empty());
    let handoff = Campaign { tell: 60, relay: 60, ..twins };
    assert_eq!(cues(twins, handoff), [("audio-resonance-glass", 0.52)]);
}

#[test]
fn lake_contacts_track_the_stones_without_replaying_the_page_or_the_bell() {
    for (bells, steps) in [(0, 0), (1, 5), (2, 5), (3, 3)] {
        let start = Campaign {
            bells,
            lake_flash: if bells == 0 { 42 } else { 45 },
            ..Default::default()
        };
        let mut before = start;
        let mut contacts = vec![];
        for tick in 1..=45 {
            let after = Campaign {
                lake_flash: (start.lake_flash - tick).max(0),
                ..start
            };
            for (cue, gain) in cues(before, after) {
                assert!(cue.starts_with("audio-local-") && gain < 0.5);
                contacts.push(tick);
            }
            before = after;
        }
        assert_eq!(contacts, [14, 21, 28, 35, 42][..steps]);
        let forward = Campaign {
            lake_flash: 15,
            ..start
        };
        assert_eq!(cues(start, forward).len(), usize::from(bells != 0));
        assert!(cues(forward, start).is_empty());
        assert!(cues(start, Campaign::default()).is_empty());
    }
}

#[test]
fn city_shutter_and_failed_ignition_follow_the_strike() {
    let open = Campaign::default();
    let first = Campaign { change: 45, ..open };
    let swap = Campaign {
        evicted: 1,
        ..first
    };
    assert!(cues(open, first).is_empty());
    assert_eq!(cues(open, swap), [("audio-local-58", 0.57)]);
    assert!(cues(swap, swap).is_empty());
    assert!(
        cues(
            open,
            Campaign {
                city_solved: 1,
                ..swap
            }
        )
        .is_empty()
    );
    let cast = Campaign {
        rejected: 120,
        ..open
    };
    let strike = Campaign {
        rejected: 107,
        ..open
    };
    assert!(cues(open, cast).is_empty());
    assert_eq!(cues(cast, strike), [("audio-local-42", 0.52)]);
    assert!(cues(strike, open).is_empty());
    assert!(cues(cast, open).is_empty());
}

#[test]
fn jammed_prism_knocks_before_its_release_and_the_world_answers_once() {
    let mut before = Campaign {
        phase: 3,
        ms: 15500,
        ..Default::default()
    };
    for (ms, erased, span, cue) in [
        (15725, 0, 0, "audio-local-52"),
        (16725, 0, 0, "audio-local-52"),
        (17700, 1, 0, "audio-local-42"),
        (19002, 1, 1, "audio-local-53"),
        (21016, 1, 2, "audio-local-36"),
        (35020, 3, 2, "audio-ah-14663489"),
        (36514, 3, 2, "audio-ah-14582001"),
    ] {
        let now = Campaign {
            ms,
            erased,
            span,
            travel: before.travel + 300,
            ..before
        };
        let events = cues(before, now);
        assert_eq!(events.len(), 1, "at {ms}: {events:?}");
        assert_eq!(events[0].0, cue);
        assert!(cues(now, now).is_empty());
        before = now;
    }
    let retry = Campaign {
        ms: 32500,
        erased: 1,
        ..before
    };
    assert!(cues(before, retry).is_empty());
    assert!(cues(retry, Campaign { ms: 36515, ..retry }).is_empty());
}

#[test]
fn reaching_is_quiet_through_reunion_even_with_more_clicks() {
    let ready = Campaign {
        phase: 3,
        done: 2,
        beat: 3,
        ms: 46000,
        ..Default::default()
    };
    let reach = Campaign {
        done: 3,
        beat: 0,
        success: 1100,
        cast_echo: 350,
        ..ready
    };
    assert!(cues(ready, reach).is_empty());
    let done = Campaign {
        success: 0,
        cast_echo: 0,
        travel: 44400,
        ms: 47700,
        ..reach
    };
    assert!(cues(reach, done).is_empty());
    assert!(
        cues(
            done,
            Campaign {
                travel: 44600,
                cast_echo: 350,
                ..done
            }
        )
        .is_empty()
    );
}
