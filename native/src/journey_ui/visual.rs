use super::{Journey, JourneyUi, Panel};
use ab_glyph::{Font, FontArc, PxScale, ScaleFont, point};
use renderer::{
    WindowRenderer,
    ui::{ScreenCanvas as Canvas, bitmap_font_pixels},
    vulkan::{ModelPushConstants, RenderObject, VulkanMaterial, VulkanMesh},
};
use std::sync::Arc;

type Color = [f32; 3];
const GOLD: Color = [0.98, 0.69, 0.27];
const WHITE: Color = [1., 0.93, 0.77];
const MUTED: Color = [0.46, 0.56, 0.67];
const NAVY: Color = [0.008, 0.017, 0.038];
const W: f32 = 1024.;
pub(super) const SLIDER_X: f32 = 688.;
pub(super) const SLIDER_W: f32 = 200.;
pub(super) struct Graphics {
    menu: VulkanMaterial,
    hud: VulkanMaterial,
    mesh: VulkanMesh,
    glyphs: Vec<Glyph>,
}
#[derive(Default)]
struct Glyph {
    advance: f32,
    dx: f32,
    dy: f32,
    w: f32,
    h: f32,
    uv: [f32; 4],
}

fn atlas() -> (Vec<u8>, Vec<Glyph>) {
    let mut pixels = vec![0u8; 1024 * 1024 * 4];
    for x in 0..256 {
        pixels[x * 4..x * 4 + 4].copy_from_slice(&[255, 255, 255, x as u8]);
    }
    let mut glyphs = Vec::new();
    for (i, fonts) in [
        [
            "C:/Windows/Fonts/segoeui.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ],
        [
            "C:/Windows/Fonts/georgia.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
        ],
    ]
    .iter()
    .enumerate()
    {
        let font = fonts
            .iter()
            .find_map(|p| FontArc::try_from_vec(std::fs::read(p).ok()?).ok());
        let bitmap = bitmap_font_pixels();
        for c in 32u8..=126 {
            let idx = glyphs.len();
            let x = idx % 16 * 64 + 2;
            let y = idx / 16 * 80 + 3;
            let mut g = Glyph::default();
            if let Some(font) = &font {
                let scaled = font.as_scaled(PxScale::from(60.));
                let id = scaled.glyph_id(c as char);
                g.advance = scaled.h_advance(id);
                if let Some(shape) =
                    font.outline_glyph(id.with_scale_and_position(60., point(0., 0.)))
                {
                    let b = shape.px_bounds();
                    g.dx = b.min.x;
                    g.dy = b.min.y;
                    g.w = b.width().min(60.);
                    g.h = b.height().min(76.);
                    shape.draw(|u, v, a| {
                        if u < 60 && v < 76 {
                            let p = ((v as usize + y) * 1024 + x + u as usize) * 4;
                            pixels[p..p + 4].copy_from_slice(&[255, 255, 255, (a * 255.) as u8]);
                        }
                    });
                }
            } else {
                g.advance = 36.;
                g.dy = -42.;
                g.w = 30.;
                g.h = 42.;
                for v in 0..42 {
                    for u in 0..30 {
                        let off =
                            ((c as usize / 16 * 8 + v / 6) * 128 + c as usize % 16 * 8 + u / 6) * 4;
                        let p = ((v + y) * 1024 + x + u) * 4;
                        pixels[p..p + 4].copy_from_slice(&bitmap[off..off + 4]);
                    }
                }
            }
            g.uv = [
                x as f32 / W,
                y as f32 / W,
                (x as f32 + g.w) / W,
                (y as f32 + g.h) / W,
            ];
            glyphs.push(g);
        }
        debug_assert_eq!(glyphs.len(), 95 * (i + 1));
    }
    (pixels, glyphs)
}
struct Painter<'a> {
    canvas: &'a mut Canvas,
    glyphs: &'a [Glyph],
}
impl Painter<'_> {
    fn rect(&mut self, r: [f32; 4], color: Color, opacity: u8) {
        let u = (opacity as f32 + 0.5) / W;
        self.canvas.quad(r, [u, 0.5 / W, u, 0.5 / W], color)
    }
    fn diamond(&mut self, x: f32, y: f32, r: f32, color: Color) {
        self.canvas.push_quad(
            [[x, y - r], [x + r, y], [x, y + r], [x - r, y]],
            [[255.5 / W, 0.5 / W]; 4],
            [color; 4],
        );
    }
    fn label(
        &mut self,
        pos: [f32; 2],
        s: &str,
        size: f32,
        width: f32,
        color: Color,
        heading: bool,
    ) {
        let [mut x, y] = pos;
        let index = |b: u8| {
            (if (32..=126).contains(&b) { b } else { b'?' } - 32) as usize
                + usize::from(heading) * 95
        };
        let len = s
            .bytes()
            .map(|c| self.glyphs[index(c)].advance)
            .sum::<f32>();
        let scale = (size / 60.).min(width / len.max(1.));
        for c in s.bytes() {
            let g = &self.glyphs[index(c)];
            if g.w > 0. {
                self.canvas.quad(
                    [x + scale * g.dx, y + scale * g.dy, g.w * scale, g.h * scale],
                    g.uv,
                    color,
                );
            }
            x += scale * g.advance;
        }
    }
}
impl JourneyUi {
    pub fn prepare<'a>(
        &'a mut self,
        renderer: &WindowRenderer,
        f: &Journey,
        rect: [u32; 4],
        mut canvas: Canvas,
    ) -> Result<Vec<RenderObject<'a>>, String> {
        self.sync(f);
        self.viewport = rect;
        let menu = f.title() || f.paused() || f.loading().is_some();
        if self.graphics.is_none() {
            let (pixels, glyphs) = atlas();
            let texture = renderer
                .upload_rgba8(1024, 1024, &pixels)
                .map_err(|e| e.to_string())?;
            let bitmap = renderer
                .upload_rgba8(128, 64, &bitmap_font_pixels())
                .map_err(|e| e.to_string())?;
            self.graphics = Some(Graphics {
                menu: VulkanMaterial::new(Arc::new(texture), true, [1.; 4]),
                hud: VulkanMaterial::new(Arc::new(bitmap), true, [1.; 4]),
                mesh: renderer.create_dynamic_mesh(16384, 24576)?,
                glyphs,
            });
        }
        if menu {
            let mut paint = Painter {
                canvas: &mut canvas,
                glyphs: &self.graphics.as_ref().unwrap().glyphs,
            };
            self.buttons = self.paint(&mut paint, f);
        }
        if canvas.indices().is_empty() {
            return Ok(Vec::new());
        }
        let gpu = self.graphics.as_mut().unwrap();
        renderer.write_dynamic_mesh(&mut gpu.mesh, canvas.vertices(), canvas.indices())?;
        if !menu {
            return Ok(vec![
                RenderObject::new(&gpu.mesh, &gpu.hud, ModelPushConstants::identity())
                    .screen_space(),
            ]);
        }
        // Keep painter order. Screen UI multiplies texture alpha by the batch tint.
        let mut objects = Vec::new();
        let vertices = canvas.vertices();
        let mut start = 0;
        while start < vertices.len() {
            let [r, g, b] = vertices[start].normal;
            let mut end = start + 4;
            while end < vertices.len() && vertices[end].normal == [r, g, b] {
                end += 4;
            }
            let range = (start as u32 / 4 * 6)..(end as u32 / 4 * 6);
            objects.extend(
                RenderObject::new(&gpu.mesh, &gpu.menu, ModelPushConstants::identity())
                    .screen_ui()
                    .with_tint([r, g, b, 1.])
                    .with_index_range(range),
            );
            start = end;
        }
        Ok(objects)
    }
}

