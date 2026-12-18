//! LenEditor shared UI (egui), used by the desktop and web apps.

pub mod theme;

use egui::{Color32, ColorImage, TextureHandle, TextureOptions};
use len_core::{History, Registry};
use len_i18n::{I18n, Lang};
use len_photo::{DevelopParam, DevelopSettings};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Library,
    Photo,
    Video,
}

pub struct LenApp {
    i18n: I18n,
    section: Section,
    pro: bool,
    registry: Registry<DevelopSettings>,
    develop: DevelopSettings,
    history: History<DevelopSettings>,
    preview: Option<TextureHandle>,
    preview_for: Option<DevelopSettings>,
    show_before: bool,
    timeline_zoom: f32,
}

impl LenApp {
    pub fn new(cc: &eframe::CreationContext<'_>, lang: Lang) -> Self {
        theme::apply(&cc.egui_ctx);
        let mut registry = Registry::new();
        len_photo::register(&mut registry);
        Self {
            i18n: I18n::new(lang),
            section: Section::Photo,
            pro: false,
            registry,
            develop: DevelopSettings::default(),
            history: History::new(),
            preview: None,
            preview_for: None,
            show_before: false,
            timeline_zoom: 1.0,
        }
    }

    fn t(&self, key: &str) -> String {
        self.i18n.tr(key)
    }

    fn undo(&mut self) {
        self.history.undo(&mut self.develop);
    }

    fn redo(&mut self) {
        let _ = self.history.redo(&mut self.develop);
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.strong(self.t("app-name"));
            ui.separator();
            for (s, key) in [
                (Section::Library, "section-library"),
                (Section::Photo, "section-photo"),
                (Section::Video, "section-video"),
            ] {
                let label = self.t(key);
                ui.selectable_value(&mut self.section, s, label);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut lang = self.i18n.lang();
                egui::ComboBox::from_id_salt("lang")
                    .selected_text(lang.native_name())
                    .show_ui(ui, |ui| {
                        for l in Lang::ALL {
                            ui.selectable_value(&mut lang, l, l.native_name());
                        }
                    });
                self.i18n.set_lang(lang);
                let (simple, pro) = (self.t("mode-simple"), self.t("mode-pro"));
                ui.selectable_value(&mut self.pro, true, pro);
                ui.selectable_value(&mut self.pro, false, simple);
                ui.separator();
                let redo = self.t("action-redo");
                if ui
                    .add_enabled(self.history.can_redo(), egui::Button::new(redo))
                    .clicked()
                {
                    self.redo();
                }
                let undo = self.t("action-undo");
                if ui
                    .add_enabled(self.history.can_undo(), egui::Button::new(undo))
                    .clicked()
                {
                    self.undo();
                }
            });
        });
    }

    fn photo_tools(&mut self, ui: &mut egui::Ui) {
        for p in DevelopParam::ALL {
            let label = self.t(p.label_key());
            let (lo, hi) = p.range();
            let mut v = p.get(&self.develop);
            ui.label(label);
            let resp = ui.add(egui::Slider::new(&mut v, lo..=hi));
            if resp.drag_started() {
                self.history.begin_gesture();
            }
            if resp.changed()
                && let Ok(cmd) = self.registry.build(p.command_id(), &serde_value(v))
            {
                let _ = self.history.execute(&mut self.develop, cmd);
            }
            if resp.drag_stopped() {
                self.history.end_gesture();
            }
            if resp.double_clicked()
                && let Ok(cmd) = self.registry.build(p.command_id(), &serde_value(0.0))
            {
                let _ = self.history.execute(&mut self.develop, cmd);
            }
        }
        ui.separator();
        let label = self.t("before-after");
        ui.checkbox(&mut self.show_before, label);
        if self.pro {
            ui.separator();
            ui.strong(self.t("history-title"));
            let entries = self.history.entries();
            if entries.is_empty() {
                ui.weak(self.t("history-empty"));
            }
            for e in entries.iter().rev().take(30) {
                ui.label(self.t(e.label_key));
            }
        }
    }

    fn photo_preview(&mut self, ui: &mut egui::Ui) {
        let settings = if self.show_before {
            DevelopSettings::default()
        } else {
            self.develop
        };
        if self.preview_for != Some(settings) {
            let img = render_demo(&settings, 480, 320);
            match &mut self.preview {
                Some(t) => t.set(img, TextureOptions::LINEAR),
                None => {
                    self.preview = Some(ui.ctx().load_texture(
                        "preview",
                        img,
                        TextureOptions::LINEAR,
                    ))
                }
            }
            self.preview_for = Some(settings);
        }
        if let Some(t) = &self.preview {
            let avail = ui.available_size();
            let aspect = 480.0 / 320.0;
            let w = avail.x.min(avail.y * aspect);
            ui.centered_and_justified(|ui| ui.image((t.id(), egui::vec2(w, w / aspect))));
        }
    }

    fn video_view(&mut self, ui: &mut egui::Ui) {
        ui.weak(self.t("video-empty"));
        ui.add_space(8.0);
        ui.strong(self.t("timeline-title"));
        ui.add(
            egui::Slider::new(&mut self.timeline_zoom, 0.25..=4.0)
                .logarithmic(true)
                .show_value(false),
        );
        egui::ScrollArea::horizontal().show(ui, |ui| {
            let w = 2400.0 * self.timeline_zoom;
            let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 64.0), egui::Sense::drag());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 4.0, theme::BG);
            for i in 0..12 {
                let x0 = rect.left() + i as f32 * 200.0 * self.timeline_zoom;
                let clip = egui::Rect::from_min_size(
                    egui::pos2(x0 + 2.0, rect.top() + 8.0),
                    egui::vec2(196.0 * self.timeline_zoom, 48.0),
                );
                painter.rect_filled(
                    clip,
                    4.0,
                    theme::ACCENT.gamma_multiply(0.25 + 0.05 * (i % 4) as f32),
                );
            }
        });
    }
}

fn serde_value(v: f32) -> serde_json::Value {
    serde_json::json!({ "value": v })
}

/// Procedural demo image (no bundled media), developed with the CPU reference.
fn render_demo(s: &DevelopSettings, w: usize, h: usize) -> ColorImage {
    let mut px = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let lin = [
                0.02 + 0.5 * u * u,
                0.05 + 0.3 * (1.0 - v),
                0.08 + 0.4 * v * (1.0 - u),
            ];
            let o = len_photo::develop_pixel(s, lin);
            px.push(Color32::from_rgb(enc(o[0]), enc(o[1]), enc(o[2])));
        }
    }
    ColorImage::new([w, h], px)
}

/// Linear → sRGB 8-bit.
fn enc(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let s = if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0 + 0.5) as u8
}

impl eframe::App for LenApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let (z, shift_z, y) = ctx.input(|i| {
            (
                i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Z),
                i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::Z),
                i.modifiers.command && i.key_pressed(egui::Key::Y),
            )
        });
        if z {
            self.undo();
        }
        if shift_z || y {
            self.redo();
        }
        egui::Panel::top("top").show(ui, |ui| self.top_bar(ui));
        match self.section {
            Section::Library => {
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.centered_and_justified(|ui| ui.weak(self.t("library-empty")));
                });
            }
            Section::Photo => {
                egui::Panel::right("tools")
                    .resizable(true)
                    .default_size(260.0)
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical().show(ui, |ui| self.photo_tools(ui));
                    });
                egui::CentralPanel::default().show(ui, |ui| self.photo_preview(ui));
            }
            Section::Video => {
                egui::CentralPanel::default().show(ui, |ui| self.video_view(ui));
            }
        }
    }
}
