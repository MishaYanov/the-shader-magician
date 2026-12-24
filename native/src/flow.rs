//! Opt-in native journey routing. Only explicit Load and Reset adopt saved progress.
use super::{ElementState, GameApp, Key, PhysicalKey, SceneId, local_player_files::read_bounded};
use engine_gameplay_catalog::project_gameplay::{Checkpoint, Progress};
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};
use winit::keyboard::KeyCode;

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    #[serde(default)]
    vegetation: BTreeMap<String, [u16; 2]>,
    title: String,
    new_game: SceneId,
    valley: Option<SceneId>,
    mountains: Option<SceneId>,
    chapel: Option<SceneId>,
    caverns: Option<SceneId>,
    lake: Option<SceneId>,
    city: Option<SceneId>,
    heart: Option<SceneId>,
    forest: Option<SceneId>,
    levels: BTreeMap<String, String>,
    #[serde(default)]
    hud: bool,
    restored_title: Option<SceneId>,
    restoration_key: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Action {
    Start,
    Travel,
    Load,
    Reset,
    Return,
    Pause,
    Resume,
    Quit,
}

#[derive(Default)]
pub(crate) struct Journey {
    config: Option<Config>,
    title: bool,
    paused: bool,
    loading: Option<(Action, String, Instant)>,
    saved: Option<String>,
    restored: bool,
    pub(crate) flower: Option<[f32;3]>,
    error: Option<&'static str>,
    closing_book: bool,
    atlas_cursor: bool,
    atlas_click: bool,
    pub(super) wheel: Option<Key>,
    pub(crate) spells: Option<crate::journey_hud::spells::Wheel>,
}

impl Journey {
    pub fn vegetation(&self) -> Option<&BTreeMap<String, [u16; 2]>> {
        self.config
            .as_ref()
            .map(|c| &c.vegetation)
            .filter(|v| !v.is_empty())
    }
    pub fn settings_back(&self) -> usize {
        if self.vegetation().is_some() { 8 } else { 7 }
    }
    pub fn enabled(&self) -> bool {
        self.config.is_some()
    }
    pub fn hud(&self) -> bool {
        self.config.as_ref().is_some_and(|c| c.hud)
    }
    pub fn title(&self) -> bool {
        self.title
    }
    pub fn paused(&self) -> bool {
        self.paused
    }
    pub fn loading(&self) -> Option<&str> {
        self.loading.as_ref().map(|(_, s, _)| s.as_str())
    }
    pub fn saved(&self) -> Option<&str> {
        self.saved.as_deref()
    }
    pub fn error(&self) -> Option<&str> {
        self.error
    }
    pub fn modal(&self) -> bool {
        self.title || self.paused || self.loading.is_some()
    }
    // Reset uses the current visit. Continue resumes the furthest entrance
    // with the same committed resources, even after a Valley detour.
    fn continue_from(&self, save: &Checkpoint) -> Result<Checkpoint, String> {
        let cfg = self.config.as_ref().ok_or("No journey")?;
        let progress = save.clone().into_progress();
        if progress.values().get("journey.complete")==Some(&1) {
            if progress.values().get("postgame.arrived")!=Some(&1) {
                return entrance(cfg.valley.as_ref().unwrap_or(&cfg.new_game), &progress);
            }
            return Ok(save.clone());
        }
        for (scene, visited) in [
            (&cfg.heart, "heart.visited"),
            (&cfg.city, "city.visited"),
            (&cfg.lake, "lake.visited"),
            (&cfg.caverns, "caverns.visited"),
            (&cfg.chapel, "chapel.visited"),
            (&cfg.mountains, "mountain.visited"),
            (&cfg.forest, "forest.visited"),
        ] {
            if let Some(id) = scene
                && progress.values().get(visited) == Some(&1)
            {
                if id == save.scene() {
                    break;
                }
                let entry = serde_json::json!({
                    "version": 1, "scene": id.as_str(), "values": progress.values()
                });
                return Checkpoint::decode(entry.to_string().as_bytes(), 1);
            }
        }
        Ok(save.clone())
    }

