use eframe::egui::{self, CornerRadius, Rect, RichText, Stroke};

use crate::anim::AnimState;
use crate::camera::{BoardCamera, BoardLayout};
use crate::game::{Board, BoardConfig, GameStatus, Preset, RevealOutcome};
use crate::scores::PlayerPrefs;
use crate::theme::Palette;
use crate::ui::{self, BoardAction};

const STORAGE_KEY: &str = "sapper_prefs_v1";

pub struct SapperApp {
    preset: Preset,
    custom_rows: usize,
    custom_cols: usize,
    custom_mines: usize,
    board: Board,
    prefs: PlayerPrefs,
    anim: AnimState,
    camera: BoardCamera,
    last_canvas_rect: Option<Rect>,
    new_record: bool,
}

impl SapperApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let prefs = cc
            .storage
            .and_then(|s| s.get_string(STORAGE_KEY))
            .map(|raw| PlayerPrefs::from_json(&raw))
            .unwrap_or_default();

        let preset = Preset::Beginner;
        let board = Board::new(BoardConfig::from_preset(preset));
        Palette::for_mode(prefs.dark_mode).apply_visuals(&cc.egui_ctx);

        Self {
            preset,
            custom_rows: 12,
            custom_cols: 12,
            custom_mines: 20,
            board,
            prefs,
            anim: AnimState::default(),
            camera: BoardCamera::default(),
            last_canvas_rect: None,
            new_record: false,
        }
    }

    fn active_config(&self) -> BoardConfig {
        match self.preset {
            Preset::Custom => {
                BoardConfig::sanitized(self.custom_rows, self.custom_cols, self.custom_mines)
            }
            other => BoardConfig::from_preset(other),
        }
    }

    fn restart(&mut self) {
        self.board = Board::new(self.active_config());
        self.anim.clear_tiles();
        self.new_record = false;
    }

    fn select_preset(&mut self, preset: Preset) {
        self.preset = preset;
        self.camera.reset();
        self.restart();
    }

    fn zoom_by(&mut self, factor: f32) {
        if let Some(rect) = self.last_canvas_rect {
            let center = rect.center();
            self.camera.zoom_at(center, center, factor);
            self.camera
                .clamp_pan(rect, self.board.config.rows, self.board.config.cols);
        } else {
            self.camera.zoom =
                (self.camera.zoom * factor).clamp(crate::camera::MIN_ZOOM, crate::camera::MAX_ZOOM);
        }
    }

    fn apply_outcome(&mut self, out: RevealOutcome, layout: &BoardLayout, now: f64) {
        for (pr, pc) in out.revealed_positions {
            let dist = self.board.cell(pr, pc).reveal_distance;
            self.anim.schedule_reveal((pr, pc), now, dist);
        }
        if let Some((mr, mc)) = out.hit_mine {
            let pos = layout.cell_rect(mr, mc).center();
            self.anim.spawn_burst(
                [pos.x, pos.y],
                36,
                &[
                    [247, 118, 142, 255],
                    [255, 158, 100, 255],
                    [255, 224, 130, 255],
                ],
                fastrand::u64(..),
            );
        }
        if out.won {
            self.new_record = self
                .prefs
                .record_time(self.preset, self.board.elapsed_secs());
            let c_pos = layout.outer_rect.center();
            self.anim.spawn_burst(
                [c_pos.x, c_pos.y],
                64,
                &[
                    [115, 218, 202, 255],
                    [122, 162, 247, 255],
                    [158, 206, 106, 255],
                    [247, 118, 142, 255],
                ],
                fastrand::u64(..),
            );
        }
    }
}

