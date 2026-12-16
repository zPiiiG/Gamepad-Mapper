//! Interfaccia grafica.

use crate::config::{self, Action, CloseAction, Config, KEYS, PadInput, StickMode, ThemeChoice};
use crate::input::{self, LiveState, PadInfo, Shared};
use crate::pad_model::PadModel;
use crate::tray::TrayRequests;
use egui::{
    Align2, Color32, FontId, Id, Modal, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, vec2,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread::JoinHandle;

const ACCENT: Color32 = Color32::from_rgb(112, 92, 255);
const GREEN: Color32 = Color32::from_rgb(67, 181, 94);

pub struct MapperApp {
    shared: Arc<Shared>,
    cfg: Config,
    saved_cfg: Config,
    live: LiveState,
    /// Ingresso del pad a cui si sta assegnando un tasto.
    capture: Option<PadInput>,
    capture_mods: egui::Modifiers,
    close_dialog: bool,
    remember_choice: bool,
    allow_close: bool,
    tray: Option<tray_icon::TrayIcon>,
    tray_req: Arc<TrayRequests>,
    tray_error: Option<String>,
    thread: Option<JoinHandle<()>>,
    /// Immagini dei controller già caricate come texture.
    pad_textures: HashMap<&'static str, egui::TextureHandle>,
}

enum CloseChoice {
    Tray,
    Exit,
    Cancel,
}

impl MapperApp {
    pub fn new(cc: &eframe::CreationContext<'_>, cfg: Config) -> Self {
        let ctx = cc.egui_ctx.clone();
        apply_theme(&ctx, cfg.theme);
        ctx.all_styles_mut(|s| {
            s.spacing.item_spacing = vec2(8.0, 6.0);
            s.spacing.button_padding = vec2(10.0, 4.0);
        });

        let shared = Shared::new(cfg.clone());
        let thread = input::spawn(shared.clone(), ctx.clone());

        let tray_req = Arc::new(TrayRequests::default());
        let (tray, tray_error) = create_tray(&ctx, &tray_req);

        Self {
            shared,
            saved_cfg: cfg.clone(),
            cfg,
            live: LiveState::default(),
            capture: None,
            capture_mods: Default::default(),
            close_dialog: false,
            remember_choice: false,
            allow_close: false,
            tray,
            tray_req,
            tray_error,
            thread: Some(thread),
            pad_textures: HashMap::new(),
        }
    }

    fn show_window(&mut self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }

    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        if self.tray.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        } else {
            // Senza tray (es. Linux) ci si limita a ridurre a icona.
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
    }

    /// Salva, rilascia i tasti ancora premuti e rimuove l'icona dalla tray.
    fn shutdown(&mut self) {
        config::save(&self.cfg);
        self.shared.quit.store(true, Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        self.tray.take();
    }

    fn quit_now(&mut self) -> ! {
        self.shutdown();
        std::process::exit(0);
    }

    fn sync_config(&mut self, ctx: &egui::Context) {
        if self.cfg != *self.shared.config.lock().unwrap() {
            *self.shared.config.lock().unwrap() = self.cfg.clone();
        }
        // Salva su disco solo a interazione finita (non a ogni frame di trascinamento).
        let dragging = ctx.input(|i| i.pointer.any_down());
        if !dragging && self.cfg != self.saved_cfg {
            config::save(&self.cfg);
            self.saved_cfg = self.cfg.clone();
        }
    }

    fn start_capture(&mut self, ctx: &egui::Context, input: PadInput) {
        self.capture = Some(input);
        self.capture_mods = ctx.input(|i| i.modifiers);
        self.shared.suspend.store(true, Ordering::SeqCst);
    }

    fn end_capture(&mut self, result: Option<Action>) {
        if let (Some(input), Some(action)) = (self.capture, result) {
            self.cfg.mappings.insert(input, action);
        }
        self.capture = None;
        self.shared.suspend.store(false, Ordering::SeqCst);
    }

    // -------------------------------------------------------------------
    // Sezioni dell'interfaccia

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("🎮 Gamepad Mapper").size(20.0).strong());
            ui.add_space(12.0);

            let selected = *self.shared.selected_pad.lock().unwrap();
            let mut sel = selected;
            let text = match selected.and_then(|id| self.live.pads.iter().find(|p| p.id == id)) {
                Some(p) => p.name.clone(),
                None => "Automatico (primo collegato)".to_owned(),
            };
            ui.label("Controller:");
            egui::ComboBox::from_id_salt("pad_select")
                .selected_text(text)
                .width(240.0)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut sel, None, "Automatico (primo collegato)");
                    for p in &self.live.pads {
                        ui.selectable_value(
                            &mut sel,
                            Some(p.id),
                            format!("{} (#{})", p.name, p.id),
                        );
                    }
                });
            if sel != selected {
                *self.shared.selected_pad.lock().unwrap() = sel;
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (icon, next) = match self.cfg.theme {
                    ThemeChoice::Dark => ("☀ Tema chiaro", ThemeChoice::Light),
                    ThemeChoice::Light => ("🌙 Tema scuro", ThemeChoice::Dark),
                };
                if ui
                    .button(icon)
                    .on_hover_text("Cambia tra modalità chiara e scura")
                    .clicked()
                {
                    self.cfg.theme = next;
                    apply_theme(ui.ctx(), next);
                }
                ui.separator();
                let label = if self.cfg.mapping_enabled {
                    RichText::new("● Mappatura attiva").color(GREEN)
                } else {
                    RichText::new("○ Mappatura in pausa").weak()
                };
                ui.toggle_value(&mut self.cfg.mapping_enabled, label)
                    .on_hover_text("Attiva/disattiva l'invio dei tasti al PC");
            });
        });
    }

    /// Texture dell'immagine del controller (caricata la prima volta che serve).
    fn pad_texture(&mut self, ctx: &egui::Context, model: PadModel, dark: bool) -> egui::TextureHandle {
        let img = model.image(dark);
        self.pad_textures
            .entry(img.key)
            .or_insert_with(|| {
                let rgba = image::load_from_memory_with_format(img.png, image::ImageFormat::Png)
                    .expect("immagine del controller non valida")
                    .to_rgba8();
                let size = [rgba.width() as usize, rgba.height() as usize];
                let color = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
                ctx.load_texture(img.key, color, egui::TextureOptions::LINEAR)
            })
            .clone()
    }

    /// Immagine e nome del modello del controller in uso.
    fn pad_picture(&mut self, ui: &mut egui::Ui, pad: &PadInfo) {
        let model = self.cfg.pad_image.unwrap_or(pad.model);
        let tex = self.pad_texture(ui.ctx(), model, ui.visuals().dark_mode);
        let s = tex.resolution_vec2();
        let scale = (ui.available_width().min(340.0) / s.x).min(200.0 / s.y).min(1.0);
        ui.vertical_centered(|ui| {
            ui.add(egui::Image::from_texture(&tex).fit_to_exact_size(s * scale));
            ui.label(RichText::new(model.label()).strong());
            let how = if self.cfg.pad_image.is_some() {
                "Immagine scelta nelle Impostazioni"
            } else {
                "Riconosciuto automaticamente"
            };
            ui.label(RichText::new(how).small().weak());
        });
    }

    fn side_panel(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        let active_pad = self
            .live
            .active
            .and_then(|id| self.live.pads.iter().find(|p| p.id == id))
            .cloned();
        match &active_pad {
            Some(p) => {
                ui.label(RichText::new(format!("✔ {}", p.name)).color(GREEN).strong());
                ui.add_space(4.0);
                self.pad_picture(ui, p);
            }
            None => {
                ui.label(RichText::new("Nessun gamepad rilevato").strong());
                ui.label(
                    RichText::new("Collega un controller: verrà riconosciuto automaticamente.")
                        .weak(),
                );
            }
        }
        if let Some(err) = &self.live.error {
            ui.colored_label(Color32::from_rgb(229, 57, 53), err);
        }
        ui.add_space(8.0);

        let threshold = self.cfg.trigger_threshold;
        let xbox = active_pad
            .as_ref()
            .is_some_and(|p| self.cfg.pad_image.unwrap_or(p.model).xbox_layout());
        if xbox {
            draw_xbox(ui, &self.live, threshold);
        } else {
            draw_pad(ui, &self.live, threshold);
        }
        ui.label(
            RichText::new(format!(
                "I grilletti si riempiono in base a quanto li premi; il segno a lato è la soglia di attivazione ({:.0}%).",
                threshold * 100.0
            ))
            .small()
            .weak(),
        );

        ui.add_space(10.0);
        ui.heading("Stick analogici");
        ui.horizontal(|ui| {
            stick_readout(ui, "Sinistro", self.live.left_stick);
            ui.add_space(16.0);
            stick_readout(ui, "Destro", self.live.right_stick);
        });

        ui.add_space(10.0);
        let last = self.live.last_input.map(|p| p.label()).unwrap_or("—");
        ui.label(format!("Ultimo tasto premuto: {last}"));
    }

    fn mapping_section(
        &mut self,
        ui: &mut egui::Ui,
        title: &str,
        inputs: &[PadInput],
        enabled: bool,
    ) {
        ui.add_space(4.0);
        ui.label(RichText::new(title).heading());
        ui.add_enabled_ui(enabled, |ui| {
            egui::Grid::new(title)
                .num_columns(4)
                .striped(true)
                .spacing([14.0, 6.0])
                .min_col_width(40.0)
                .show(ui, |ui| {
                    for &input in inputs {
                        self.mapping_row(ui, input);
                        ui.end_row();
                    }
                });
        });
    }

    fn mapping_row(&mut self, ui: &mut egui::Ui, input: PadInput) {
        let i = input.index();
        let active = self.live.active_inputs[i];
        let value = self.live.values[i];

        // Colonna 1: indicatore + nome
        ui.horizontal(|ui| {
            ui.set_min_width(185.0);
            let (rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
            let fill = if active {
                GREEN
            } else if value > 0.0 {
                GREEN.gamma_multiply(0.25 + value * 0.5)
            } else {
                ui.visuals().widgets.inactive.bg_fill
            };
            ui.painter().circle_filled(rect.center(), 5.5, fill);
            let text = RichText::new(input.label());
            ui.label(if active { text.strong() } else { text });
        });

        // Colonna 2: azione assegnata
        let current = self.cfg.action(input);
        let mut chosen = current;
        egui::ComboBox::from_id_salt(("action", i))
            .selected_text(current.label())
            .width(190.0)
            .height(360.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut chosen, Action::None, Action::None.label());
                ui.separator();
                for a in Action::MOUSE {
                    ui.selectable_value(&mut chosen, a, a.label());
                }
                ui.separator();
                for (vk, _) in KEYS.iter() {
                    let a = Action::Key(*vk);
                    ui.selectable_value(&mut chosen, a, a.label());
                }
            });
        if chosen != current {
            self.cfg.mappings.insert(input, chosen);
        }

        // Colonna 3: assegna premendo un tasto
        if ui
            .button("⌨ Assegna…")
            .on_hover_text("Premi il tasto della tastiera o del mouse da associare")
            .clicked()
        {
            let ctx = ui.ctx().clone();
            self.start_capture(&ctx, input);
        }

        // Colonna 4: cancella
        if ui
            .add_enabled(current != Action::None, egui::Button::new("✖"))
            .on_hover_text("Rimuovi assegnazione")
            .clicked()
        {
            self.cfg.mappings.insert(input, Action::None);
        }
    }

    fn stick_header(ui: &mut egui::Ui, id: &str, mode: &mut StickMode) {
        ui.horizontal(|ui| {
            ui.label("Modalità:");
            egui::ComboBox::from_id_salt(id)
                .selected_text(mode.label())
                .show_ui(ui, |ui| {
                    for m in StickMode::ALL {
                        ui.selectable_value(mode, m, m.label());
                    }
                });
        });
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        egui::CollapsingHeader::new(RichText::new("⚙ Impostazioni").heading())
            .default_open(false)
            .show(ui, |ui| {
                egui::Grid::new("settings_grid")
                    .num_columns(2)
                    .spacing([14.0, 8.0])
                    .show(ui, |ui| {
                        ui.label("Soglia grilletti");
                        ui.add(
                            egui::Slider::new(&mut self.cfg.trigger_threshold, 0.05..=0.95)
                                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                        );
                        ui.end_row();

                        ui.label("Zona morta stick");
                        ui.add(
                            egui::Slider::new(&mut self.cfg.stick_deadzone, 0.0..=0.6)
                                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                        );
                        ui.end_row();

                        ui.label("Velocità mouse");
                        ui.add(
                            egui::Slider::new(&mut self.cfg.mouse_speed, 100.0..=3000.0)
                                .suffix(" px/s"),
                        );
                        ui.end_row();

                        ui.label("Velocità rotella");
                        ui.add(
                            egui::Slider::new(&mut self.cfg.scroll_speed, 2.0..=40.0)
                                .suffix(" scatti/s"),
                        );
                        ui.end_row();

                        ui.label("Immagine del controller");
                        let auto = "Automatica";
                        egui::ComboBox::from_id_salt("pad_image")
                            .selected_text(self.cfg.pad_image.map_or(auto, |m| m.label()))
                            .show_ui(ui, |ui| {
                                ui.selectable_value(&mut self.cfg.pad_image, None, auto);
                                for m in PadModel::ALL {
                                    ui.selectable_value(&mut self.cfg.pad_image, Some(m), m.label());
                                }
                            })
                            .response
                            .on_hover_text(
                                "Con XInput Windows non sempre dice che pad è collegato: \
                                 se l'immagine è sbagliata sceglila qui.",
                            );
                        ui.end_row();

                        ui.label("Alla chiusura (X)");
                        egui::ComboBox::from_id_salt("close_action")
                            .selected_text(self.cfg.close_action.label())
                            .show_ui(ui, |ui| {
                                for c in CloseAction::ALL {
                                    ui.selectable_value(&mut self.cfg.close_action, c, c.label());
                                }
                            });
                        ui.end_row();
                    });

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button("↺ Ripristina mappature predefinite").clicked() {
                        let def = Config::default();
                        self.cfg.mappings = def.mappings;
                        self.cfg.left_stick = def.left_stick;
                        self.cfg.right_stick = def.right_stick;
                    }
                });
                ui.label(
                    RichText::new(format!(
                        "File di configurazione: {}",
                        config::config_path().display()
                    ))
                    .small()
                    .weak(),
                );
                if let Some(e) = &self.tray_error {
                    ui.colored_label(
                        Color32::from_rgb(229, 57, 53),
                        format!("Tray non disponibile: {e}"),
                    );
                }
            });
    }

    // -------------------------------------------------------------------
    // Finestre di dialogo

    fn capture_dialog(&mut self, ctx: &egui::Context) {
        let Some(input) = self.capture else { return };

        // Tasti premuti sulla tastiera.
        let mut result: Option<Action> = None;
        let (events, mods) = ctx.input(|i| (i.events.clone(), i.modifiers));
        for ev in &events {
            if let egui::Event::Key {
                key, pressed: true, ..
            } = ev
                && let Some(vk) = config::vk_from_egui(*key)
            {
                result = Some(Action::Key(vk));
            }
        }
        // I modificatori non generano eventi "Key": si osserva il loro cambiamento.
        if result.is_none() {
            let prev = self.capture_mods;
            if mods.shift && !prev.shift {
                result = Some(Action::Key(config::VK_LSHIFT));
            } else if mods.ctrl && !prev.ctrl {
                result = Some(Action::Key(config::VK_LCONTROL));
            } else if mods.alt && !prev.alt {
                result = Some(Action::Key(config::VK_LMENU));
            }
        }
        self.capture_mods = mods;

        let mut cancel = false;
        let mut clear = false;
        let modal = Modal::new(Id::unique("capture_modal")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.heading(format!("Assegna: {}", input.label()));
            ui.add_space(6.0);
            ui.label("Premi un tasto sulla tastiera…");
            ui.label("…oppure clicca nel riquadro con il pulsante del mouse da usare:");
            ui.add_space(4.0);

            let (rect, resp) = ui.allocate_exact_size(vec2(380.0, 70.0), Sense::click());
            let hovered = resp.hovered();
            let v = ui.visuals();
            ui.painter().rect_filled(rect, 8.0, v.extreme_bg_color);
            ui.painter().rect_stroke(
                rect,
                8.0,
                Stroke::new(
                    if hovered { 2.0 } else { 1.0 },
                    if hovered { ACCENT } else { v.weak_text_color() },
                ),
                StrokeKind::Inside,
            );
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                "🖱 Clicca qui (sinistro, destro o centrale)",
                FontId::proportional(14.0),
                v.text_color(),
            );
            if resp.clicked() {
                result = Some(Action::MouseLeft);
            } else if resp.secondary_clicked() {
                result = Some(Action::MouseRight);
            } else if resp.middle_clicked() {
                result = Some(Action::MouseMiddle);
            }

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Nessuna azione").clicked() {
                    clear = true;
                }
                if ui.button("Annulla").clicked() {
                    cancel = true;
                }
            });
        });

        if result.is_some() {
            self.end_capture(result);
        } else if clear {
            self.end_capture(Some(Action::None));
        } else if cancel
            || (modal.should_close() && !ctx.input(|i| i.key_pressed(egui::Key::Escape)))
        {
            self.end_capture(None);
        }
    }

    fn close_dialog(&mut self, ctx: &egui::Context) {
        if !self.close_dialog {
            return;
        }
        let mut choice: Option<CloseChoice> = None;
        let has_tray = self.tray.is_some();
        let modal = Modal::new(Id::unique("close_modal")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.heading("Chiudere Gamepad Mapper?");
            ui.add_space(6.0);
            if has_tray {
                ui.label("Vuoi ridurre il programma a icona nell'area di notifica (tray)?");
                ui.label(
                    RichText::new("Nella tray le mappature restano attive. Riaprilo con doppio click sull'icona o con tasto destro → Apri.")
                        .weak(),
                );
            } else {
                ui.label("Vuoi ridurre a icona il programma invece di chiuderlo?");
            }
            ui.add_space(6.0);
            ui.checkbox(&mut self.remember_choice, "Ricorda la scelta (modificabile in Impostazioni)");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let label = if has_tray { "Riduci nella tray" } else { "Riduci a icona" };
                if ui.add(egui::Button::new(RichText::new(label).strong()).fill(ACCENT.gamma_multiply(0.6))).clicked() {
                    choice = Some(CloseChoice::Tray);
                }
                if ui.button("Chiudi il programma").clicked() {
                    choice = Some(CloseChoice::Exit);
                }
                if ui.button("Annulla").clicked() {
                    choice = Some(CloseChoice::Cancel);
                }
            });
        });
        if modal.should_close() && choice.is_none() {
            choice = Some(CloseChoice::Cancel);
        }

        match choice {
            Some(CloseChoice::Tray) => {
                if self.remember_choice {
                    self.cfg.close_action = CloseAction::Tray;
                }
                self.close_dialog = false;
                self.hide_to_tray(ctx);
            }
            Some(CloseChoice::Exit) => {
                if self.remember_choice {
                    self.cfg.close_action = CloseAction::Exit;
                }
                self.close_dialog = false;
                self.allow_close = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            Some(CloseChoice::Cancel) => self.close_dialog = false,
            None => {}
        }
    }
}

