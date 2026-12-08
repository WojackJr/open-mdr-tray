use crate::i18n::L10n;
use crate::icon::load_window_icon;
use crate::ipc::{IpcRequest, IpcResponse, send_ipc, window_pid_path};
use eframe::egui::{self, Color32, CornerRadius, Margin, Stroke, Vec2};
use mdr_bt::{AccentColor, AppConfig, DeviceView, LanguagePref, ThemeMode};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tandem_wire::{AutoPowerOffDelay, EqPresetId};

#[derive(Clone, Copy)]
struct Palette {
    canvas: Color32,
    card: Color32,
    elevated: Color32,
    well: Color32,
    border: Color32,
    text: Color32,
    muted: Color32,
    accent: Color32,
    accent_dim: Color32,
    ok: Color32,
    warn: Color32,
    danger: Color32,
    light_mode: bool,
}

fn accent_rgb(acc: AccentColor, light: bool) -> (Color32, Color32) {
    match (acc, light) {
        (AccentColor::Blue, false) => (Color32::from_rgb(56, 189, 248), Color32::from_rgb(20, 66, 94)),
        (AccentColor::Blue, true) => (Color32::from_rgb(2, 132, 199), Color32::from_rgb(224, 242, 254)),
        (AccentColor::Green, false) => (Color32::from_rgb(16, 185, 129), Color32::from_rgb(16, 68, 52)),
        (AccentColor::Green, true) => (Color32::from_rgb(5, 150, 105), Color32::from_rgb(209, 250, 229)),
        (AccentColor::Red, false) => (Color32::from_rgb(244, 63, 94), Color32::from_rgb(82, 24, 38)),
        (AccentColor::Red, true) => (Color32::from_rgb(220, 38, 38), Color32::from_rgb(254, 226, 226)),
        (AccentColor::Violet, false) => (Color32::from_rgb(167, 139, 250), Color32::from_rgb(52, 38, 92)),
        (AccentColor::Violet, true) => (Color32::from_rgb(124, 58, 237), Color32::from_rgb(237, 233, 254)),
        (AccentColor::Amber, false) => (Color32::from_rgb(245, 158, 11), Color32::from_rgb(82, 54, 16)),
        (AccentColor::Amber, true) => (Color32::from_rgb(217, 119, 6), Color32::from_rgb(254, 243, 199)),
        (AccentColor::Mono, false) => (Color32::from_rgb(203, 213, 225), Color32::from_rgb(51, 65, 85)),
        (AccentColor::Mono, true) => (Color32::from_rgb(51, 65, 85), Color32::from_rgb(226, 232, 240)),
    }
}

fn build_palette(mode: ThemeMode, accent: AccentColor) -> Palette {
    let light = matches!(mode, ThemeMode::Light);
    let (acc, acc_dim) = accent_rgb(accent, light);
    if light {
        Palette {
            canvas: Color32::from_rgb(241, 245, 249),
            card: Color32::from_rgb(255, 255, 255),
            elevated: Color32::from_rgb(232, 238, 246),
            well: Color32::from_rgb(248, 250, 252),
            border: Color32::from_rgb(203, 213, 225),
            text: Color32::from_rgb(15, 23, 42),
            muted: Color32::from_rgb(71, 85, 105),
            accent: acc,
            accent_dim: acc_dim,
            ok: Color32::from_rgb(5, 150, 105),
            warn: Color32::from_rgb(217, 119, 6),
            danger: Color32::from_rgb(220, 38, 38),
            light_mode: true,
        }
    } else {
        Palette {
            canvas: Color32::from_rgb(11, 15, 24),
            card: Color32::from_rgb(20, 27, 41),
            elevated: Color32::from_rgb(29, 39, 58),
            well: Color32::from_rgb(14, 20, 31),
            border: Color32::from_rgb(44, 58, 82),
            text: Color32::from_rgb(241, 245, 249),
            muted: Color32::from_rgb(148, 163, 184),
            accent: acc,
            accent_dim: acc_dim,
            ok: Color32::from_rgb(52, 211, 153),
            warn: Color32::from_rgb(251, 191, 36),
            danger: Color32::from_rgb(248, 113, 113),
            light_mode: false,
        }
    }
}

struct PidFileGuard(PathBuf);
impl Drop for PidFileGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

fn is_another_window_alive(pid_path: &PathBuf) -> bool {
    if let Ok(raw) = std::fs::read_to_string(pid_path)
        && let Ok(pid) = raw.trim().parse::<u32>()
        && pid != std::process::id()
        && let Ok(cmd) = std::fs::read(format!("/proc/{pid}/cmdline"))
    {
        let txt = String::from_utf8_lossy(&cmd);
        return txt.contains("open-mdr-tray") && txt.contains("--window");
    }
    false
}

