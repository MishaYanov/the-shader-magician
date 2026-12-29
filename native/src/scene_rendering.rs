pub(super) mod foliage;
mod chapel_polish;
mod choir;
mod magician;
mod forest_polish;
pub(super) mod forest_surface;
mod impact;
mod pollen;
mod ambience;
pub(crate) use ambience::ascent::ASCENT_ECHOES;
mod heart_backdrop;
mod dawn;
pub(crate) mod highlands;
mod grove;
mod geode;
pub(crate) mod lake;
pub(crate) mod null_fx;
mod city;
mod animal_motion;
pub(crate) mod heart;
pub(crate) mod cavern_actor;
mod motion;
pub(crate) mod immersion;

use super::*;
use renderer::ui::{ScreenOverlay, ScreenOverlayLayout};
use runtime::{
    particle_draw::ParticleDraw,
    scene::{RenderVisibility, WorldViewDetailSettings, WorldViewDetailState},
};

impl GameApp {
    pub(super) fn render(&mut self) -> Result<renderer::DrawStatus, String> {
        let result = self.render_frame();
        let outcome = match result {
            Ok(renderer::DrawStatus::Rendered) => Some(SceneLoadOutcome::Presented),
            Err(_) => Some(SceneLoadOutcome::Failed),
            _ => None,
        };
        if let Some(outcome) = outcome
            && let Some(timing) = self.scene_load_timing.take()
        {
            timing.finish(outcome);
        }
        if matches!(result, Ok(renderer::DrawStatus::Rendered))
            && let Some(transition) = &mut self.scene_transition
        {
            transition.waiting_frame_drawn = true;
        }
        result
    }