impl eframe::App for MapperApp {
    /// Chiamato anche quando la finestra è nascosta nella tray.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.tray_req.quit.swap(false, Ordering::SeqCst) {
            self.quit_now();
        }
        if self.tray_req.show.swap(false, Ordering::SeqCst) {
            self.show_window(ctx);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.live = self.shared.live.lock().unwrap().clone();

        // Click sulla X della finestra.
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close {
            match self.cfg.close_action {
                CloseAction::Ask => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    self.close_dialog = true;
                }
                CloseAction::Tray => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                    self.hide_to_tray(&ctx);
                }
                CloseAction::Exit => self.allow_close = true,
            }
        }

        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.add_space(6.0);
            self.top_bar(ui);
            ui.add_space(6.0);
        });

        egui::Panel::left("side")
            .resizable(false)
            .exact_size(380.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("side_scroll")
                    .show(ui, |ui| {
                        self.side_panel(ui);
                    });
            });

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("main_scroll")
                .show(ui, |ui| {
                    ui.add_space(4.0);
                    self.mapping_section(ui, "Pulsanti frontali", &PadInput::FACE, true);
                    ui.separator();
                    self.mapping_section(ui, "Dorsali e grilletti", &PadInput::SHOULDERS, true);
                    ui.separator();
                    self.mapping_section(ui, "Menu e pressione stick", &PadInput::MENU, true);
                    ui.separator();
                    self.mapping_section(ui, "Croce direzionale", &PadInput::DPAD, true);
                    ui.separator();

                    ui.label(RichText::new("Stick sinistro").heading());
                    Self::stick_header(ui, "lstick_mode", &mut self.cfg.left_stick);
                    let keys = self.cfg.left_stick == StickMode::Keys;
                    self.mapping_section(
                        ui,
                        "Direzioni stick sinistro",
                        &PadInput::LEFT_STICK,
                        keys,
                    );
                    ui.separator();

                    ui.label(RichText::new("Stick destro").heading());
                    Self::stick_header(ui, "rstick_mode", &mut self.cfg.right_stick);
                    let keys = self.cfg.right_stick == StickMode::Keys;
                    self.mapping_section(
                        ui,
                        "Direzioni stick destro",
                        &PadInput::RIGHT_STICK,
                        keys,
                    );
                    ui.separator();

                    self.settings(ui);
                    ui.add_space(12.0);
                });
        });

        self.capture_dialog(&ctx);
        self.close_dialog(&ctx);
        self.sync_config(&ctx);
    }

    fn on_exit(&mut self) {
        self.shutdown();
    }
}

