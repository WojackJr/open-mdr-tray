use crate::i18n::L10n;
use crate::icon::load_window_icon;
use crate::ipc::{IpcRequest, IpcResponse, send_ipc};
use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke, Vec2};
use mdr_bt::{AppConfig, DeviceView, LanguagePref};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tandem_wire::{AutoPowerOffDelay, EqPresetId};

const BG_CANVAS: Color32 = Color32::from_rgb(13, 17, 26);
const BG_CARD: Color32 = Color32::from_rgb(22, 29, 43);
const BG_ELEVATED: Color32 = Color32::from_rgb(30, 40, 58);
const BORDER_SUBTLE: Color32 = Color32::from_rgb(44, 58, 82);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 249);
const TEXT_MUTED: Color32 = Color32::from_rgb(148, 163, 184);
const ACCENT_CYAN: Color32 = Color32::from_rgb(56, 189, 248);
const ACCENT_CYAN_DIM: Color32 = Color32::from_rgb(24, 72, 104);
const ACCENT_GREEN: Color32 = Color32::from_rgb(52, 211, 153);
const ACCENT_AMBER: Color32 = Color32::from_rgb(251, 191, 36);
const ACCENT_RED: Color32 = Color32::from_rgb(248, 113, 113);

struct WindowState {
    view: Option<DeviceView>,
    error: Option<String>,
    pending_bands: Vec<u8>,
    last_slider_change: Option<Instant>,
    dirty_eq: bool,
    language_pref: LanguagePref,
}

pub fn run_window() -> Result<(), eframe::Error> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");

    let cfg = AppConfig::load();
    let shared = Arc::new(Mutex::new(WindowState {
        view: None,
        error: None,
        pending_bands: Vec::new(),
        last_slider_change: None,
        dirty_eq: false,
        language_pref: cfg.language,
    }));

    fetch_state_sync(&rt, &shared);

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Open MDR Control")
        .with_inner_size([520.0, 690.0])
        .with_min_inner_size([440.0, 540.0]);
    if let Some(icon) = load_window_icon() {
        viewport = viewport.with_icon(Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Open MDR Control",
        options,
        Box::new(move |cc| {
            apply_theme(&cc.egui_ctx);
            Ok(Box::new(HeadsetApp {
                rt,
                shared,
                last_poll: Instant::now(),
            }))
        }),
    )
}

fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_CANVAS;
    visuals.window_fill = BG_CANVAS;
    visuals.extreme_bg_color = Color32::from_rgb(10, 14, 22);
    visuals.faint_bg_color = BG_ELEVATED;

    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);

    visuals.widgets.inactive.bg_fill = BG_ELEVATED;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(41, 55, 80);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT_CYAN);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = ACCENT_CYAN_DIM;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, ACCENT_CYAN);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    visuals.selection.bg_fill = ACCENT_CYAN_DIM;
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_CYAN);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    ctx.set_style(style);
}

fn styled_card(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(BG_CARD)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(14))
        .show(ui, add_contents);
}

fn pill_badge(ui: &mut egui::Ui, text: &str, fill: Color32, fg: Color32) {
    egui::Frame::new()
        .fill(fill)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.5).strong().color(fg));
        });
}

fn toggle_switch(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let desired_size = Vec2::new(42.0, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let bg = if *on {
            ACCENT_CYAN
        } else {
            Color32::from_rgb(51, 65, 85)
        };
        let radius = rect.height() * 0.5;
        ui.painter().rect_filled(rect, radius, bg);
        let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let center = egui::pos2(circle_x, rect.center().y);
        ui.painter()
            .circle_filled(center, radius - 3.0, Color32::WHITE);
    }
    response
}

fn battery_color(pct: u8) -> Color32 {
    if pct <= 20 {
        ACCENT_RED
    } else if pct <= 40 {
        ACCENT_AMBER
    } else {
        ACCENT_GREEN
    }
}