    fn render_frame(&mut self) -> Result<renderer::DrawStatus, String> {
        let _profile = renderer::profile_frame(None);
        let preparation = renderer::profile_scene_preparation();
        if let Some(camera) = self.editor.play_rig_camera() {
            self.camera = camera;
        }
        let dirty = !self.standalone_runtime && self.is_dirty();
        let replaying_playtest = self.replaying_playtest();
        let checkpoint_prompt = self.active_expedition().map(|_| {
            self.expedition.prompt(
                !self.editor.play_input_binds_key(Key::F5),
                !self.editor.play_input_binds_key(Key::F9),
            )
        });
        let Some(renderer) = self.renderer.as_mut() else {
            return Ok(renderer::DrawStatus::Suspended);
        };
        let Some([width, height]) = renderer.prepare()? else {
            return Ok(renderer::DrawStatus::Suspended);
        };
        let mut weather = self.editor.surface_weather();
        let expedition = self
            .editor
            .play_progress::<engine_gameplay_catalog::expedition::ExpeditionProgress>()
            .filter(|_| {
                self.editor.play_environment().is_none()
                    && self.editor.play_scene_id()
                        == self
                            .project
                            .as_ref()
                            .map(|project| &project.startup_scene_id)
            });
        if let Some(progress) = expedition {
            weather.rain_intensity = progress.environment().rain;
        }
        renderer.set_surface_weather(weather.elapsed_seconds, weather.rain_intensity);
        let game_rect = if self.standalone_runtime || self.editor.is_playing() {
            Some(
                GameContentRect::fit(width, height)
                    .ok_or("Game viewport extent is out of range")?,
            )
        } else {
            None
        };
        let content_extent = game_rect.map_or([width, height], GameContentRect::extent);
        let display = self.player_controls.display();
        self.authored_ui
            .set_text_scale(display.overlay_style().text_scale)?;
        if let Err(error) = Self::prepare_authored_ui(
            &mut self.authored_ui,
            &self.editor,
            renderer,
            self.asset_manager.as_mut(),
            game_rect,
            self.player_controls.is_open(),
        ) {
            self.authored_ui.report_error(error);
        }
        let scale = self
            .window
            .as_ref()
            .map_or(1.0, |window| window.scale_factor());
        let style = self
            .player_controls
            .caption_preview_style()
            .unwrap_or_else(|| display.overlay_style());
        let mut hud_rows = Vec::new();
        if self.standalone_runtime {
            let capacity = ScreenOverlay::capacity_with_style(content_extent, scale, style);
            if capacity.rows > 0 {
                hud_rows = self
                    .player_controls
                    .rows_with_feedback(
                        capacity.rows,
                        capacity.columns,
                        &self.feedback_audio,
                        &self.project_sound,
                    )
                    .unwrap_or_else(|| {
                        let mut rows = gameplay_hud_rows(self.editor.play_status().as_ref());
                        if let Some(prompt) = checkpoint_prompt.filter(|text| !text.is_empty()) {
                            rows.push(prompt);
                        }
                        if self.authored_ui.last_error().is_some() {
                            rows.insert(0, "Custom HUD could not load. See the Player log.".into());
                        }
                        if let Some(transition) = &self.scene_transition {
                            rows.retain(|row| !row.starts_with("Scene ") && row != "Paused");
                            rows.insert(
                                0,
                                format!(
                                    "Loading {}  /  F7: Cancel",
                                    transition.attempt.scene_id().as_str()
                                ),
                            );
                        } else if self.failed_scene_transition.is_some() {
                            rows.insert(0, "Could not load scene  /  F8: Retry".into());
                        }
                        if let Some(message) = &self.world_streaming_status {
                            rows.insert(0, message.clone());
                        }
                        rows.truncate(capacity.rows);
                        if display.cue_captions {
                            let required = usize::from(!rows.is_empty());
                            insert_captions(
                                &mut rows,
                                required,
                                capacity.rows,
                                self.feedback_captions.rows(Instant::now(), display),
                            );
                        }
                        if rows.len() < capacity.rows
                            && let Some(trace) = &self.play_trace
                        {
                            rows.push(if trace.is_full() {
                                "Playtrace full. Quit to save".into()
                            } else {
                                "Recording playtrace".into()
                            });
                        }
                        if rows.len() < capacity.rows && self.portable_playtest.is_some() {
                            use runtime::playtest_trace::PlaytestRecordingStatus;
                            let label = if replaying_playtest {
                                "Replaying playtest. Esc to cancel"
                            } else if self.editor.playtest_recording_status()
                                == PlaytestRecordingStatus::LimitReached
                            {
                                "Playtest full. Quit to save"
                            } else if self.editor.playtest_recording_status()
                                == PlaytestRecordingStatus::Interrupted
                            {
                                "Playtest recording interrupted"
                            } else {
                                "Recording playtest. Quit to save"
                            };
                            rows.push(label.into());
                        }
                        if !replaying_playtest && rows.len() < capacity.rows {
                            rows.push(if cfg!(windows) {
                                "Esc / Menu: Controls".into()
                            } else {
                                "Esc: Controls".into()
                            });
                        }
                        rows
                    });
            }
        }
        let aspect = game_rect.map_or(width as f32 / height as f32, GameContentRect::aspect);
        let exposure_key = {
            use std::hash::{Hash, Hasher};
            let mut hash = std::hash::DefaultHasher::new();
            self.editor.play_scene_id().hash(&mut hash);
            if let Some(status) = self.editor.play_status() {
                status.run_id.hash(&mut hash);
                status.scene_generation.hash(&mut hash);
            }
            hash.finish()
        };
        if let Some(id)=self.editor.play_scene_id()
            && let Some(progress)=self.editor.play_progress::<engine_gameplay_catalog::project_gameplay::Progress>() {
            if id.as_str() == forest_surface::FOREST {
                forest_polish::stage(&mut self.scene, progress.values(), weather.elapsed_seconds as f32,
                    self.journey_ui.settings.reduce_motion)?;
            }
            if progress.values().get("chapel.active") == Some(&1) {
                chapel_polish::stage(&mut self.scene, progress.values(), weather.elapsed_seconds as f32,
                    self.journey_ui.settings.reduce_motion)?;
            }
            self.immersion.update(&mut self.scene,id.as_str(),exposure_key,progress.values(),self.camera.position.into(),
                self.camera.forward().into(),weather.elapsed_seconds as f32,self.journey_ui.settings.reduce_motion);
        }
        if let Some(p) = self.editor.play_progress::<engine_gameplay_catalog::project_gameplay::Progress>() && p.values().get("heart.active")==Some(&1){
            heart::stage(&mut self.scene,&mut self.camera,p.values(),self.journey_ui.settings.reduce_motion)?;
        }
        if self.flow.title() && self.flow.flower.is_some() {
            self.camera.position=[402.,2.2,13.];
            self.camera.pitch=0.25;
            self.camera.yaw=-0.42;
        }
        let lake_reveal = self.editor.play_scene_id().is_some_and(|id| id.as_str() == lake::ID)
            && self.editor.play_progress::<engine_gameplay_catalog::project_gameplay::Progress>()
                .is_some_and(|p| lake::double::stage(&mut self.camera, p.values()));
        let mut view_projection = self.camera.view_projection(aspect)?;
        if let Some(p) = self.editor.play_progress::<engine_gameplay_catalog::project_gameplay::Progress>()
            && p.values().get("heart.active")==Some(&1) && !self.journey_ui.settings.reduce_motion {
            view_projection = heart::lens(view_projection, p.values());
        }
        // Portable recordings bypass the title flow. Keep the gameplay
        // camera and Grimoire visible when reviewing recorded inputs.
        let journey_replay = replaying_playtest && self.editor.play_progress::<engine_gameplay_catalog::project_gameplay::Progress>().is_some();
        if (self.flow.hud() || journey_replay) && !lake_reveal
            && !self.flow.modal()
            && !self.journey_ui.settings.reduce_motion
            && !self.editor.simulation_paused()
            && self.editor.play_first_person_active()
            && self.scene_transition.is_none()
            && let Some(progress) = self
                .editor
                .play_progress::<engine_gameplay_catalog::project_gameplay::Progress>()
        {
            view_projection = motion::projection(view_projection, aspect, progress.values());
            view_projection = self.immersion.lens(view_projection,aspect,progress.values().get("fps.pose").copied().unwrap_or(0));
        }
        // The Terra overview changes only the submitted view. Keep the simulated
        // body, footfalls and aiming ray at the bank.
        let mut bank_view = glam::Mat4::IDENTITY;
        if let Some(progress) = self.editor.play_progress::<engine_gameplay_catalog::project_gameplay::Progress>()
            && progress.values().get("mountain.active") == Some(&1)
        {
            bank_view = highlands::focus(
                self.camera.position.into(),
                self.camera.forward().into(),
                progress.values(),
                self.journey_ui.settings.reduce_motion,
            );
            if bank_view != glam::Mat4::IDENTITY {
                view_projection *= bank_view.inverse();
            }
        }
        let view_eye = bank_view.transform_point3(self.camera.position.into());
        let camera_uniform = CameraUniform::from_view_projection(view_projection);

        if let Some(scene_id) = self.editor.play_scene_id()
            && let Some(progress) = self.editor.play_progress::<engine_gameplay_catalog::project_gameplay::Progress>()
        {
            city::pose(&mut self.scene, scene_id.as_str(), progress.values(), self.journey_ui.settings.reduce_motion);
            animal_motion::apply(&mut self.scene, scene_id.as_str(), progress.values(), self.journey_ui.settings.reduce_motion);
            self.cavern_blend.apply(&mut self.scene, scene_id.as_str(), progress.values())?;
        }

        let sky = expedition.map(engine_gameplay_catalog::expedition_environment::sky);
        let environment_profile = self.editor.play_environment().or(sky.as_ref());
        self.scene
            .apply_renderer_lights_at(renderer, environment_profile)?;
        self.scene.apply_renderer_exposure(renderer, exposure_key)?;
        if self.flow.enabled() && self.journey_ui.settings.brightness != 50 {
            let compensation_ev = (f32::from(self.journey_ui.settings.brightness) - 50.) / 25.;
            renderer.set_exposure(
                renderer::vulkan::ExposureSettings::Manual { compensation_ev },
                exposure_key,
            )?;
        }
        self.scene
            .apply_renderer_probe_grid(renderer, self.asset_manager.as_mut())?;
        self.scene
            .apply_renderer_atmosphere_at(renderer, environment_profile)?;
        let region = self.editor.play_scene_id().and_then(|id| {
            let progress = self.editor.play_progress::<engine_gameplay_catalog::project_gameplay::Progress>()?;
            ambience::Region::new(id.as_str(), progress.values(), &self.scene,
                self.journey_ui.settings.low_graphics, self.journey_ui.settings.reduce_motion)
        });
        let daylight = region.as_ref().and_then(|area| {
            Some(area.sky(self.scene.sky_settings()?, self.scene.environment()))
        });
        runtime::scene::Scene::configure_sky_at(
            renderer,
            self.asset_manager.as_mut(),
            daylight.as_ref().map(|d| &d.0).or_else(|| self.scene.sky_settings()),
            daylight.as_ref().map_or_else(||self.scene.environment(),|d|&d.1),
            environment_profile,
        )?;
        // The reflected frustum can contain geometry above the main view.
        let at_lake = self.editor.play_scene_id().is_some_and(|id| id.as_str()==lake::ID);
        let mut visibility = if self.tools.culling {
            RenderVisibility::from_camera(renderer, &camera_uniform, None)?
        } else {
            RenderVisibility::default()
        };
        if self.tools.culling
            && !self.flow.title()
            && let Some(ranges) = self.flow.vegetation()
        {
            visibility.excluded_meshes = Some(self.journey_ui.foliage.exclusions(
                &self.scene,
                exposure_key,
                view_eye.to_array(),
                ranges,
                self.journey_ui.settings.low_graphics,
            ));
        }
        let stream = self
            .editor
            .play_progress::<engine_gameplay_catalog::project_gameplay::Progress>()
            .and_then(|p| impact::Stream::prepare(&self.scene, &mut visibility, p.values(), self.journey_ui.settings.reduce_motion));
        if let Some(id) = self.editor.play_scene_id() {
            self.null_skins.prepare(id.as_str(), self.asset_manager.as_mut(), renderer)?;
            null_fx::prepare(&mut visibility, id.as_str());
        }
        self.particle_samples.clear();
        self.particle_samples.extend(self.editor.play_particles());
        if let Some(region) = region {
            region.append(&mut self.particle_samples, view_eye,
                view_projection, weather.elapsed_seconds);
        }
        if let Some(progress) = expedition {
            engine_gameplay_catalog::expedition_environment::rain(
                progress,
                self.editor.play_world(),
                weather.elapsed_seconds,
                &mut self.particle_samples,
            );
        }
        let world = self.editor.play_scene_id();
        let lods = self
            .project
            .iter()
            .flat_map(|project| &project.world_lods)
            .filter(|lod| world == Some(&lod.world));
        let resident = self.editor.resident_regions();
        let mut reflections = Vec::new();
        let mut manifestations = Vec::new();
        let (mut objects, mut stats) = if self.tools.culling
            && let Some(settings) = self
                .project
                .as_ref()
                .map(|project| &project.visibility)
                .filter(|settings| !settings.is_empty())
        {
            let detail = self
                .world_detail
                .get_or_insert_with(WorldViewDetailState::from_environment);
            detail.prepare_scene_assets(
                &mut self.scene,
                self.asset_manager.as_mut(),
                renderer,
                settings,
            );
            let scene_revision = {
                use std::hash::{Hash, Hasher};
                let mut hash = std::hash::DefaultHasher::new();
                exposure_key.hash(&mut hash);
                self.scene.visibility_topology().hash(&mut hash);
                resident.hash(&mut hash);
                hash.finish()
            };
            let protected = self
                .editor
                .selected_entity()
                .and_then(|id| self.scene.key(id));
            let protected = protected.into_iter().cloned().collect::<Vec<_>>();
            self.scene.try_render_world_view_with_detail(
                &visibility,
                &[],
                lods,
                view_eye.to_array(),
                &resident,
                (
                    detail,
                    WorldViewDetailSettings {
                        settings,
                        camera: &camera_uniform,
                        physical: content_extent,
                        scene_revision,
                        protected_selection: &protected,
                    },
                ),
            )?
        } else {
            self.scene.try_render_world_view(
                &visibility,
                &[],
                lods,
                view_eye.to_array(),
                &resident,
            )?
        };
        // Textura restores color texture and tangent-space detail through the
        // renderer's existing instance controls. The game owns the progression.
        let surface_state = self
            .editor
            .play_progress::<engine_gameplay_catalog::project_gameplay::Progress>()
            .and_then(|progress| {
                let scene = self.editor.play_scene_id()?.as_str();
                forest_surface::SurfaceState::from_progress(scene, progress.values())
            });
        if let Some(state) = surface_state {
            self.forest_surfaces.prepare(
                &self.scene,
                self.asset_manager.as_mut(),
                renderer,
                exposure_key,
                self.tools.culling,
            );
            objects = self
                .forest_surfaces
                .apply(objects, state, view_eye.to_array());
        } else {
            self.forest_surfaces.clear();
        }
        if at_lake && self.editor.play_progress::<engine_gameplay_catalog::project_gameplay::Progress>().is_some() {
            lake::reflected_view(&self.scene, &mut objects, view_projection)?;
        }
        let mut contact=None;
        if let Some(stream) = stream {
            contact=stream.append(&self.scene, &mut objects);
        }
        if let Some(id) = self.editor.play_scene_id()
            && let Some(progress) = self.editor.play_progress::<engine_gameplay_catalog::project_gameplay::Progress>()
        {
            let limit = (self.particle_samples.len() + 66).min(engine_core::particles::MAX_PARTICLES);
            let mut fog = ambience::Frame {
                out: &mut self.particle_samples, eye: view_eye, vp: view_projection,
                t: weather.elapsed_seconds as f32, low: self.journey_ui.settings.low_graphics,
                reduced: self.journey_ui.settings.reduce_motion, wave: 0., state: progress.values(), limit
            };
            city::articulate(&self.scene, progress.values(), &mut objects, self.journey_ui.settings.reduce_motion);
            geode::articulate(&self.scene, progress.values(), &mut objects, self.journey_ui.settings.reduce_motion);
            highlands::articulate(&self.scene, progress.values(), &mut objects, self.journey_ui.settings.reduce_motion);
            self.null_skins.apply(&self.scene, progress.values(), &mut objects, if self.journey_ui.settings.reduce_motion {0.} else {weather.elapsed_seconds as f32});
            self.null_fx.append(&self.scene, &self.null_skins, &mut objects, &mut fog, id.as_str(), progress.values(),
                view_eye, weather.elapsed_seconds as f32,
                self.journey_ui.settings.reduce_motion, self.journey_ui.settings.low_graphics);
            if at_lake {
                lake::append(&self.scene, &mut objects, &mut reflections, &mut fog)?;
            }
            if id.as_str() == choir::CITY || id.as_str() == ambience::HEART {
                choir::draw(&self.scene, &mut objects, &mut manifestations, &mut fog, id.as_str())?;
            }
            if id.as_str() == ambience::HEART {
                heart::identity(&self.scene, &mut objects, &mut fog);
            }
            let mut lights=self.scene.renderer_lights();
            let authored=lights.len();
            if !lake_reveal {
                self.immersion.draw(&self.scene,&mut objects,&mut fog,contact,&mut lights,bank_view);
            }
            let heart_lit = id.as_str()==ambience::HEART && ambience::hearth::light(&fog, &mut lights);
            if heart_lit && fog.get("heart.phase")==3 {
                heart_backdrop::clear_sky(&self.scene, &mut objects);
                heart::causeway(&self.scene, &mut objects, progress.values());
            }
            if environment_profile.is_none() && self.scene.environment().lighting.as_ref().is_none_or(|l|l.local_shadow_light.is_none())
                && (heart_lit || lights.len()!=authored || authored==16) {
                renderer.set_lights(&lights)?;
            }
        }
        // Reflections, animated creatures and the Heart sky can replace or
        // remove draws. Count the final list once, including the particles.
        ParticleDraw::prepare(
            &mut self.particle_draw,
            renderer,
            &camera_uniform,
            &self.particle_samples,
            self.asset_manager.as_mut(),
        )?;
        objects.extend(self.particle_draw.iter().flat_map(ParticleDraw::objects));
        stats.draw_calls = objects.len();
        stats.triangles = objects.iter().map(|object| object.index_range().len() / 3).sum();
        if !self.standalone_runtime
            && self.authored.is_none()
            && let Some(object) = self
                .selection_overlay
                .as_ref()
                .and_then(|overlay| overlay.object(&self.scene, &self.editor))
        {
            stats.draw_calls += 1;
            stats.triangles += object.mesh().index_count() as usize / 3;
            objects.push(object);
        }

        if !self.standalone_runtime {
            if self.authored.is_none()
                && let Some(transform) = self
                    .editor
                    .selected_entity()
                    .map(|id| runtime::gizmo::GizmoPose::from_scene(&self.scene, id))
                    .transpose()?
                && let Some(gizmo) = self.tools.gizmo.as_mut()
            {
                gizmo.prepare(
                    renderer,
                    &self.camera,
                    content_extent,
                    transform,
                    self.tools.panel.mode,
                    self.tools.drag.as_ref().map(|drag| drag.axis),
                )?;
                let object = gizmo.object();
                stats.draw_calls += 1;
                stats.triangles += object.mesh().index_count() as usize / 3;
                objects.push(object);
            }
            // The panel is one batched draw. Include its previous geometry in
            // displayed totals; the current text has the same quad count.
            if let Some(panel) = self.tools.panel.object() {
                stats.draw_calls += 1;
                stats.triangles += panel.mesh().index_count() as usize / 3;
            }
            self.tools.panel.prepare(
                renderer,
                content_extent,
                scale,
                PanelView {
                    scene: &self.scene,
                    editor: &self.editor,
                    models: &self.tools.models,
                    playing: self.authored.is_some(),
                    dirty,
                    stats,
                    frame_ms: self.tools.metrics.frame_ms,
                    cpu_ms: self.tools.metrics.cpu_ms,
                    culling: self.tools.culling,
                },
            )?;
            if let Some(panel) = self.tools.panel.object() {
                objects.push(panel);
            }
        }
        if self.standalone_runtime && !self.flow.enabled() && !hud_rows.is_empty() {
            if self.game_hud.is_none() {
                self.game_hud = Some(ScreenOverlay::new(renderer)?);
            }
            let hud = self.game_hud.as_mut().expect("initialized HUD");
            let panel = ScreenOverlayLayout::Standard;
            hud.prepare_with_layout(renderer, content_extent, scale, &hud_rows, style, panel)?;
            if let Some(object) = hud.object() {
                objects.push(object);
            }
        }
        objects.extend(self.authored_ui.objects());
        if (self.flow.enabled() || journey_replay)
            && let Some(rect) = game_rect
        {
            #[cfg(windows)]
            if let Some(window) = &self.window {
                self.journey_ui.announce(&self.flow, window);
            }
            let mut canvas = renderer::ui::ScreenCanvas::new([1280., 720.]);
            if let Some(wheel) = self.flow.spells.as_ref() {
                wheel.draw(&mut canvas, self.journey_ui.settings.large, &objects, &camera_uniform);
            } else if (self.flow.hud() || journey_replay) && !self.flow.modal() {
                crate::journey_hud::draw(
                    &self.editor,
                    &mut canvas,
                    self.journey_ui.settings.large,
                    self.journey_ui.settings.sprint_toggle,
                    &objects,
                    &camera_uniform,
                    aspect,
                );
            }
            objects.extend(
                self.journey_ui
                    .prepare(renderer, &self.flow, rect.pixels(), canvas)?,
            );
        }
        self.tools.stats = stats;

        drop(preparation);
        let result = match game_rect {
            Some(rect) => renderer.draw_in_rect(&camera_uniform, &objects, rect.pixels()),
            None => renderer.draw(&camera_uniform, &objects),
        };
        if result
            .as_ref()
            .is_ok_and(|status| *status == renderer::DrawStatus::Rendered)
            && self
                .project
                .as_ref()
                .is_some_and(|project| !project.visibility.is_empty())
            && self
                .last_visibility_profile
                .is_none_or(|last| last.elapsed().as_secs() >= 5)
        {
            let visibility = self.tools.stats;
            let gpu = renderer.last_metrics();
            engine_logger::info!(target: "game_visibility",
				"full_detail={}, lod={}, frustum={}, occluded={}, occlusion_cells={}, build_us={}, query_us={}, exhausted={}, draws={}, triangles={}, directional_shadow_draws={}, local_shadow_draws={}",
				visibility.full_detail_entities, visibility.lod_entities, visibility.frustum_culled_entities,
				visibility.occluded_entities, visibility.occlusion_cells, visibility.occlusion_build_us,
				visibility.occlusion_query_us, visibility.occlusion_budget_exhausted, gpu.draw_calls,
				gpu.triangles, gpu.directional_shadow_draw_calls, gpu.local_shadow_draw_calls);
            if let Some(error) = self
                .world_detail
                .as_ref()
                .and_then(WorldViewDetailState::preparation_error)
            {
                engine_logger::warn!(target: "game_visibility", "{error}");
            }
            self.last_visibility_profile = Some(Instant::now());
        }
        result
    }
}