fn apply_theme(ctx: &egui::Context, theme: ThemeChoice) {
    ctx.set_theme(match theme {
        ThemeChoice::Dark => egui::Theme::Dark,
        ThemeChoice::Light => egui::Theme::Light,
    });
}

fn create_tray(
    ctx: &egui::Context,
    req: &Arc<TrayRequests>,
) -> (Option<tray_icon::TrayIcon>, Option<String>) {
    if cfg!(target_os = "linux") {
        // Su Linux la tray richiede un loop GTK separato: non supportata qui.
        return (
            None,
            Some("non supportata su Linux in questa versione".into()),
        );
    }
    match crate::tray::create(ctx.clone(), req.clone()) {
        Ok(t) => (Some(t), None),
        Err(e) => (None, Some(e)),
    }
}

// ---------------------------------------------------------------------------
// Disegni

struct Palette {
    fill: Color32,
    outline: Color32,
    shadow: Color32,
    ink: Color32,
    part: Color32,
    text: Color32,
}

fn palette(ui: &egui::Ui) -> Palette {
    let text = ui.visuals().strong_text_color();
    if ui.visuals().dark_mode {
        Palette {
            fill: Color32::from_rgb(44, 48, 58),
            outline: Color32::from_rgb(88, 108, 140),
            shadow: Color32::from_rgb(32, 36, 46),
            ink: Color32::from_rgb(222, 226, 234),
            part: Color32::from_rgb(58, 64, 78),
            text,
        }
    } else {
        Palette {
            fill: Color32::from_rgb(250, 251, 254),
            outline: Color32::from_rgb(196, 214, 234),
            shadow: Color32::from_rgb(226, 234, 246),
            ink: Color32::from_rgb(28, 30, 36),
            part: Color32::from_rgb(238, 242, 249),
            text,
        }
    }
}