fn draw_headphone_badge(ui: &mut egui::Ui, connected: bool) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(40.0, 40.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(10), BG_ELEVATED);
    p.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, if connected { ACCENT_CYAN } else { BORDER_SUBTLE }),
        egui::StrokeKind::Inside,
    );
    let c = rect.center();
    let fg = if connected { TEXT_PRIMARY } else { TEXT_MUTED };
    // Minimal vector headphone arc + earcups
    let pts: Vec<egui::Pos2> = (0..=16)
        .map(|i| {
            let t = std::f32::consts::PI * (i as f32 / 16.0);
            egui::pos2(c.x - 10.0 * t.cos(), c.y + 1.0 - 11.0 * t.sin())
        })
        .collect();
    p.add(egui::Shape::line(pts, Stroke::new(2.6_f32, fg)));
    p.rect_filled(
        egui::Rect::from_center_size(egui::pos2(c.x - 10.0, c.y + 5.0), Vec2::new(5.5, 11.0)),
        CornerRadius::same(2),
        fg,
    );
    p.rect_filled(
        egui::Rect::from_center_size(egui::pos2(c.x + 10.0, c.y + 5.0), Vec2::new(5.5, 11.0)),
        CornerRadius::same(2),
        fg,
    );
    if connected {
        p.line_segment(
            [egui::pos2(c.x - 3.0, c.y + 8.0), egui::pos2(c.x - 3.0, c.y + 1.0)],
            Stroke::new(2.2_f32, ACCENT_CYAN),
        );
        p.line_segment(
            [egui::pos2(c.x, c.y + 8.0), egui::pos2(c.x, c.y - 2.0)],
            Stroke::new(2.2_f32, ACCENT_CYAN),
        );
        p.line_segment(
            [egui::pos2(c.x + 3.0, c.y + 8.0), egui::pos2(c.x + 3.0, c.y + 3.0)],
            Stroke::new(2.2_f32, ACCENT_CYAN),
        );
    }
}

fn short_band_label(raw: &str) -> String {
    match raw {
        "Clear Bass" => "Bass".to_string(),
        "400 Hz" => "400".to_string(),
        "1000 Hz" => "1k".to_string(),
        "2500 Hz" => "2.5k".to_string(),
        "6300 Hz" => "6.3k".to_string(),
        "16000 Hz" => "16k".to_string(),
        other => other.replace(" Hz", ""),
    }
}

fn fetch_state_sync(rt: &tokio::runtime::Runtime, shared: &Arc<Mutex<WindowState>>) {
    let res = rt.block_on(send_ipc(&IpcRequest::GetState));
    let mut g = shared.lock().unwrap();
    match res {
        Ok(IpcResponse::State(v)) => {
            g.language_pref = LanguagePref::from_code(&v.language);
            if !g.dirty_eq
                && let Some(eq) = &v.eq
            {
                g.pending_bands = eq.bands.clone();
            }
            g.view = Some(v);
            g.error = None;
        }
        Ok(IpcResponse::Err(e)) => g.error = Some(e),
        Ok(IpcResponse::Ok) => {}
        Err(e) => g.error = Some(e),
    }
}