struct WindowState {
    view: Option<DeviceView>,
    error: Option<String>,
    pending_bands: Vec<u8>,
    last_slider_change: Option<Instant>,
    dirty_eq: bool,
    language_pref: LanguagePref,
    theme_mode: ThemeMode,
    accent_color: AccentColor,
}

pub fn run_window() -> Result<(), eframe::Error> {
    let pid_path = window_pid_path();
    if is_another_window_alive(&pid_path) {
        return Ok(());
    }
    let _ = std::fs::write(&pid_path, std::process::id().to_string());
    let _guard = PidFileGuard(pid_path);

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");

    let cfg = AppConfig::load();
    let initial_pal = build_palette(cfg.theme_mode, cfg.accent_color);
    let shared = Arc::new(Mutex::new(WindowState {
        view: None,
        error: None,
        pending_bands: Vec::new(),
        last_slider_change: None,
        dirty_eq: false,
        language_pref: cfg.language,
        theme_mode: cfg.theme_mode,
        accent_color: cfg.accent_color,
    }));

    fetch_state_sync(&rt, &shared);

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Open MDR Control")
        .with_inner_size([540.0, 710.0])
        .with_min_inner_size([460.0, 560.0]);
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
            apply_theme(&cc.egui_ctx, initial_pal);
            Ok(Box::new(HeadsetApp {
                rt,
                shared,
                last_poll: Instant::now(),
            }))
        }),
    )
}

fn apply_theme(ctx: &egui::Context, pal: Palette) {
    let mut visuals = if pal.light_mode {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    visuals.panel_fill = pal.canvas;
    visuals.window_fill = pal.canvas;
    visuals.extreme_bg_color = pal.well;
    visuals.faint_bg_color = pal.elevated;

    visuals.widgets.noninteractive.bg_fill = pal.card;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);

    visuals.widgets.inactive.bg_fill = pal.elevated;
    visuals.widgets.inactive.weak_bg_fill = pal.elevated;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = pal.accent_dim;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2_f32, pal.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, pal.text);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = pal.accent_dim;
    visuals.widgets.active.bg_stroke = Stroke::new(1.4_f32, pal.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, pal.text);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    visuals.selection.bg_fill = pal.accent_dim;
    visuals.selection.stroke = Stroke::new(1.2_f32, pal.accent);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    ctx.set_style(style);
}

fn styled_card(ui: &mut egui::Ui, pal: Palette, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(pal.card)
        .stroke(Stroke::new(1.0_f32, pal.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(14))
        .show(ui, add_contents);
}

fn pill_badge(ui: &mut egui::Ui, text: &str, fill: Color32, fg: Color32) {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.45_f32)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.5).strong().color(fg));
        });
}