/// Coordinate del disegno (larghezza logica 400) → coordinate dello schermo.
struct Canvas {
    origin: Pos2,
    s: f32,
}

impl Canvas {
    fn p(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.s
    }
    fn rect(&self, cx: f32, cy: f32, w: f32, h: f32) -> Rect {
        Rect::from_center_size(self.p(cx, cy), vec2(w, h) * self.s)
    }
    fn l(&self, v: f32) -> f32 {
        v * self.s
    }
}

/// Grilletto: la forma si riempie dal basso in base alla pressione.
/// `side` = -1 per quello sinistro, +1 per quello destro (lato del segno di soglia).
#[expect(clippy::too_many_arguments)]
fn draw_trigger(
    painter: &egui::Painter,
    rect: Rect,
    rounding: f32,
    value: f32,
    threshold: f32,
    active: bool,
    side: f32,
    pal: &Palette,
) {
    painter.rect_filled(rect, rounding, pal.part);
    if value > 0.0 {
        let top = rect.bottom() - rect.height() * value;
        let clip = Rect::from_min_max(Pos2::new(rect.left() - 1.0, top), rect.max + vec2(1.0, 1.0));
        let clip = clip.intersect(painter.clip_rect());
        let color = if active { GREEN } else { ACCENT };
        painter
            .with_clip_rect(clip)
            .rect_filled(rect, rounding, color);
    }
    painter.rect_stroke(
        rect,
        rounding,
        Stroke::new(1.8, pal.ink),
        StrokeKind::Inside,
    );

    // Segno della soglia di attivazione, all'esterno della forma.
    let ty = rect.bottom() - rect.height() * threshold;
    let x0 = if side < 0.0 {
        rect.left() - 3.0
    } else {
        rect.right() + 3.0
    };
    painter.line_segment(
        [Pos2::new(x0, ty), Pos2::new(x0 + side * 7.0, ty)],
        Stroke::new(2.0, pal.outline),
    );
}