impl JourneyUi {
    fn paint(&self, p: &mut Painter<'_>, f: &Journey) -> Vec<[f32; 4]> {
        let mut buttons = Vec::new();
        let size = if self.settings.large { 36. } else { 29. };
        let full = [0., 0., 1280., 720.];
        if let Some(name) = f.loading() {
            p.rect(full, NAVY, 255);
            let clock = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs_f64();
            for i in 0..12 {
                let a = (clock * 2. + (i as f64) * std::f64::consts::TAU / 12.) as f32;
                p.diamond(
                    640. + 46. * a.sin(),
                    311. + 46. * a.cos(),
                    2. + i as f32 * 0.4,
                    GOLD,
                );
            }
            p.diamond(640., 311., 16., WHITE);
            p.label([588., 420.], "LOADING", 27., 110., GOLD, false);
            p.label([536., 468.], name, size, 240., WHITE, true);
            return buttons;
        }
        if !f.title() || self.panel != Panel::Root {
            p.rect(full, NAVY, 130);
        }
        let settings = self.panel == Panel::Settings;
        let (left, width) = if settings {
            (228., 824.)
        } else if self.panel == Panel::Confirm {
            (304., 672.)
        } else {
            (48., 478.)
        };
        let top = if self.panel == Panel::Confirm {
            158.
        } else {
            41.
        };
        let bottom = 720. - top;
        p.rect([left, top, width, bottom - top], NAVY, 224);
        p.rect([left + 8., top + 8., width - 16., 1.], GOLD, 135);
        p.rect([left + 8., bottom - 9., width - 16., 1.], GOLD, 135);
        for x in [left + 8., left + width - 8.] {
            for y in [top + 8., bottom - 9.] {
                p.diamond(x, y, 4., GOLD);
            }
        }
        let x = left + 48.;
        let (labels, start, step): (&[&str], f32, f32) = match self.panel {
            Panel::Root => {
                if f.title() {
                    let (a, b) = self
                        .title
                        .rsplit_once(' ')
                        .unwrap_or(("", self.title.as_str()));
                    p.label([x, 148.], &a.to_uppercase(), 38., width - 96., GOLD, true);
                    p.label([x, 222.], &b.to_uppercase(), 80., width - 96., WHITE, true);
                } else {
                    p.label([x, 200.], "Paused", 78., width - 96., WHITE, true);
                }
                p.rect([x, 258., width - 96., 1.], GOLD, 160);
                if let Some(rgb)=f.flower.filter(|_|f.title()){
                    for i in 0..6 {
                        let a=std::f32::consts::TAU*i as f32/6.;
                        p.diamond(left+width*0.5+10.*a.cos(),258.+10.*a.sin(),7.,rgb);
                    }
                    p.diamond(left+width*0.5,258.,6.,GOLD);
                }else{p.diamond(left + width * 0.5, 258., 7., GOLD);}
                if f.title() {
                    (
                        &["Start Game", "Load Last Journey", "Settings", "Exit"],
                        291.,
                        79.,
                    )
                } else {
                    (
                        &["Resume", "Reset Level", "Settings", "Exit to Main Menu"],
                        291.,
                        79.,
                    )
                }
            }
            Panel::Settings => {
                p.label([x, 112.], "Settings", 56., width - 96., WHITE, true);
                if f.vegetation().is_some() {
                    (
                        &[
                            "Sound",
                            "Brightness",
                            "Mouse sensitivity",
                            "Reduce camera motion",
                            "Larger interface and text",
                            "Sprint",
                            "Crouch",
                            "Graphics preset",
                            "Back",
                        ],
                        130.,
                        56.,
                    )
                } else {
                    (
                        &[
                            "Sound",
                            "Brightness",
                            "Mouse sensitivity",
                            "Reduce camera motion",
                            "Larger interface and text",
                            "Sprint",
                            "Crouch",
                            "Back",
                        ],
                        133.,
                        64.,
                    )
                }
            }
            Panel::Confirm => {
                let action = if f.title() {
                    "Start Game"
                } else if self.returning {
                    "Exit to Main Menu"
                } else {
                    "Reset Level"
                };
                p.label([x, 240.], action, 51., width - 96., GOLD, true);
                p.label(
                    [x, 302.],
                    if f.title() {
                        "Start over and replace your saved game?"
                    } else {
                        "Changes since the last save will be lost."
                    },
                    size,
                    width - 96.,
                    WHITE,
                    false,
                );
                let list: &[&str] = if f.title() {
                    &["Cancel", "Start Game"]
                } else if self.returning {
                    &["Cancel", "Exit to Main Menu"]
                } else {
                    &["Cancel", "Reset Level"]
                };
                (list, 350., 78.)
            }
        };
        for (i, label) in labels.iter().enumerate() {
            let y = start + i as f32 * step;
            let h = step - 5.;
            let hit = [left + 20., y, width - 40., h];
            let enabled = self.enabled(f, i);
            let selected = enabled && i == self.focus;
            buttons.push(if enabled { hit } else { [-100., -100., 0., 0.] });
            if selected {
                p.rect(hit, GOLD, 198);
                p.rect(
                    [hit[0] + 1.5, y + 1.5, hit[2] - 3., h - 3.],
                    [0.018, 0.052, 0.099],
                    255,
                );
                p.diamond(x - 9., y + h * 0.5, 6., GOLD);
            }
            let load = f.title() && self.panel == Panel::Root && i == 1;
            let baseline = y + h * 0.5 + size * 0.3 - if load { 11. } else { 0. };
            p.label(
                [x + 13., baseline],
                label,
                size,
                if settings { 378. } else { width - 105. },
                if selected {
                    GOLD
                } else if enabled {
                    WHITE
                } else {
                    MUTED
                },
                false,
            );
            if load {
                p.label(
                    [x + 13., baseline + 24.],
                    f.saved().unwrap_or("No saved game"),
                    size * 0.68,
                    width - 110.,
                    MUTED,
                    false,
                );
            }
            if settings && i < 3 {
                let pct = self.settings.sliders()[i];
                let fill = SLIDER_W * f32::from(pct) * 0.01;
                p.rect([SLIDER_X, y + 28., SLIDER_W, 4.], MUTED, 190);
                p.rect([SLIDER_X, y + 28., fill, 4.], GOLD, 255);
                p.diamond(SLIDER_X + fill, y + 30., 8., WHITE);
                p.label(
                    [915., baseline],
                    &format!("{pct}%"),
                    size,
                    86.,
                    WHITE,
                    false,
                );
            } else if settings && i == 7 && f.vegetation().is_some() {
                let value = if self.settings.low_graphics {
                    "Low"
                } else {
                    "Standard"
                };
                p.label([800., baseline], value, size, 194., WHITE, false);
            } else if settings && i < 7 {
                let yes = self.settings.flags()[i - 3];
                let value = match (i >= 5, yes) {
                    (true, true) => "Toggle",
                    (true, false) => "Hold",
                    (false, true) => "On",
                    _ => "Off",
                };
                p.label([865., baseline], value, size, 128., WHITE, false);
            }
        }
        let msg = if self.unsaved {
            Some("Could not save settings")
        } else {
            f.error()
        };
        if let Some(s) = msg {
            p.label(
                [x, bottom - 20.],
                &s.chars().take(64).collect::<String>(),
                22.,
                width - 96.,
                GOLD,
                false,
            );
        }
        buttons
    }
}