    pub fn inspect(&mut self, save: &Checkpoint) -> Result<(), String> {
        let cfg = self
            .config
            .as_ref()
            .ok_or("Missing journey configuration")?;
        let label = cfg
            .levels
            .get(self.continue_from(save)?.scene().as_str())
            .ok_or("Not a journey destination")?;
        self.saved = Some(label.clone());
        let progress=save.clone().into_progress();
        self.flower=progress.values().get("flower.rgb").map(|rgb|[16,8,0].map(|shift|((rgb>>shift)&255) as f32/255.));
        self.restored = cfg
            .restoration_key
            .as_ref()
            .is_some_and(|key| save.clone().into_progress().values().get(key) == Some(&1));
        Ok(())
    }
}

// The script store has 128 slots. Even setting a key to zero occupies one.
// On entry keep the journey and committed animal outcomes, never the old
// scene's AI, movement, presentation or targeting scratch state.
fn entrance(scene: &SceneId, progress: &Progress) -> Result<Checkpoint, String> {
    let mut values = progress.values().clone();
    values.retain(|key, _| {
        matches!(
            key.as_str(),
            "journey.seed"
                | "journey.arrived"
                | "tutorial.read"
                | "time_restored"
                | "heart.visited"
                | "journey.ticks"
                | "journey.complete"
                | "aeternum_unlocked"
                | "ending.mask"
                | "flower.rgb"
                | "postgame.arrived"
                | "player.hp"
                | "player.mana"
                | "inventory.health"
                | "inventory.mana"
                | "chroma_unlocked"
                | "textura_unlocked"
                | "terra_unlocked"
                | "chroma.swatches"
                | "valley_solved"
                | "valley.layout"
                | "valley.bag"
                | "valley.taken"
                | "forest.visited"
                | "forest.solved"
                | "forest.bag"
                | "forest.taken"
                | "forest.whistle"
                | "forest.original"
                | "forest.tracings"
                | "mountain.visited"
                | "mountain.solved"
                | "mountain.bag"
                | "mountain.taken"
                | "mountain.ear"
                | "chapel.visited"
                | "chapel.solved"
                | "chapel.chisel"
                | "caverns.visited"
                | "caverns.solved"
                | "caverns.hourglass"
                | "caverns.deaths"
                | "velora.unlocked"
                | "city.visited"
                | "city.solved"
                | "city.book"
                | "city.taken"
                | "ignis_unlocked"
                | "lake.visited"
                | "lake.solved"
                | "lake.taken"
                | "lake.float"
                | "specula_unlocked"
                | "specula.equipped"
                | "lumina_unlocked"
                | "lumina.equipped"
                | "deer.dead"
                | "deer.x"
                | "deer.z"
                | "horse.dead"
                | "horse.fell_x"
                | "horse.fell"
                | "goat.dead"
                | "goat.x"
                | "goat.z"
        )
    });
    let entry = serde_json::json!({"version":1, "scene":scene.as_str(), "values":values});
    Checkpoint::decode(&serde_json::to_vec(&entry).map_err(|e| e.to_string())?, 1)
}