fn toggle_switch(ui: &mut egui::Ui, on: &mut bool, pal: Palette) -> egui::Response {
    let desired_size = Vec2::new(42.0, 22.0);
    let (rect, mut response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    if ui.is_rect_visible(rect) {
        let how_on = ui.ctx().animate_bool_responsive(response.id, *on);
        let bg = if *on {
            pal.accent
        } else if pal.light_mode {
            Color32::from_rgb(203, 213, 225)
        } else {
            Color32::from_rgb(51, 65, 85)
        };
        let border = if response.hovered() { pal.accent } else { pal.border };
        let radius = rect.height() * 0.5;
        ui.painter().rect(
            rect,
            radius,
            bg,
            Stroke::new(1.0_f32, border),
            egui::StrokeKind::Outside,
        );
        let circle_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
        let center = egui::pos2(circle_x, rect.center().y);
        let knob = if pal.light_mode && !*on {
            pal.muted
        } else {
            Color32::WHITE
        };
        ui.painter().circle_filled(center, radius - 3.0, knob);
    }
    response
}

fn battery_color(pct: u8, pal: Palette) -> Color32 {
    if pct <= 20 {
        pal.danger
    } else if pct <= 40 {
        pal.warn
    } else {
        pal.ok
    }
}

fn draw_headphone_badge(ui: &mut egui::Ui, connected: bool, pal: Palette) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(40.0, 40.0), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(
        rect,
        CornerRadius::same(10),
        if connected { pal.accent_dim } else { pal.elevated },
    );
    p.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.1_f32, if connected { pal.accent } else { pal.border }),
        egui::StrokeKind::Inside,
    );
    let c = rect.center();
    let fg = if connected { pal.text } else { pal.muted };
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
            Stroke::new(2.2_f32, pal.accent),
        );
        p.line_segment(
            [egui::pos2(c.x, c.y + 8.0), egui::pos2(c.x, c.y - 2.0)],
            Stroke::new(2.2_f32, pal.accent),
        );
        p.line_segment(
            [egui::pos2(c.x + 3.0, c.y + 8.0), egui::pos2(c.x + 3.0, c.y + 3.0)],
            Stroke::new(2.2_f32, pal.accent),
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

fn apply_view_snapshot(g: &mut WindowState, v: DeviceView) {
    g.language_pref = LanguagePref::from_code(&v.language);
    g.theme_mode = ThemeMode::from_code(&v.theme_mode);
    g.accent_color = AccentColor::from_code(&v.accent_color);
    if !g.dirty_eq
        && let Some(eq) = &v.eq
    {
        g.pending_bands = eq.bands.clone();
    }
    g.view = Some(v);
    g.error = None;
}

fn fetch_state_sync(rt: &tokio::runtime::Runtime, shared: &Arc<Mutex<WindowState>>) {
    let res = rt.block_on(send_ipc(&IpcRequest::GetState));
    let mut g = shared.lock().unwrap();
    match res {
        Ok(IpcResponse::State(v)) => apply_view_snapshot(&mut g, v),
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
            apply_view_snapshot(&mut g, v);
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
                    apply_view_snapshot(&mut g, v);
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

        let snapshot = {
            let g = self.shared.lock().unwrap();
            (
                g.view.clone(),
                g.error.clone(),
                g.pending_bands.clone(),
                g.language_pref,
                g.theme_mode,
                g.accent_color,
            )
        };
        let (view_opt, err_opt, mut pending_bands, lang_pref, theme_mode, accent_color) = snapshot;
        let pal = build_palette(theme_mode, accent_color);
        apply_theme(ctx, pal);
        let l = L10n::from_pref(lang_pref);

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(pal.canvas).inner_margin(Margin::same(14)))
            .show(ctx, |ui| {
                if let Some(err) = err_opt {
                    let err_bg = if pal.light_mode {
                        Color32::from_rgb(254, 226, 226)
                    } else {
                        Color32::from_rgb(65, 24, 30)
                    };
                    egui::Frame::new()
                        .fill(err_bg)
                        .stroke(Stroke::new(1.0_f32, pal.danger))
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(err).color(pal.danger).size(12.5));
                        });
                    ui.add_space(6.0);
                }

                // Top Bar with theme/accent strip and language selector even if disconnected
                let connected = view_opt.as_ref().is_some_and(|v| v.connected);
                styled_card(ui, pal, |ui| {
                    ui.horizontal(|ui| {
                        draw_headphone_badge(ui, connected, pal);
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
                                            .color(pal.text),
                                    );
                                    if let Some(codec) = &view.codec {
                                        pill_badge(ui, codec, pal.accent_dim, pal.accent);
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
                                    .color(pal.muted),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new(l.app_title())
                                        .size(17.0)
                                        .strong()
                                        .color(pal.text),
                                );
                                ui.label(
                                    egui::RichText::new(if view_opt.is_none() {
                                        l.connecting_daemon()
                                    } else {
                                        l.no_headset_connected()
                                    })
                                    .size(12.0)
                                    .color(pal.muted),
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

                            // Dark / Light mode toggle
                            let next_mode = match theme_mode {
                                ThemeMode::Dark => ThemeMode::Light,
                                ThemeMode::Light => ThemeMode::Dark,
                            };
                            if ui
                                .button(
                                    egui::RichText::new(l.theme_mode_label(theme_mode))
                                        .size(11.5)
                                        .strong(),
                                )
                                .clicked()
                            {
                                self.shared.lock().unwrap().theme_mode = next_mode;
                                send_action(
                                    &self.rt,
                                    &self.shared,
                                    IpcRequest::SetAppearance {
                                        theme_mode: next_mode.as_code().to_string(),
                                        accent_color: accent_color.as_code().to_string(),
                                    },
                                );
                            }
                        });
                    });

                    // Accent color swatches
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        for acc in AccentColor::ALL {
                            let (dot_col, _) = accent_rgb(acc, pal.light_mode);
                            let selected = accent_color == acc;
                            let (rect, resp) = ui.allocate_exact_size(
                                Vec2::new(20.0_f32, 20.0_f32),
                                egui::Sense::click(),
                            );
                            if ui.is_rect_visible(rect) {
                                let p = ui.painter();
                                p.circle_filled(rect.center(), 7.5_f32, dot_col);
                                if selected {
                                    p.circle_stroke(
                                        rect.center(),
                                        9.5_f32,
                                        Stroke::new(1.8_f32, pal.text),
                                    );
                                }
                            }
                            if resp.on_hover_text(l.accent_label(acc)).clicked() {
                                self.shared.lock().unwrap().accent_color = acc;
                                send_action(
                                    &self.rt,
                                    &self.shared,
                                    IpcRequest::SetAppearance {
                                        theme_mode: theme_mode.as_code().to_string(),
                                        accent_color: acc.as_code().to_string(),
                                    },
                                );
                            }
                        }
                    });

                    if let Some(view) = &view_opt
                        && view.connected
                    {
                        ui.add_space(8.0);
                        let pct = view.battery_pct.unwrap_or(0);
                        let frac = (pct as f32 / 100.0).clamp(0.0, 1.0);
                        let bar_col = battery_color(pct, pal);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "{}: {}",
                                    l.battery(),
                                    l.format_battery_text(&view.battery_text)
                                ))
                                .size(12.5)
                                .strong()
                                .color(pal.text),
                            );
                        });
                        ui.add_space(3.0);
                        let (bar_rect, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 8.0),
                            egui::Sense::hover(),
                        );
                        ui.painter()
                            .rect_filled(bar_rect, CornerRadius::same(4), pal.elevated);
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
                    styled_card(ui, pal, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(16.0);
                            ui.label(
                                egui::RichText::new(l.turn_on_hint())
                                    .size(13.5)
                                    .color(pal.muted),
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
                    // Equalizer section with preset pills + vertical band rack
                    if let Some(eq) = &view.eq {
                        styled_card(ui, pal, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(l.equalizer())
                                        .size(15.0)
                                        .strong()
                                        .color(pal.text),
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
                                            pal.accent
                                        } else {
                                            pal.text
                                        }),
                                    )
                                    .fill(if selected { pal.accent_dim } else { pal.elevated })
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        if selected { pal.accent } else { pal.border },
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
                                .fill(pal.well)
                                .stroke(Stroke::new(1.0_f32, pal.border))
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
                                                                pal.muted
                                                            } else {
                                                                pal.accent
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
                                                            .color(pal.muted),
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
                    styled_card(ui, pal, |ui| {
                        ui.label(
                            egui::RichText::new(l.audio_and_settings())
                                .size(15.0)
                                .strong()
                                .color(pal.text),
                        );
                        ui.add_space(8.0);

                        if view.dsee_supported {
                            let mut dsee = view.dsee_enabled.unwrap_or(false);
                            ui.horizontal(|ui| {
                                ui.label(l.dsee_label());
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if toggle_switch(ui, &mut dsee, pal).changed() {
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
                                                .size(12.0)
                                                .color(if active { pal.accent } else { pal.text }),
                                            )
                                            .fill(if active {
                                                pal.accent_dim
                                            } else {
                                                pal.elevated
                                            })
                                            .stroke(Stroke::new(
                                                1.0_f32,
                                                if active { pal.accent } else { pal.border },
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
                                        if toggle_switch(ui, &mut nc_on, pal).changed() {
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
                                            if toggle_switch(ui, &mut val, pal).changed() {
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
                        styled_card(ui, pal, |ui| {
                            ui.label(
                                egui::RichText::new(l.paired_multipoint_heading())
                                    .size(15.0)
                                    .strong()
                                    .color(pal.text),
                            );
                            ui.add_space(8.0);

                            for peer in &view.peers {
                                egui::Frame::new()
                                    .fill(pal.well)
                                    .stroke(Stroke::new(
                                        1.0_f32,
                                        if peer.is_playback_focus {
                                            pal.accent
                                        } else {
                                            pal.border
                                        },
                                    ))
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(Margin::symmetric(10, 8))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            let (dot_col, status_text) = if peer.is_playback_focus {
                                                (pal.ok, l.status_playing())
                                            } else if peer.connected_slot != 0 {
                                                (pal.accent, l.status_connected())
                                            } else {
                                                (pal.muted, l.status_paired())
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
                                                        .color(pal.text),
                                                );
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{status_text}  •  {}",
                                                        peer.mac
                                                    ))
                                                    .size(11.0)
                                                    .color(pal.muted),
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
                                                                    egui::Button::new(
                                                                        egui::RichText::new(
                                                                            l.play_here(),
                                                                        )
                                                                        .color(pal.accent),
                                                                    )
                                                                    .fill(pal.accent_dim)
                                                                    .stroke(Stroke::new(
                                                                        1.0_f32,
                                                                        pal.accent,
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