fn trigger_label(
    painter: &egui::Painter,
    pos: Pos2,
    name: &str,
    value: f32,
    active: bool,
    pal: &Palette,
) {
    painter.text(
        pos,
        Align2::CENTER_CENTER,
        format!("{name} {:.0}%", value * 100.0),
        FontId::proportional(12.0),
        if active { GREEN } else { pal.text },
    );
}

fn ellipse_points(c: &Canvas, cx: f32, cy: f32, rx: f32, ry: f32, angle_deg: f32) -> Vec<Pos2> {
    let a = angle_deg.to_radians();
    (0..48)
        .map(|i| {
            let t = i as f32 / 48.0 * std::f32::consts::TAU;
            let (x, y) = (rx * t.cos(), ry * t.sin());
            c.p(
                cx + x * a.cos() - y * a.sin(),
                cy + x * a.sin() + y * a.cos(),
            )
        })
        .collect()
}

fn stick_readout(ui: &mut egui::Ui, name: &str, (x, y): (f32, f32)) {
    ui.vertical(|ui| {
        ui.label(RichText::new(name).strong());
        ui.label(RichText::new(format!("X {:+.2}", x)).monospace());
        ui.label(RichText::new(format!("Y {:+.2}", y)).monospace());
    });
}

/// Controller in stile Xbox, disegnato a linee come un'illustrazione.
fn draw_xbox(ui: &mut egui::Ui, live: &LiveState, threshold: f32) {
    let w = ui.available_width().min(360.0);
    let s = w / 400.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, 352.0 * s), Sense::hover());
    let painter = ui.painter_at(rect);
    let pal = palette(ui);
    let c = Canvas {
        origin: rect.min,
        s,
    };
    let val = |p: PadInput| live.values[p.index()];
    let on = |p: PadInput| live.active_inputs[p.index()];
    let ink = Stroke::new(c.l(2.2).max(1.5), pal.ink);

    // --- Grilletti e dorsali (sopra il corpo)
    for (t, b, x, side) in [
        (PadInput::LT, PadInput::LB, 135.0, -1.0),
        (PadInput::RT, PadInput::RB, 265.0, 1.0),
    ] {
        let tr = c.rect(x, 50.0, 30.0, 46.0);
        draw_trigger(
            &painter,
            tr,
            c.l(13.0),
            val(t),
            threshold,
            on(t),
            side,
            &pal,
        );
        trigger_label(&painter, c.p(x, 12.0), t.short(), val(t), on(t), &pal);
        let br = c.rect(x, 88.0, 36.0, 11.0);
        painter.rect_filled(br, c.l(5.5), if on(b) { ACCENT } else { pal.fill });
        painter.rect_stroke(br, c.l(5.5), ink, StrokeKind::Inside);
    }

    // --- Corpo: pezzi convessi; prima l'ombra, poi i contorni, poi il riempimento.
    let pieces = |dy: f32| -> Vec<Vec<Pos2>> {
        let mut v = vec![
            ellipse_points(&c, 70.0, 248.0 + dy, 40.0, 92.0, 14.0),
            ellipse_points(&c, 330.0, 248.0 + dy, 40.0, 92.0, -14.0),
        ];
        // Parte centrale: rettangolo con angoli arrotondati approssimato a poligono.
        let rr = |x0: f32, y0: f32, x1: f32, y1: f32, r: f32| -> Vec<Pos2> {
            let mut pts = Vec::new();
            let corners = [
                (x1 - r, y0 + r, -90.0f32),
                (x1 - r, y1 - r, 0.0),
                (x0 + r, y1 - r, 90.0),
                (x0 + r, y0 + r, 180.0),
            ];
            for (cx, cy, start) in corners {
                for k in 0..=8 {
                    let a = (start + k as f32 * 90.0 / 8.0).to_radians();
                    pts.push(c.p(cx + r * a.cos(), cy + dy + r * a.sin()));
                }
            }
            pts
        };
        v.push(rr(52.0, 104.0, 348.0, 232.0, 58.0));
        v.push(rr(96.0, 150.0, 304.0, 270.0, 34.0));
        v
    };
    for poly in pieces(10.0) {
        painter.add(egui::Shape::convex_polygon(poly, pal.shadow, Stroke::NONE));
    }
    let body = pieces(0.0);
    for poly in &body {
        painter.add(egui::Shape::convex_polygon(
            poly.clone(),
            Color32::TRANSPARENT,
            Stroke::new(c.l(4.0), pal.outline),
        ));
    }
    for poly in body {
        painter.add(egui::Shape::convex_polygon(poly, pal.fill, Stroke::NONE));
    }
    // Linee decorative tenui.
    let faint = Stroke::new(c.l(1.2), pal.outline.gamma_multiply(0.5));
    painter.line_segment([c.p(46.0, 196.0), c.p(126.0, 262.0)], faint);
    painter.line_segment([c.p(354.0, 196.0), c.p(274.0, 262.0)], faint);

    let ring = |x: f32, y: f32| {
        painter.circle_filled(c.p(x, y), c.l(30.0), pal.fill);
        painter.circle_stroke(c.p(x, y), c.l(30.0), Stroke::new(c.l(2.5), pal.outline));
    };

    // --- Stick
    let stick = |x: f32, y: f32, (sx, sy): (f32, f32), pressed: bool| {
        ring(x, y);
        let center = c.p(x, y) + vec2(sx, -sy) * c.l(9.0);
        painter.circle_filled(center, c.l(21.0), if pressed { ACCENT } else { pal.fill });
        painter.circle_stroke(center, c.l(21.0), ink);
    };
    stick(118.0, 152.0, live.left_stick, on(PadInput::LS));
    stick(250.0, 214.0, live.right_stick, on(PadInput::RS));

    // --- Back / Start
    for (p, x) in [(PadInput::Back, 176.0), (PadInput::Start, 224.0)] {
        painter.circle_filled(
            c.p(x, 152.0),
            c.l(8.0),
            if on(p) { ACCENT } else { pal.fill },
        );
        painter.circle_stroke(c.p(x, 152.0), c.l(8.0), ink);
    }

    // --- Pulsanti frontali
    ring(282.0, 152.0);
    for (p, dx, dy, col) in [
        (PadInput::Y, 0.0, -14.5, Color32::from_rgb(240, 196, 25)),
        (PadInput::A, 0.0, 14.5, Color32::from_rgb(67, 181, 94)),
        (PadInput::X, -14.5, 0.0, Color32::from_rgb(30, 136, 229)),
        (PadInput::B, 14.5, 0.0, Color32::from_rgb(229, 57, 53)),
    ] {
        let pos = c.p(282.0 + dx, 152.0 + dy);
        let r = c.l(9.5);
        painter.circle_filled(pos, r, if on(p) { col } else { pal.fill });
        painter.circle_stroke(pos, r, ink);
        painter.text(
            pos,
            Align2::CENTER_CENTER,
            p.short(),
            FontId::proportional(c.l(11.0).max(8.0)),
            if on(p) { Color32::WHITE } else { col },
        );
    }

    // --- Croce direzionale
    ring(150.0, 214.0);
    for (p, dx, dy, horizontal) in [
        (PadInput::DUp, 0.0, -12.5, false),
        (PadInput::DDown, 0.0, 12.5, false),
        (PadInput::DLeft, -12.5, 0.0, true),
        (PadInput::DRight, 12.5, 0.0, true),
    ] {
        let (rw, rh) = if horizontal {
            (14.0, 11.0)
        } else {
            (11.0, 14.0)
        };
        let r = c.rect(150.0 + dx, 214.0 + dy, rw, rh);
        painter.rect_filled(r, c.l(3.5), if on(p) { ACCENT } else { pal.fill });
        painter.rect_stroke(r, c.l(3.5), ink, StrokeKind::Inside);
    }
}