impl GameApp {
    pub(super) fn init_journey(&mut self) -> Result<(), String> {
        if !self.standalone_runtime
            || self.smoke_test
            || self.portable_playtest.is_some()
            || self.play_trace.is_some()
            || self.playtest_checkpoints
        {
            return Ok(());
        }
        let Some(root) = self.asset_root.as_ref() else {
            return Ok(());
        };
        let Some(bytes) = read_bounded(&root.join("journey.json"), 32768)? else {
            return Ok(());
        };
        let cfg: Config =
            serde_json::from_slice(&bytes).map_err(|e| format!("Invalid journey.json: {e}"))?;
        let project = self.project.as_ref().ok_or("No project")?;
        if !cfg.levels.contains_key(cfg.new_game.as_str()) || cfg.title.trim().is_empty() {
            return Err("Missing journey title or starting destination".into());
        }
        for id in [&cfg.valley, &cfg.forest, &cfg.mountains, &cfg.chapel, &cfg.caverns, &cfg.lake, &cfg.city, &cfg.heart]
            .into_iter()
            .flatten()
        {
            if !cfg.levels.contains_key(id.as_str()) {
                return Err("Missing chapter destination".into());
            }
        }
        if let Some(id) = cfg.restored_title.as_ref() {
            project.scene_path(id)?;
        }
        for (id, label) in &cfg.levels {
            let scene = SceneId::new(id)?;
            project.scene_path(&scene)?;
            if scene == project.startup_scene_id
                || cfg.restored_title.as_ref() == Some(&scene)
                || label.trim().is_empty()
            {
                return Err("Invalid journey level".into());
            }
        }
        if cfg
            .vegetation
            .values()
            .any(|[normal, low]| *low == 0 || low > normal)
        {
            return Err("Invalid vegetation distance".into());
        }
        self.journey_ui.init(&cfg.title);
        self.flow.config = Some(cfg);
        self.flow.title = true;
        Ok(())
    }

    pub(super) fn restore_title(&mut self) -> Result<(), String> {
        if !self.flow.enabled() {
            return Ok(());
        }
        self.flow.error = self.project_checkpoint.notice;
        let id = self.title_scene()?;
        if self.editor.play_scene_id() != Some(&id) {
            self.install_play_scene(id, true)?;
        }
        Ok(())
    }

    fn title_scene(&self) -> Result<SceneId, String> {
        if self.flow.flower.is_some() && let Some(id)=self.flow.config.as_ref().and_then(|c|c.heart.clone()){
            return Ok(id);
        }
        if self.flow.restored
            && let Some(id) = self
                .flow
                .config
                .as_ref()
                .and_then(|c| c.restored_title.clone())
        {
            return Ok(id);
        }
        Ok(self
            .project
            .as_ref()
            .ok_or("No project")?
            .startup_scene_id
            .clone())
    }

    pub(super) fn ending_finished(&self)->bool {
        !self.flow.modal() && self.editor.play_progress::<Progress>().is_some_and(|p|p.values().get("heart.phase")==Some(&9))
    }

    pub(super) fn journey_action(&mut self, action: Action) {
        if self.flow.loading.is_some() {
            return;
        }
        let Some(cfg) = self.flow.config.as_ref() else {
            return;
        };
        let label = match action {
            Action::Start if self.flow.title => Some(cfg.levels[cfg.new_game.as_str()].clone()),
            Action::Travel if !self.flow.modal() => self
                .editor
                .pending_play_scene()
                .and_then(|id| cfg.levels.get(id.as_str()))
                .cloned(),
            Action::Load if self.flow.title => self.flow.saved.clone(),
            Action::Reset if self.flow.paused => Some(
                self.editor
                    .play_scene_id()
                    .and_then(|id| cfg.levels.get(id.as_str()))
                    .cloned()
                    .unwrap_or_else(|| cfg.title.clone()),
            ),
            Action::Return if self.flow.paused || self.ending_finished() => Some(cfg.title.clone()),
            Action::Pause
                if !self.flow.modal()
                    && self.scene_transition.is_none()
                    && self.editor.pending_play_scene().is_none() =>
            {
                self.flow.paused = true;
                self.flow.error = self.project_checkpoint.notice;
                None
            }
            Action::Resume if self.flow.paused => {
                self.flow.paused = false;
                None
            }
            Action::Quit if self.flow.title => {
                self.ui_quit_requested = true;
                None
            }
            _ => return,
        };
        if let Some(label) = label {
            self.flow.loading = Some((action, label, Instant::now() + Duration::from_millis(280)));
        }
        self.clear_game_controls();
        self.set_mouse_capture(false);
        self.input.reset();
        self.flow.wheel = None;
        self.flow.closing_book = false;
        self.flow.atlas_cursor = false;
        self.flow.atlas_click = false;
        if action == Action::Resume && self.editor.play_first_person_active() {
            self.set_mouse_capture(true);
        }
        self.clock.reset();
    }

