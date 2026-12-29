use super::*;
use glam::camera::rh::{proj::directx::perspective, view::look_at_mat4};

#[test]
fn scatter_belongs_to_the_last_visible_copy_even_when_the_arcade_is_far_away() {
    let mut ignition = Ignition::default();
    let mut state = Values::from([("city.tick".into(), 322)]);
    ignition.update(&state, 1., true);
    let foot = Vec3::new(1.85, 0., -0.44);
    ignition.remember([None, Some(foot)]);
    state.insert("city.echo".into(), 2);
    ignition.update(&state, 1.1, false);
    ignition.remember([None, None]);
    assert_eq!(ignition.scattered, Some((322, foot)));
    ignition.update(&state, 0., true);
    assert!(ignition.scattered.is_none());
}

#[test]
fn only_a_new_accepted_workshop_launches_a_trail() {
    let mut ignition = Ignition::default();
    let mut v = Values::from([("city.new".into(), 1)]);
    ignition.update(&v, 1., true);
    assert_eq!(ignition.struck, None);
    v.insert("city.new".into(), 3);
    ignition.update(&v, 2., false);
    assert_eq!(ignition.struck, Some(2.));
    v.insert("city.rejected".into(), 4);
    ignition.update(&v, 3., false);
    assert_eq!(ignition.struck, Some(2.));
    v.insert("city.solved".into(), 1);
    ignition.update(&v, 4., false);
    assert_eq!(ignition.struck, None);
}

#[test]
fn light_reaches_the_tower_before_the_sign_and_then_the_gate() {
    assert_eq!(strength(2., TOWER), 1.);
    assert_eq!(strength(2., SIGN), 0.);
    assert_eq!(strength(14., SIGN), 1.);
    assert_eq!(strength(14., Vec3::new(0., 1., 17.)), 0.);
    assert!(
        sites::LAMPS
            .iter()
            .all(|p| strength(40., (*p).into()) == 1.)
    );
    assert!(sites::FLUES.iter().all(|&(id, _)| (1..=5).contains(&id)));
}

#[test]
fn settled_city_stays_frozen_on_return_until_aeternum() {
    for low in [false, true] {
        let view = |t, reduced, complete, wave| {
            let state = Values::from([
                ("city.solved".into(), 1),
                ("journey.complete".into(), complete),
            ]);
            let eye = Vec3::new(0., 24., 2.);
            let vp = perspective(0.98, 16. / 9., 0.05, 120.)
                * look_at_mat4(eye, Vec3::new(0., 0., -4.), Vec3::Y);
            let mut out = Vec::new();
            let mut lights = Vec::new();
            let mut frame = Frame {
                out: &mut out,
                eye,
                vp,
                t,
                low,
                reduced,
                wave: 0.,
                state: &state,
                limit: if low { 158 } else { 360 },
            };
            Ignition::default().draw(&mut frame, wave, &mut lights);
            assert!(lights.len() <= 3);
            assert!(!out.is_empty());
            out.into_iter()
                .map(|p| (p.position, p.size, p.opacity))
                .collect::<Vec<_>>()
        };
        let wave = Some((0., TOWER));
        let settled = view(5., false, 0, wave);
        assert_ne!(view(0.85, false, 0, wave), settled);
        assert_eq!(view(0.85, true, 0, wave), settled);
        assert_eq!(view(7., false, 0, None), settled);
        assert_ne!(view(7., false, 1, None), settled);
        assert_eq!(view(7., true, 1, None), settled);
    }
}