fn send_action(rt: &tokio::runtime::Runtime, shared: &Arc<Mutex<WindowState>>, req: IpcRequest) {
    let shared_clone = Arc::clone(shared);
    rt.spawn(async move {
        let resp = send_ipc(&req).await;
        if let Err(e) | Ok(IpcResponse::Err(e)) = resp {
            shared_clone.lock().unwrap().error = Some(e);
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
        if let Ok(IpcResponse::State(v)) = send_ipc(&IpcRequest::GetState).await {
            let mut g = shared_clone.lock().unwrap();
            g.language_pref = LanguagePref::from_code(&v.language);
            if !g.dirty_eq
                && let Some(eq) = &v.eq
            {
                g.pending_bands = eq.bands.clone();
            }
            g.view = Some(v);
            g.error = None;
        }
    });
}

struct HeadsetApp {
    rt: tokio::runtime::Runtime,
    shared: Arc<Mutex<WindowState>>,
    last_poll: Instant,
}

impl eframe::App for HeadsetApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_poll.elapsed() > Duration::from_secs(2) {
            self.last_poll = Instant::now();
            let shared_clone = Arc::clone(&self.shared);
            self.rt.spawn(async move {
                if let Ok(IpcResponse::State(v)) = send_ipc(&IpcRequest::GetState).await {
                    let mut g = shared_clone.lock().unwrap();
                    g.language_pref = LanguagePref::from_code(&v.language);
                    if !g.dirty_eq
                        && let Some(eq) = &v.eq
                    {
                        g.pending_bands = eq.bands.clone();
                    }
                    g.view = Some(v);
                    g.error = None;
                }
            });
        }

        // Debounced live custom EQ update while dragging sliders.
        {
            let mut g = self.shared.lock().unwrap();
            if g.dirty_eq
                && g.last_slider_change
                    .is_some_and(|t| t.elapsed() >= Duration::from_millis(140))
            {
                let bands = g.pending_bands.clone();
                let preset_id = g
                    .view
                    .as_ref()
                    .and_then(|v| v.eq.as_ref())
                    .map(|eq| {
                        if matches!(eq.preset_id, 0xA0..=0xA5) {
                            eq.preset_id
                        } else {
                            0xA0
                        }
                    })
                    .unwrap_or(0xA0);
                g.dirty_eq = false;
                drop(g);
                send_action(
                    &self.rt,
                    &self.shared,
                    IpcRequest::SetEq { preset_id, bands },
                );
            }
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG_CANVAS).inner_margin(Margin::same(14)))
            .show(ctx, |ui| {
                let snapshot = {
                    let g = self.shared.lock().unwrap();
                    (
                        g.view.clone(),
                        g.error.clone(),
                        g.pending_bands.clone(),
                        g.language_pref,
                    )
                };
                let (view_opt, err_opt, mut pending_bands, lang_pref) = snapshot;
                let l = L10n::from_pref(lang_pref);

                if let Some(err) = err_opt {
                    egui::Frame::new()
                        .fill(Color32::from_rgb(65, 24, 30))
                        .stroke(Stroke::new(1.0_f32, ACCENT_RED))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(err).color(ACCENT_RED).size(12.5));
                        });
                    ui.add_space(6.0);
                }

                // Top Bar with language selector even if disconnected
                let connected = view_opt.as_ref().is_some_and(|v| v.connected);
                styled_card(ui, |ui| {
                    ui.horizontal(|ui| {
                        draw_headphone_badge(ui, connected);
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            if let Some(view) = &view_opt
                                && view.connected
                            {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(&view.name)
                                            .size(18.0)
                                            .strong()
                                            .color(TEXT_PRIMARY),
                                    );
                                    if let Some(codec) = &view.codec {
                                        pill_badge(ui, codec, ACCENT_CYAN_DIM, ACCENT_CYAN);
                                    }
                                });
                                let fw = view.firmware.as_deref().unwrap_or("—");
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} {fw}  •  {}",
                                        l.firmware(),
                                        view.mac
                                    ))
                                    .size(12.0)
                                    .color(TEXT_MUTED),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new(l.app_title())
                                        .size(17.0)
                                        .strong()
                                        .color(TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(if view_opt.is_none() {
                                        l.connecting_daemon()
                                    } else {
                                        l.no_headset_connected()
                                    })
                                    .size(12.0)
                                    .color(TEXT_MUTED),
                                );
                            }
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if connected && ui.button(l.refresh()).clicked() {
                                send_action(&self.rt, &self.shared, IpcRequest::Refresh);
                            }

                            // Compact language toggle pill (EN / ES-LA)
                            let next_lang = if l.is_es() {
                                LanguagePref::En
                            } else {
                                LanguagePref::Es419
                            };
                            let lang_tag = if l.is_es() { "ES-LA" } else { "EN" };
                            if ui
                                .button(egui::RichText::new(lang_tag).size(11.5).strong())
                                .on_hover_text(l.language_menu())
                                .clicked()
                            {
                                self.shared.lock().unwrap().language_pref = next_lang;
                                send_action(
                                    &self.rt,
                                    &self.shared,
                                    IpcRequest::SetLanguage {
                                        code: next_lang.as_code().to_string(),
                                    },
                                );
                            }
                        });
                    });

                    if let Some(view) = &view_opt
                        && view.connected
                    {
                        ui.add_space(10.0);
                        let pct = view.battery_pct.unwrap_or(0);
                        let frac = (pct as f32 / 100.0).clamp(0.0, 1.0);
                        let bar_col = battery_color(pct);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{}: {}",
                                    l.battery(),
                                    l.format_battery_text(&view.battery_text)
                                ))
                                .size(12.5)
                                .strong()
                                .color(TEXT_PRIMARY),
                            );
                        });
                        ui.add_space(3.0);
                        let (bar_rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 8.0),
                            egui::Sense::hover(),
                        );
                        ui.painter()
                            .rect_filled(bar_rect, CornerRadius::same(4), BG_ELEVATED);
                        let mut fill_rect = bar_rect;
                        fill_rect.set_width((bar_rect.width() * frac).max(6.0));
                        ui.painter()
                            .rect_filled(fill_rect, CornerRadius::same(4), bar_col);
                    }
                });

                ui.add_space(10.0);

                let Some(view) = view_opt else {
                    return;
                };

                if !view.connected {
                    styled_card(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(16.0);
                            ui.label(
                                egui::RichText::new(l.turn_on_hint())
                                    .size(13.5)
                                    .color(TEXT_MUTED),
                            );
                            ui.add_space(12.0);
                            if ui.button(l.reconnect_now()).clicked() {
                                send_action(&self.rt, &self.shared, IpcRequest::Reconnect);
                            }
                            ui.add_space(16.0);
                        });
                    });
                    return;
                }

                egui::ScrollArea::vertical().show(ui, |ui| {
                    // Equalizer section with preset pills + vertical 6-band rack
                    if let Some(eq) = &view.eq {
                        styled_card(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(l.equalizer())
                                        .size(15.0)
                                        .strong()
                                        .color(TEXT_PRIMARY),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let max_step = eq.level_steps.saturating_sub(1).max(1);
                                        let center = (max_step / 2) as u8;
                                        if ui.button(l.flatten_eq()).clicked() {
                                            let flat = vec![center; eq.bands.len()];
                                            let mut g = self.shared.lock().unwrap();
                                            g.pending_bands = flat.clone();
                                            g.dirty_eq = false;
                                            drop(g);
                                            send_action(
                                                &self.rt,
                                                &self.shared,
                                                IpcRequest::SetEq {
                                                    preset_id: 0xA0,
                                                    bands: flat,
                                                },
                                            );
                                        }
                                    },
                                );
                            });

                            ui.add_space(8.0);

                            // Preset pills
                            ui.horizontal_wrapped(|ui| {
                                for (pid, pname) in &eq.presets {
                                    let selected = eq.preset_id == *pid;
                                    let preset_enum = EqPresetId::from_byte(*pid);
                                    let label = l.preset_name(preset_enum, pname);
                                    let btn = egui::Button::new(
                                        egui::RichText::new(label).size(12.0).color(if selected {
                                            Color32::WHITE
                                        } else {
                                            TEXT_PRIMARY
                                        }),
                                    )
                                    .fill(if selected { ACCENT_CYAN_DIM } else { BG_ELEVATED })
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        if selected { ACCENT_CYAN } else { BORDER_SUBTLE },
                                    ))
                                    .corner_radius(CornerRadius::same(14));

                                    if ui.add(btn).clicked() {
                                        let send_bands = if matches!(*pid, 0xA0..=0xA5) {
                                            pending_bands.clone()
                                        } else {
                                            Vec::new()
                                        };
                                        send_action(
                                            &self.rt,
                                            &self.shared,
                                            IpcRequest::SetEq {
                                                preset_id: *pid,
                                                bands: send_bands,
                                            },
                                        );
                                    }
                                }
                            });

                            ui.add_space(12.0);

                            // Vertical slider rack
                            let max_step = eq.level_steps.saturating_sub(1).max(1);
                            let center = (max_step / 2) as i32;
                            if pending_bands.len() != eq.bands.len() {
                                pending_bands = eq.bands.clone();
                            }

                            let mut changed = false;
                            let col_count = eq.band_labels.len().max(1);
                            egui::Frame::new()
                                .fill(Color32::from_rgb(16, 22, 33))
                                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(Margin::symmetric(12, 10))
                                .show(ui, |ui| {
                                    ui.columns(col_count, |cols| {
                                        for (i, label) in eq.band_labels.iter().enumerate() {
                                            let col = &mut cols[i];
                                            col.vertical_centered(|ui| {
                                                if let Some(val) = pending_bands.get_mut(i) {
                                                    let mut signed = (*val as i32) - center;
                                                    let val_text = if signed > 0 {
                                                        format!("+{signed}")
                                                    } else {
                                                        format!("{signed}")
                                                    };
                                                    ui.label(
                                                        egui::RichText::new(val_text)
                                                            .size(12.0)
                                                            .strong()
                                                            .color(if signed == 0 {
                                                                TEXT_MUTED
                                                            } else {
                                                                ACCENT_CYAN
                                                            }),
                                                    );
                                                    ui.add_space(4.0);
                                                    ui.style_mut().spacing.slider_width = 115.0;
                                                    let slider = egui::Slider::new(
                                                        &mut signed,
                                                        -center..=center,
                                                    )
                                                    .vertical()
                                                    .show_value(false);
                                                    if ui.add(slider).changed() {
                                                        *val = (signed + center)
                                                            .clamp(0, max_step as i32)
                                                            as u8;
                                                        changed = true;
                                                    }
                                                    ui.add_space(4.0);
                                                    ui.label(
                                                        egui::RichText::new(short_band_label(label))
                                                            .size(11.5)
                                                            .color(TEXT_MUTED),
                                                    );
                                                }
                                            });
                                        }
                                    });
                                });

                            if changed {
                                let mut g = self.shared.lock().unwrap();
                                g.pending_bands = pending_bands.clone();
                                g.last_slider_change = Some(Instant::now());
                                g.dirty_eq = true;
                            }
                        });
                        ui.add_space(10.0);
                    }

                    // Audio & Settings Card
                    styled_card(ui, |ui| {
                        ui.label(
                            egui::RichText::new(l.audio_and_settings())
                                .size(15.0)
                                .strong()
                                .color(TEXT_PRIMARY),
                        );
                        ui.add_space(8.0);

                        if view.dsee_supported {
                            let mut dsee = view.dsee_enabled.unwrap_or(false);
                            ui.horizontal(|ui| {
                                ui.label(l.dsee_label());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if toggle_switch(ui, &mut dsee).changed() {
                                            send_action(
                                                &self.rt,
                                                &self.shared,
                                                IpcRequest::SetDsee { enabled: dsee },
                                            );
                                        }
                                    },
                                );
                            });
                        }

                        if view.connection_mode_supported {
                            let current = view.connection_mode.unwrap_or(0);
                            ui.horizontal(|ui| {
                                ui.label(l.connection_mode_short());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        for code in [1u8, 0u8] {
                                            let active = current == code;
                                            let btn = egui::Button::new(
                                                egui::RichText::new(
                                                    l.connection_priority_short(code),
                                                )
                                                .size(12.0),
                                            )
                                            .fill(if active {
                                                ACCENT_CYAN_DIM
                                            } else {
                                                BG_ELEVATED
                                            })
                                            .stroke(Stroke::new(
                                                1.0_f32,
                                                if active { ACCENT_CYAN } else { BORDER_SUBTLE },
                                            ));
                                            if ui.add(btn).clicked() {
                                                send_action(
                                                    &self.rt,
                                                    &self.shared,
                                                    IpcRequest::SetConnectionMode {
                                                        priority: code,
                                                    },
                                                );
                                            }
                                        }
                                    },
                                );
                            });
                        }

                        if view.ncasm_supported {
                            let mut nc_on = view
                                .ncasm_mode
                                .as_deref()
                                .is_some_and(|m| m != "Off");
                            ui.horizontal(|ui| {
                                ui.label(format!(
                                    "{} ({})",
                                    l.noise_control(),
                                    view.ncasm_mode.as_deref().unwrap_or("Off")
                                ));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if toggle_switch(ui, &mut nc_on).changed() {
                                            send_action(
                                                &self.rt,
                                                &self.shared,
                                                IpcRequest::SetNcAsmOnOff { enabled: nc_on },
                                            );
                                        }
                                    },
                                );
                            });
                        }

                        if view.auto_power_off_supported {
                            let delays = [
                                AutoPowerOffDelay::Minutes5,
                                AutoPowerOffDelay::Minutes15,
                                AutoPowerOffDelay::Minutes30,
                                AutoPowerOffDelay::Minutes60,
                                AutoPowerOffDelay::Minutes180,
                                AutoPowerOffDelay::Disabled,
                            ];
                            let cur = view
                                .auto_power_off
                                .map(AutoPowerOffDelay::from_byte)
                                .unwrap_or(AutoPowerOffDelay::Minutes15);
                            ui.horizontal(|ui| {
                                ui.label(l.auto_power_off());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        egui::ComboBox::from_id_salt("auto_power_off_combo")
                                            .selected_text(l.auto_power_off_delay(cur))
                                            .show_ui(ui, |ui| {
                                                for d in delays {
                                                    if ui
                                                        .selectable_label(
                                                            cur == d,
                                                            l.auto_power_off_delay(d),
                                                        )
                                                        .clicked()
                                                    {
                                                        send_action(
                                                            &self.rt,
                                                            &self.shared,
                                                            IpcRequest::SetAutoPowerOff {
                                                                delay: d.as_byte(),
                                                            },
                                                        );
                                                    }
                                                }
                                            });
                                    },
                                );
                            });
                        }

                        for gs in &view.general_settings {
                            if let Some(enabled) = gs.enabled {
                                let mut val = enabled;
                                ui.horizontal(|ui| {
                                    ui.label(l.general_setting_label(&gs.title));
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if toggle_switch(ui, &mut val).changed() {
                                                send_action(
                                                    &self.rt,
                                                    &self.shared,
                                                    IpcRequest::SetGeneralBool {
                                                        inquired_type: gs.inquired_type,
                                                        enabled: val,
                                                    },
                                                );
                                            }
                                        },
                                    );
                                });
                            }
                        }
                    });

                    // Multipoint Devices Card
                    if !view.peers.is_empty() {
                        ui.add_space(10.0);
                        styled_card(ui, |ui| {
                            ui.label(
                                egui::RichText::new(l.paired_multipoint_heading())
                                    .size(15.0)
                                    .strong()
                                    .color(TEXT_PRIMARY),
                            );
                            ui.add_space(8.0);

                            for peer in &view.peers {
                                egui::Frame::new()
                                    .fill(Color32::from_rgb(16, 22, 33))
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        if peer.is_playback_focus {
                                            ACCENT_CYAN
                                        } else {
                                            BORDER_SUBTLE
                                        },
                                    ))
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(Margin::symmetric(10, 8))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let (dot_col, status_text) = if peer.is_playback_focus {
                                                (ACCENT_GREEN, l.status_playing())
                                            } else if peer.connected_slot != 0 {
                                                (ACCENT_CYAN, l.status_connected())
                                            } else {
                                                (TEXT_MUTED, l.status_paired())
                                            };

                                            let (dot_rect, _) = ui.allocate_exact_size(
                                                Vec2::new(10.0, 10.0),
                                                egui::Sense::hover(),
                                            );
                                            ui.painter().circle_filled(
                                                dot_rect.center(),
                                                4.5,
                                                dot_col,
                                            );

                                            ui.vertical(|ui| {
                                                ui.label(
                                                    egui::RichText::new(&peer.name)
                                                        .strong()
                                                        .size(13.0)
                                                        .color(TEXT_PRIMARY),
                                                );
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{status_text}  •  {}",
                                                        peer.mac
                                                    ))
                                                    .size(11.0)
                                                    .color(TEXT_MUTED),
                                                );
                                            });

                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if peer.connected_slot != 0 {
                                                        if ui.button(l.disconnect()).clicked() {
                                                            send_action(
                                                                &self.rt,
                                                                &self.shared,
                                                                IpcRequest::ControlPeer {
                                                                    action: 0,
                                                                    mac: peer.mac.clone(),
                                                                },
                                                            );
                                                        }
                                                        if !peer.is_playback_focus
                                                            && ui
                                                                .add(
                                                                    egui::Button::new(l.play_here())
                                                                        .fill(ACCENT_CYAN_DIM)
                                                                        .stroke(Stroke::new(
                                                                            1.0_f32,
                                                                            ACCENT_CYAN,
                                                                        )),
                                                                )
                                                                .clicked()
                                                        {
                                                            send_action(
                                                                &self.rt,
                                                                &self.shared,
                                                                IpcRequest::SwitchSource {
                                                                    mac: peer.mac.clone(),
                                                                },
                                                            );
                                                        }
                                                    } else if ui.button(l.connect()).clicked() {
                                                        send_action(
                                                            &self.rt,
                                                            &self.shared,
                                                            IpcRequest::ControlPeer {
                                                                action: 1,
                                                                mac: peer.mac.clone(),
                                                            },
                                                        );
                                                    }
                                                },
                                            );
                                        });
                                    });
                            }
                        });
                    }
                });
            });

        ctx.request_repaint_after(Duration::from_millis(250));
    }
}