fn insert_captions(
    rows: &mut Vec<String>,
    mut after_required: usize,
    capacity: usize,
    captions: impl Iterator<Item = &'static str>,
) {
    for caption in captions {
        if after_required >= capacity {
            break;
        }
        if rows.iter().any(|row| {
            let status = row
                .rsplit_once(": ")
                .map_or(row.as_str(), |(_, suffix)| suffix);
            status.eq_ignore_ascii_case(caption)
        }) {
            continue;
        }
        rows.insert(after_required, caption.into());
        rows.truncate(capacity);
        after_required += 1;
    }
}

pub(super) fn gameplay_hud_rows(
    status: Option<&runtime::editor::command::PlayStatusDto>,
) -> Vec<String> {
    let Some(status) = status else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    if let Some(gameplay) = &status.gameplay {
        rows.push(gameplay.objective.clone());
        if let Some(detail) = &gameplay.detail {
            rows.push(detail.clone());
        }
        if let Some(score) = gameplay.score {
            rows.push(format!("Score {score}"));
        }
        if gameplay.completed {
            rows.push("F10 to restart".into());
        }
    }
    if let Some(sequence) = &status.sequence {
        if let Some(subtitle) = &sequence.subtitle {
            rows.insert(0, subtitle.clone());
        }
        rows.push("Enter: Skip cutscene".into());
    }
    if status.paused {
        rows.push("Paused".into());
    }
    if let Some(scene) = &status.pending_scene_id {
        rows.push(format!("Scene {} pending. F8 to retry", scene.as_str()));
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captions_keep_objective_and_prompt_before_optional_rows() {
        let mut rows = vec![
            "Find gate".to_owned(),
            "E: Open gate".to_owned(),
            "Score 1".to_owned(),
        ];
        insert_captions(
            &mut rows,
            2,
            3,
            ["Key collected", "Gate opened"].into_iter(),
        );
        assert_eq!(rows, ["Find gate", "E: Open gate", "Key collected"]);

        let mut rows = vec!["Reach exit".to_owned(), "Garden: Key collected".to_owned()];
        insert_captions(&mut rows, 1, 3, ["Key collected"].into_iter());
        assert_eq!(rows, ["Reach exit", "Garden: Key collected"]);
    }
}