    pub(super) fn update_journey(&mut self) {
        if self
            .flow
            .loading
            .as_ref()
            .is_none_or(|(_, _, start)| Instant::now() < *start)
        {
            return;
        }
        let Some((action, _, _)) = self.flow.loading.take() else {
            return;
        };
        if let Err(error) = self.apply_journey(action) {
            tracing::warn!(%error,"Journey scene could not be prepared");
            if action == Action::Travel {
                self.flow.paused = true;
            }
            self.flow.error = Some("Could not load scene. Try again.");
            return;
        }
        self.flow.title = action == Action::Return;
        self.flow.paused = false;
        self.flow.error = self.project_checkpoint.notice;
        if matches!(action, Action::Start | Action::Travel | Action::Load)
            && let Some(project) = self.project.as_ref()
        {
            // Script entry is presentation-only. Allow one input-free fixed step to
            // commit the new entrance before pause or reset can see the previous slot.
            self.update_player(1.0 / project.fixed_hz as f32);
        }
        if !self.flow.title && self.editor.play_first_person_active() {
            self.set_mouse_capture(true);
        }
        self.request_input_frame();
    }

    fn apply_journey(&mut self, action: Action) -> Result<(), String> {
        match action {
            Action::Travel => {
                let scene = self
                    .editor
                    .pending_play_scene()
                    .cloned()
                    .ok_or("No pending travel")?;
                let progress = self
                    .editor
                    .play_progress::<Progress>()
                    .ok_or("Missing journey state")?;
                self.adopt_checkpoint(entrance(&scene, progress)?)
            }
            Action::Start => {
                let scene = self
                    .flow
                    .config
                    .as_ref()
                    .ok_or("No journey")?
                    .new_game
                    .clone();
                let seed = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_micros() as i32;
                // Start from a fresh in-memory state. The first gameplay tick owns the save.
                let initial = serde_json::json!({
                    "version": 1, "scene": scene.as_str(), "values": {"journey.seed": seed}
                });
                self.adopt_checkpoint(Checkpoint::decode(initial.to_string().as_bytes(), 1)?)
            }
            Action::Return => {
                if let Some(save) = self.project_checkpoint.written.as_ref() {
                    self.flow.inspect(save)?;
                }
                self.install_play_scene(self.title_scene()?, true)
            }
            Action::Load | Action::Reset => {
                let save = self
                    .project_checkpoint
                    .written
                    .as_deref()
                    .ok_or("No saved journey")?;
                self.flow.inspect(save)?;
                let destination = if action == Action::Load {
                    self.flow.continue_from(save)?
                } else {
                    save.clone()
                };
                let scene = destination.scene().clone();
                self.adopt_checkpoint(entrance(&scene, &destination.into_progress())?)
            }
            _ => Err("Unexpected journey transition".into()),
        }
    }

    pub(super) fn sync_atlas_cursor(&mut self) {
        if !self.flow.hud() {
            return;
        }
        let open = self.editor.play_progress::<Progress>().is_some_and(|p| {
            let v = p.values();
            v.get("fps.pose") == Some(&8)
                && v.get("fps.page") == Some(&3)
                && v.get("forest.visited") == Some(&1)
        });
        if open != self.flow.atlas_cursor {
            self.flow.atlas_cursor = open;
            if self.flow.atlas_click {
                self.input.release(Key::Enter);
                self.flow.atlas_click = false;
            }
            self.set_mouse_capture(!open);
        }
    }

    pub(super) fn chapter_scroll(&mut self, delta: f64) -> bool {
        if delta == 0. || self.flow.modal() || !self.flow.enabled() {
            return false;
        }
        if !self.flow.atlas_cursor {
            return false;
        }
        let key = if delta > 0. {
            Key::ArrowUp
        } else {
            Key::ArrowDown
        };
        if self.flow.wheel.is_none() && !self.input.is_held(key) {
            self.flow.wheel = Some(key);
            self.input.press(key);
            if let Err(error) = self.submit_play_controls() {
                tracing::warn!(%error,"Scroll input rejected");
            }
            self.request_input_frame();
        }
        true
    }