impl eframe::App for SapperApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string(STORAGE_KEY, self.prefs.to_json());
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let palette = Palette::for_mode(self.prefs.dark_mode);
        palette.apply_visuals(&ctx);

        let typing = ctx.egui_wants_keyboard_input();
        let (r_pressed, num_preset, t_pressed, zoom_dir, reset_view, now, dt) = ctx.input(|i| {
            let preset = if typing {
                None
            } else if i.key_pressed(egui::Key::Num1) {
                Some(Preset::Beginner)
            } else if i.key_pressed(egui::Key::Num2) {
                Some(Preset::Intermediate)
            } else if i.key_pressed(egui::Key::Num3) {
                Some(Preset::Expert)
            } else {
                None
            };
            let zoom_dir = if typing {
                0
            } else if i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals) {
                1
            } else if i.key_pressed(egui::Key::Minus) {
                -1
            } else {
                0
            };
            let reset_view = !typing
                && (i.key_pressed(egui::Key::Num0)
                    || i.key_pressed(egui::Key::C)
                    || i.key_pressed(egui::Key::Home));
            (
                !typing && i.key_pressed(egui::Key::R),
                preset,
                !typing && i.key_pressed(egui::Key::T),
                zoom_dir,
                reset_view,
                i.time,
                i.unstable_dt,
            )
        });

        if r_pressed {
            self.restart();
        } else if let Some(preset) = num_preset {
            self.select_preset(preset);
        } else if t_pressed {
            self.prefs.dark_mode = !self.prefs.dark_mode;
        }
        if zoom_dir > 0 {
            self.zoom_by(1.2);
        } else if zoom_dir < 0 {
            self.zoom_by(1.0 / 1.2);
        }
        if reset_view {
            self.camera.reset();
        }

        self.anim.step(dt);

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(palette.bg).inner_margin(16.0))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    egui::Frame::NONE
                        .fill(palette.card_bg)
                        .corner_radius(CornerRadius::same(12))
                        .stroke(Stroke::new(1.0, palette.cell_border))
                        .inner_margin(egui::Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                for (p, label) in [
                                    (Preset::Beginner, "9×9"),
                                    (Preset::Intermediate, "16×16"),
                                    (Preset::Expert, "30×16"),
                                    (Preset::Custom, "Своя"),
                                ] {
                                    let selected = self.preset == p;
                                    if ui.selectable_label(selected, label).clicked() {
                                        self.select_preset(p);
                                    }
                                }
                                ui.separator();
                                if ui.button("−").on_hover_text("Уменьшить (−)").clicked() {
                                    self.zoom_by(1.0 / 1.2);
                                }
                                let zoom_pct = (self.camera.zoom * 100.0).round() as i32;
                                if ui
                                    .button(format!("{zoom_pct}%"))
                                    .on_hover_text("Сбросить масштаб и центр (0 / C)")
                                    .clicked()
                                {
                                    self.camera.reset();
                                }
                                if ui.button("+").on_hover_text("Увеличить (+)").clicked() {
                                    self.zoom_by(1.2);
                                }
                                ui.separator();
                                let theme_label = if self.prefs.dark_mode {
                                    "Светлая (T)"
                                } else {
                                    "Тёмная (T)"
                                };
                                if ui.button(theme_label).clicked() {
                                    self.prefs.dark_mode = !self.prefs.dark_mode;
                                }
                            });
                        });

                    if self.preset == Preset::Custom {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label("Строки:");
                            ui.add(egui::DragValue::new(&mut self.custom_rows).range(5..=30));
                            ui.label("Столбцы:");
                            ui.add(egui::DragValue::new(&mut self.custom_cols).range(5..=40));
                            let max_m = self.custom_rows * self.custom_cols - 1;
                            self.custom_mines = self.custom_mines.clamp(1, max_m);
                            ui.label("Мины:");
                            ui.add(egui::DragValue::new(&mut self.custom_mines).range(1..=max_m));
                            if ui.button("Применить").clicked() {
                                self.camera.reset();
                                self.restart();
                            }
                        });
                    }

                    ui.add_space(10.0);

                    egui::Frame::NONE
                        .fill(palette.card_bg)
                        .corner_radius(CornerRadius::same(12))
                        .stroke(Stroke::new(1.0, palette.cell_border))
                        .inner_margin(egui::Margin::symmetric(16, 10))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "Мины: {:03}",
                                        self.board.mines_remaining()
                                    ))
                                    .monospace()
                                    .size(16.0)
                                    .color(palette.flag_red),
                                );
                                ui.add_space(14.0);

                                let status_text = match self.board.status {
                                    GameStatus::Ready | GameStatus::Playing => "Заново (R)",
                                    GameStatus::Won => "Победа! (R)",
                                    GameStatus::Lost => "Бум! (R)",
                                };
                                if ui.button(RichText::new(status_text).strong()).clicked() {
                                    self.restart();
                                }

                                ui.add_space(14.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Время: {:05.1}с",
                                        self.board.elapsed_secs()
                                    ))
                                    .monospace()
                                    .size(16.0)
                                    .color(palette.accent),
                                );

                                if let Some(best) = self.prefs.best_for(self.preset) {
                                    ui.add_space(10.0);
                                    let best_color = if self.new_record {
                                        palette.win_glow
                                    } else {
                                        palette.text_muted
                                    };
                                    ui.label(
                                        RichText::new(format!("Рекорд: {best:.1}с"))
                                            .size(13.0)
                                            .color(best_color),
                                    );
                                }
                            });
                        });

                    ui.add_space(10.0);

                    let (actions, layout, canvas_rect) = ui::draw_board(
                        ui,
                        &self.board,
                        &palette,
                        &self.anim,
                        &mut self.camera,
                        now,
                    );
                    self.last_canvas_rect = Some(canvas_rect);

                    for action in actions {
                        match action {
                            BoardAction::Reveal(r, c) => {
                                let out = self.board.reveal(r, c);
                                self.apply_outcome(out, &layout, now);
                            }
                            BoardAction::Flag(r, c) => {
                                self.board.toggle_flag(r, c);
                            }
                            BoardAction::Chord(r, c) => {
                                let out = self.board.chord(r, c);
                                self.apply_outcome(out, &layout, now);
                            }
                        }
                    }

                    ui::draw_particles(ui, canvas_rect, &self.anim);
                });
            });

        if self.board.status == GameStatus::Playing || self.anim.is_active(now) {
            ctx.request_repaint();
        }
    }
}