/// Controller generico (pad non Xbox).
fn draw_pad(ui: &mut egui::Ui, live: &LiveState, threshold: f32) {
    let w = ui.available_width().min(360.0);
    let h = 236.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let painter = ui.painter_at(rect);
    let dark = ui.visuals().dark_mode;
    let pal = palette(ui);

    let body = if dark {
        Color32::from_gray(52)
    } else {
        Color32::from_gray(214)
    };
    let part = if dark {
        Color32::from_gray(78)
    } else {
        Color32::from_gray(176)
    };
    let ink = ui.visuals().strong_text_color();
    let val = |p: PadInput| live.values[p.index()];
    let on = |p: PadInput| live.active_inputs[p.index()];
    let lit = |p: PadInput| if on(p) { ACCENT } else { part };

    let c = Pos2::new(rect.center().x, rect.top() + 124.0);
    let gx = w * 0.28;

    // Grilletti (si riempiono dal basso) e dorsali.
    for (input, bumper, sign) in [
        (PadInput::LT, PadInput::LB, -1.0),
        (PadInput::RT, PadInput::RB, 1.0),
    ] {
        let cx = c.x + sign * gx;
        let t_rect = Rect::from_center_size(Pos2::new(cx, rect.top() + 24.0), vec2(30.0, 34.0));
        draw_trigger(
            &painter,
            t_rect,
            10.0,
            val(input),
            threshold,
            on(input),
            sign,
            &pal,
        );
        trigger_label(
            &painter,
            Pos2::new(cx - sign * 52.0, rect.top() + 24.0),
            input.short(),
            val(input),
            on(input),
            &pal,
        );
        let b_rect = Rect::from_center_size(Pos2::new(cx, rect.top() + 50.0), vec2(w * 0.22, 12.0));
        painter.rect_filled(b_rect, 6.0, lit(bumper));
        painter.text(
            b_rect.center(),
            Align2::CENTER_CENTER,
            bumper.short(),
            FontId::proportional(10.0),
            ink,
        );
    }

    // Corpo.
    painter.circle_filled(Pos2::new(c.x - gx, c.y + 18.0), 64.0, body);
    painter.circle_filled(Pos2::new(c.x + gx, c.y + 18.0), 64.0, body);
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(c.x, c.y - 8.0), vec2(w * 0.62, 110.0)),
        40.0,
        body,
    );

    // Stick.
    let stick = |center: Pos2, (x, y): (f32, f32), pressed: bool| {
        painter.circle_filled(center, 25.0, part);
        painter.circle_stroke(center, 25.0, Stroke::new(1.0, ink.gamma_multiply(0.3)));
        let knob = center + vec2(x, -y) * 13.0;
        painter.circle_filled(knob, 15.0, if pressed { ACCENT } else { body });
        painter.circle_stroke(knob, 15.0, Stroke::new(1.5, ink.gamma_multiply(0.6)));
    };
    stick(
        Pos2::new(c.x - gx, c.y - 8.0),
        live.left_stick,
        on(PadInput::LS),
    );
    stick(
        Pos2::new(c.x + w * 0.13, c.y + 42.0),
        live.right_stick,
        on(PadInput::RS),
    );

    // Croce direzionale.
    let d = Pos2::new(c.x - w * 0.13, c.y + 42.0);
    painter.rect_filled(Rect::from_center_size(d, vec2(16.0, 16.0)), 2.0, part);
    for (p, off) in [
        (PadInput::DUp, vec2(0.0, -16.0)),
        (PadInput::DDown, vec2(0.0, 16.0)),
        (PadInput::DLeft, vec2(-16.0, 0.0)),
        (PadInput::DRight, vec2(16.0, 0.0)),
    ] {
        painter.rect_filled(
            Rect::from_center_size(d + off, vec2(16.0, 16.0)),
            3.0,
            lit(p),
        );
    }

    // Pulsanti frontali.
    let f = Pos2::new(c.x + gx, c.y - 8.0);
    for (p, off, col) in [
        (
            PadInput::Y,
            vec2(0.0, -22.0),
            Color32::from_rgb(240, 196, 25),
        ),
        (PadInput::A, vec2(0.0, 22.0), Color32::from_rgb(67, 181, 94)),
        (
            PadInput::X,
            vec2(-22.0, 0.0),
            Color32::from_rgb(30, 136, 229),
        ),
        (PadInput::B, vec2(22.0, 0.0), Color32::from_rgb(229, 57, 53)),
    ] {
        let pos = f + off;
        if on(p) {
            painter.circle_filled(pos, 15.0, col.gamma_multiply(0.35));
            painter.circle_filled(pos, 12.0, col);
        } else {
            painter.circle_filled(
                pos,
                12.0,
                col.gamma_multiply(if dark { 0.35 } else { 0.55 }),
            );
        }
        painter.text(
            pos,
            Align2::CENTER_CENTER,
            p.short(),
            FontId::proportional(12.0),
            Color32::WHITE,
        );
    }

    // Back / Start / Guide.
    for (p, off) in [(PadInput::Back, -30.0), (PadInput::Start, 30.0)] {
        let r = Rect::from_center_size(Pos2::new(c.x + off, c.y - 14.0), vec2(22.0, 10.0));
        painter.rect_filled(r, 5.0, lit(p));
    }
    painter.circle_filled(Pos2::new(c.x, c.y - 42.0), 10.0, lit(PadInput::Guide));
}