    pub(super) fn atlas_pointer(
        &mut self,
        state: ElementState,
        button: winit::event::MouseButton,
    ) -> bool {
        if !self.flow.atlas_cursor {
            return false;
        }
        if button != winit::event::MouseButton::Left {
            return true;
        }
        if state == ElementState::Released {
            if self.flow.atlas_click {
                self.input.release(Key::Enter);
                self.flow.atlas_click = false;
            }
        } else if let Some(p) = self.editor.play_progress::<Progress>()
            && p.values().get("atlas.target").is_some_and(|v| *v > 0)
            && let Some(pos) = self.journey_ui.coords(self.cursor_position)
            && crate::journey_hud::travel_hit(pos, self.journey_ui.settings.large)
        {
            self.flow.atlas_click = true;
            self.input.press(Key::Enter);
        }
        if let Err(error) = self.submit_play_controls() {
            tracing::warn!(%error, "Atlas input rejected");
        }
        self.request_input_frame();
        true
    }

    fn journal_pose(&self) -> Option<i32> {
        self.editor
            .play_progress::<Progress>()
            .and_then(|p| p.values().get("fps.pose"))
            .copied()
    }

    pub(super) fn close_pending_journal(&mut self) {
        if !self.flow.closing_book {
            return;
        }
        match self.journal_pose() {
            Some(7 | 10 | 13) => return,
            Some(8) if self.input.is_held(Key::Q) => return,
            Some(8) => self.input.press(Key::Q),
            _ => {
                self.flow.closing_book = false;
                self.input.release(Key::Q);
            }
        }
        if let Err(error) = self.submit_play_controls() {
            tracing::warn!(%error,"Journal close rejected");
        }
    }

    pub(super) fn available_spells(&self) -> Option<crate::journey_hud::spells::Wheel> {
        if !self.flow.hud() || self.flow.modal() || self.flow.atlas_cursor {
            return None;
        }
        let p = self.editor.play_progress::<Progress>()?;
        if p.values().get("heart.active")==Some(&1) {return None;}
        crate::journey_hud::spells::Wheel::read(|k| p.values().get(k).copied().unwrap_or(0))
    }

    pub(super) fn journey_key(
        &mut self,
        key: PhysicalKey,
        state: ElementState,
        repeat: bool,
    ) -> bool {
        if self.flow.modal() {
            if let Some(action) = self.journey_ui.key(&self.flow, key, state, repeat) {
                self.journey_action(action);
            }
            return true;
        }
        // These bindings are virtual one-tick commands, never physical shortcuts.
        if matches!(
            key,
            PhysicalKey::Code(KeyCode::KeyX | KeyCode::KeyZ | KeyCode::KeyB | KeyCode::KeyV | KeyCode::KeyI | KeyCode::KeyN)
        ) {
            return true;
        }
        if let Some(wheel) = self.flow.spells {
            if state == ElementState::Released && key == PhysicalKey::Code(KeyCode::KeyE) {
                self.flow.spells = None;
                if let Some(choice) = wheel.choice()
                    && self.available_spells().is_some()
                {
                    self.flow.wheel = Some(choice);
                    self.input.press(choice);
                    if let Err(error) = self.submit_play_controls() {
                        tracing::warn!(%error, "Spell selection rejected");
                    }
                }
                return true;
            }
            if state == ElementState::Pressed
                && !repeat
                && matches!(key, PhysicalKey::Code(KeyCode::Escape | KeyCode::KeyQ))
            {
                self.flow.spells = None;
                return key == PhysicalKey::Code(KeyCode::Escape);
            }
            if state == ElementState::Released
                && let Some(k) = super::native_input::keyboard_key(key)
            {
                self.input.release(k);
            }
            return true;
        }
        if key == PhysicalKey::Code(KeyCode::KeyE)
            && state == ElementState::Pressed
            && !repeat
            && let Some(wheel) = self.available_spells()
        {
            if let Some(pending) = self.flow.wheel.take() {
                self.input.release(pending);
            }
            if self.city_view() {
                self.release_city_pointer();
            }
            self.input.suppress_held();
            self.editor.clear_play_input();
            self.flow.spells = Some(wheel);
            return true;
        }
        if key == PhysicalKey::Code(KeyCode::Escape) {
            if state == ElementState::Pressed && !repeat {
                if self.flow.hud() && matches!(self.journal_pose(), Some(7..=10 | 13)) {
                    self.flow.closing_book = true;
                    self.input.release(Key::Q);
                } else {
                    self.journey_action(Action::Pause);
                }
            }
        } else {
            let Some(k) = super::native_input::keyboard_key(key) else {
                return false;
            };
            let s = &self.journey_ui.settings;
            if k == Key::C && self.editor.play_progress::<Progress>().is_some_and(|p|p.values().get("heart.active")==Some(&1)) { return false; }
            if !((k == Key::ShiftLeft && s.sprint_toggle) || (k == Key::C && s.crouch_toggle)) {
                return false;
            }
            if state == ElementState::Pressed && !repeat {
                if self.input.is_held(k) {
                    self.input.release(k)
                } else {
                    self.input.press(k)
                }
            }
        }
        if let Err(error) = self.submit_play_controls() {
            tracing::warn!(%error,"Journey control rejected");
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_campaign_save_leaves_room_for_terra_on_entry() {
        let mut values = serde_json::json!({
            "mountain.visited":1, "forest.solved":1, "forest.whistle":1,
            "valley_solved":1, "deer.dead":1, "deer.x":-123, "inventory.mana":2,
            "mountain.bag":9, "journey.seed":21, "chroma.swatches":7
        });
        let kept = values.clone();
        for i in 0..118 {
            values[format!("horse.ai.old{i}")] = serde_json::json!(0);
        }
        let raw = serde_json::json!({"version":1,"scene":"ridge","values":values});
        let save = Checkpoint::decode(raw.to_string().as_bytes(), 1).unwrap();
        let scene = save.scene().clone();
        let clean = entrance(&scene, &save.into_progress())
            .unwrap()
            .into_progress();
        assert_eq!(serde_json::json!(clean.values()), kept);
    }

    #[test]
    fn interrupted_reunion_keeps_losses_and_never_rewinds_the_run(){
        let flow=Journey{config:Some(serde_json::from_str(r#"{"title":"A","new_game":"home","valley":"home","heart":"spire","levels":{"home":"Valley","spire":"Heart"}}"#).unwrap()),..Default::default()};
        for mask in 0..8 {
            let state=serde_json::json!({"version":1,"scene":"spire","values":{"heart.visited":1,"heart.phase":4,"heart.done":3,"time_restored":1,"ending.mask":mask,"aeternum_unlocked":1,"journey.ticks":8800,"horse.dead":(mask>>1)&1}});
            let save=Checkpoint::decode(&serde_json::to_vec(&state).unwrap(),1).unwrap();
            let resumed=flow.continue_from(&save).unwrap();
            let entry=entrance(resumed.scene(),&resumed.clone().into_progress()).unwrap().into_progress();
            assert_eq!(resumed.scene().as_str(),"spire");
            assert_eq!(entry.values()["ending.mask"],mask);
            assert_eq!(entry.values()["horse.dead"],(mask>>1)&1);
            assert_eq!(entry.values()["time_restored"],1);
            assert_eq!(entry.values()["journey.ticks"],8800);
            assert!(!entry.values().contains_key("heart.phase"));
            assert!(!entry.values().contains_key("heart.done"));
        }
    }

    #[test]
    fn radial_shortcuts_consume_escape_but_pass_q_to_the_journal() {
        let mut app = GameApp::default();
        let wheel = crate::journey_hud::spells::Wheel::read(|key| {
            i32::from(matches!(key, "chroma_unlocked" | "player.hp"))
        })
        .unwrap();
        for (k, consumed) in [(KeyCode::Escape, true), (KeyCode::KeyQ, false)] {
            app.flow.spells = Some(wheel);
            assert_eq!(
                app.journey_key(PhysicalKey::Code(k), ElementState::Pressed, false),
                consumed
            );
            assert!(app.flow.spells.is_none());
            assert!(app.flow.wheel.is_none());
            assert!(!app.flow.paused());
        }
    }

    #[test]
    fn continue_keeps_lumina_and_revived_deer_after_valley_detour() {
        let flow = Journey {
            config: Some(serde_json::from_str(r#"{"title":"A","new_game":"valley","mountains":"ridge","chapel":"hill","levels":{"valley":"Valley","ridge":"Mountains","hill":"Chapel"}}"#).unwrap()),
            ..Default::default()
        };
        let save=Checkpoint::decode(br#"{"version":1,"scene":"valley","values":{"mountain.visited":1,"chapel.visited":1,"chapel.solved":1,"lumina_unlocked":1,"lumina.equipped":1,"deer.dead":0,"lumina.channel":42}}"#,1).unwrap();
        let next = flow.continue_from(&save).unwrap();
        assert_eq!(next.scene().as_str(), "hill");
        let restored = entrance(next.scene(), &next.clone().into_progress())
            .unwrap()
            .into_progress();
        assert_eq!(restored.values()["deer.dead"], 0);
        assert_eq!(restored.values()["lumina.equipped"], 1);
        assert!(!restored.values().contains_key("lumina.channel"));
    }
    #[test]
    fn city_continue_after_lake_revisit_preserves_unlocks_not_hazards() {
        let flow = Journey {
            config: Some(serde_json::from_str(r#"{"title":"A","new_game":"shore","city":"market","lake":"shore","levels":{"shore":"Lake","market":"City"}}"#).unwrap()),
            ..Default::default()
        };
        let save = Checkpoint::decode(br#"{"version":1,"scene":"shore","values":{"lake.visited":1,"city.visited":1,"city.solved":1,"city.book":1,"city.taken":3,"ignis_unlocked":1,"city.active":1,"city.bull":2,"ignis.equipped":1}}"#, 1).unwrap();
        let next = flow.continue_from(&save).unwrap();
        assert_eq!(next.scene().as_str(), "market");
        let entry = entrance(next.scene(), &next.clone().into_progress()).unwrap().into_progress();
        for key in ["city.visited", "city.solved", "city.book", "ignis_unlocked"] {
            assert_eq!(entry.values()[key], 1);
        }
        assert_eq!(entry.values()["city.taken"], 3);
        for key in ["city.active", "city.bull", "ignis.equipped"] {
            assert!(!entry.values().contains_key(key));
        }
    }
    #[test]
    fn lake_detour_retains_page_and_loot_but_resets_bells() {
        let flow = Journey {
            config: Some(serde_json::from_str(r#"{"title":"A","new_game":"geode","caverns":"geode","lake":"shore","levels":{"shore":"Lake","geode":"Caverns"}}"#).unwrap()),
            ..Default::default()
        };
        let save = Checkpoint::decode(br#"{"version":1,"scene":"geode","values":{"caverns.visited":1,"lake.visited":1,"lake.float":1,"lake.taken":5,"specula_unlocked":1,"lake.bells":2,"lake.mirror":1}}"#, 1).unwrap();
        let next = flow.continue_from(&save).unwrap();
        assert_eq!(next.scene().as_str(), "shore");
        let entry = entrance(next.scene(), &next.clone().into_progress()).unwrap().into_progress();
        for key in ["lake.visited", "lake.float", "specula_unlocked"] {
            assert_eq!(entry.values()[key], 1);
        }
        assert_eq!(entry.values()["lake.taken"], 5);
        assert!(!entry.values().contains_key("lake.bells"));
        assert!(!entry.values().contains_key("lake.mirror"));
    }
    #[test]
    fn continue_from_detour_preserves_velora_and_drops_chase() {
        let flow = Journey {
            config: Some(serde_json::from_str(r#"{"title":"A","new_game":"hill","chapel":"hill","caverns":"geode","levels":{"hill":"Chapel","geode":"Caverns"}}"#).unwrap()),
            ..Default::default()
        };
        let save = Checkpoint::decode(br#"{"version":1,"scene":"hill","values":{"chapel.visited":1,"caverns.visited":1,"caverns.solved":1,"velora.unlocked":1,"caverns.hourglass":1,"caverns.chase":3,"deer.dead":0}}"#, 1).unwrap();
        let next = flow.continue_from(&save).unwrap();
        assert_eq!(next.scene().as_str(), "geode");
        let progress = entrance(next.scene(), &next.clone().into_progress()).unwrap().into_progress();
        for key in ["caverns.solved", "velora.unlocked", "caverns.hourglass"] {
            assert_eq!(progress.values()[key], 1);
        }
        assert_eq!(progress.values()["deer.dead"], 0);
        assert!(!progress.values().contains_key("caverns.chase"));
    }
    #[test]
    fn continue_prefers_included_mountain_entrance() {
        let flow = Journey {
            config: Some(serde_json::from_str(r#"{"title":"A","new_game":"forest","forest":"forest","mountains":"ridge","levels":{"forest":"Forest","ridge":"Mountains"}}"#).unwrap()),
            ..Default::default()
        };
        let save=Checkpoint::decode(br#"{"version":1,"scene":"forest","values":{"forest.visited":1,"mountain.visited":1,"bag":2}}"#,1).unwrap();
        let next = flow.continue_from(&save).unwrap();
        assert_eq!(next.scene().as_str(), "ridge");
        assert_eq!(next.into_progress().values(), save.into_progress().values());
    }

    #[test]
    fn continue_from_valley_detour_preserves_visit_save() {
        let mut flow = Journey {
            config: Some(
                serde_json::from_str(
                    r#"{
                "title":"A","new_game":"valley","forest":"forest",
                "levels":{"valley":"Valley","forest":"Forest"},"restoration_key":"valley_solved"
            }"#,
                )
                .unwrap(),
            ),
            ..Default::default()
        };
        let visit = Checkpoint::decode(br#"{"version":1,"scene":"valley","values":{"valley_solved":1,"forest.visited":1,"bag":2}}"#, 1).unwrap();
        flow.inspect(&visit).unwrap();
        assert!(flow.restored);
        assert_eq!(flow.saved(), Some("Forest"));
        let load = flow.continue_from(&visit).unwrap();
        assert_eq!(load.scene().as_str(), "forest");
        assert_eq!(visit.scene().as_str(), "valley");
        assert_eq!(
            load.into_progress().values(),
            visit.into_progress().values()
        );
    }

    #[test]
    fn inspect_is_read_only_and_only_accepts_campaign_destinations() {
        let mut flow = Journey {
            config: Some(
                serde_json::from_str(
                    r#"{
				"title":"A", "new_game":"first",
				"levels":{"first":"First","second":"Second"},
				"restored_title":"green","restoration_key":"done"
			}"#,
                )
                .unwrap(),
            ),
            title: true,
            ..Default::default()
        };
        let save = Checkpoint::decode(br#"{"version":1,"scene":"second","values":{"done":1}}"#, 1)
            .unwrap();
        let before = save.encode().unwrap();
        flow.inspect(&save).unwrap();
        assert_eq!(flow.saved(), Some("Second"));
        assert!(flow.restored && flow.title());
        assert_eq!(save.encode().unwrap(), before);
        let retry = Checkpoint::decode(br#"{"version":1,"scene":"retry","values":{}}"#, 1).unwrap();
        assert!(flow.inspect(&retry).is_err());
        assert_eq!(flow.saved(), Some("Second"));
        let fresh = Checkpoint::decode(br#"{"version":1,"scene":"first","values":{}}"#, 1).unwrap();
        flow.inspect(&fresh).unwrap();
        assert!(!flow.restored);
    }
}

#[cfg(test)]
#[path = "campaign_walk.rs"]
mod campaign_walk;
