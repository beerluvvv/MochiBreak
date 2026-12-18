use crate::audio::{pick_and_import_custom_sound, AudioEngine};
use crate::config::{
    AppConfig, BuiltInSound, CustomReminder, HotkeyAction, HotkeyConfig, MascotStyle,
    ReminderSchedule, RoutineStep, SoundChoice, ThemeId,
};
use crate::hotkeys::{
    capture_shortcut_from_input, poll_in_app_hotkeys, BindingStatus, CaptureResult, HotkeyManager,
};
use crate::i18n::{self, Language};
use crate::mascot::{paint_mochi_mascot, paint_timer_ring, MascotPose};
use crate::popup::{CornerPopup, PopupAction, PopupPayload};
use crate::scheduler::{format_mm_ss, AlertSource, CyclePhase, Scheduler};
use crate::theme::ThemePalette;
use crate::tray::{hide_win_window, restore_win_window, TrayController, TrayEvent};
use egui::{
    Align, Color32, CornerRadius, Id, Layout, Margin, RichText, ScrollArea, Stroke, Vec2,
    ViewportCommand,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Timer,
    Cycle,
    Reminders,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum NewReminderKind {
    Interval,
    DailyTime,
    OneShot,
}

struct NewReminderDraft {
    title: String,
    note: String,
    kind: NewReminderKind,
    every_minutes: u32,
    hour: u8,
    minute: u8,
    one_shot_minutes: u32,
    break_minutes: u32,
    style: MascotStyle,
}

impl Default for NewReminderDraft {
    fn default() -> Self {
        Self {
            title: String::new(),
            note: String::new(),
            kind: NewReminderKind::Interval,
            every_minutes: 45,
            hour: 14,
            minute: 0,
            one_shot_minutes: 15,
            break_minutes: 0,
            style: MascotStyle::Star,
        }
    }
}

fn extract_win_hwnd(cc: &eframe::CreationContext<'_>) -> usize {
    #[cfg(windows)]
    {
        if let Ok(handle) = cc.window_handle() {
            if let RawWindowHandle::Win32(win32) = handle.as_raw() {
                return win32.hwnd.get() as usize;
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = cc;
    }
    0
}

pub struct MochiBreakApp {
    inner: Arc<Mutex<MochiBreakState>>,
    bg_stop: Arc<AtomicBool>,
}

impl MochiBreakApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let main_hwnd = extract_win_hwnd(cc);
        let state = MochiBreakState::new(cc, main_hwnd);
        let inner = Arc::new(Mutex::new(state));
        let bg_stop = Arc::new(AtomicBool::new(false));

        let inner_bg = Arc::clone(&inner);
        let stop_bg = Arc::clone(&bg_stop);
        let ctx_bg = cc.egui_ctx.clone();

        std::thread::spawn(move || {
            while !stop_bg.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(250));
                if stop_bg.load(Ordering::Relaxed) {
                    break;
                }
                if let Ok(mut st) = inner_bg.lock() {
                    if st.hidden_in_tray && !st.force_quit {
                        st.background_tick(&ctx_bg);
                    }
                }
            }
        });

        Self { inner, bg_stop }
    }
}

struct MochiBreakState {
    config: AppConfig,
    scheduler: Scheduler,
    audio: AudioEngine,
    hotkeys: HotkeyManager,
    tray: TrayController,
    popup: CornerPopup,
    main_hwnd: usize,
    tab: ActiveTab,
    recording_hotkey: Option<HotkeyAction>,
    new_rem: NewReminderDraft,
    editing_reminder_id: Option<String>,
    audio_feedback: Option<(String, bool)>,
    hidden_in_tray: bool,
    pending_hide_to_tray: bool,
    hidden_flag: Arc<AtomicBool>,
    force_quit: bool,
    shown_tray_hint: bool,
}

impl MochiBreakState {
    fn new(cc: &eframe::CreationContext<'_>, main_hwnd: usize) -> Self {
        let config = AppConfig::load();
        let palette = ThemePalette::for_theme(config.theme);
        palette.apply_to_ctx(&cc.egui_ctx);

        let hidden_flag = Arc::new(AtomicBool::new(false));
        let scheduler = Scheduler::new(&config);
        let audio = AudioEngine::new();
        let hotkeys = HotkeyManager::new(
            config.hotkeys.clone(),
            cc.egui_ctx.clone(),
            Arc::clone(&hidden_flag),
        );
        let tray = TrayController::new(
            cc.egui_ctx.clone(),
            main_hwnd,
            Arc::clone(&hidden_flag),
            config.language,
        );
        let popup = CornerPopup::new(cc.egui_ctx.clone(), Arc::clone(&hidden_flag));

        Self {
            config,
            scheduler,
            audio,
            hotkeys,
            tray,
            popup,
            main_hwnd,
            tab: ActiveTab::Timer,
            recording_hotkey: None,
            new_rem: NewReminderDraft::default(),
            editing_reminder_id: None,
            audio_feedback: None,
            hidden_in_tray: false,
            pending_hide_to_tray: false,
            hidden_flag,
            force_quit: false,
            shown_tray_hint: false,
        }
    }

    fn apply_language(&mut self, lang: Language, ctx: &egui::Context) {
        self.config.switch_language(lang);
        self.tray.set_language(lang);
        ctx.send_viewport_cmd(ViewportCommand::Title(
            i18n::t(lang).window_title.to_string(),
        ));
    }

    /// Requests hiding to tray on the very next frame after draining any pending
    /// `eframe` repaint timer so `winit` cleanly enters `ControlFlow::Wait` (~0% CPU).
    fn hide_to_tray(&mut self, ctx: &egui::Context) {
        self.config.save();
        self.pending_hide_to_tray = true;
        ctx.request_repaint();
    }

    fn perform_hide_to_tray(&mut self, ctx: &egui::Context) {
        self.pending_hide_to_tray = false;
        self.hidden_in_tray = true;
        self.hidden_flag.store(true, Ordering::Relaxed);
        if self.main_hwnd != 0 {
            hide_win_window(self.main_hwnd);
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
        if !self.shown_tray_hint {
            self.shown_tray_hint = true;
            let s = i18n::t(self.config.language);
            self.tray.show_balloon(s.tray_balloon_title, s.tray_balloon_body);
        }
    }

    fn show_from_tray(&mut self, ctx: &egui::Context) {
        self.pending_hide_to_tray = false;
        self.hidden_in_tray = false;
        self.hidden_flag.store(false, Ordering::Relaxed);
        if self.main_hwnd != 0 {
            restore_win_window(self.main_hwnd);
        }
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        ctx.request_repaint();
    }

    fn request_full_quit(&mut self, ctx: &egui::Context) {
        self.force_quit = true;
        self.pending_hide_to_tray = false;
        self.hidden_in_tray = false;
        self.hidden_flag.store(false, Ordering::Relaxed);
        self.config.save();
        self.popup.shutdown();
        self.tray.shutdown();
        if self.main_hwnd != 0 {
            restore_win_window(self.main_hwnd);
        }
        ctx.send_viewport_cmd(ViewportCommand::Close);
        ctx.request_repaint();
    }

    fn show_corner_popup_for_front_alert(&self) {
        let Some(alert) = self.scheduler.active_alerts.front() else {
            return;
        };
        let lang = self.config.language;
        let s = i18n::t(lang);
        let badge = match alert.source {
            AlertSource::RoutineStep { .. } => {
                if alert.break_minutes > 0 {
                    i18n::fmt_break_mins(lang, alert.break_minutes)
                } else {
                    s.alert_badge_stretch.to_string()
                }
            }
            AlertSource::CustomReminder { .. } => s.alert_badge_custom.to_string(),
            AlertSource::BreakFinished => s.alert_badge_break_done.to_string(),
            AlertSource::Test => s.alert_badge_test.to_string(),
        };
        let allow_snooze = !matches!(alert.source, AlertSource::BreakFinished | AlertSource::Test);
        self.popup.show(PopupPayload {
            badge,
            title: alert.title.clone(),
            description: alert.description.clone(),
            break_minutes: alert.break_minutes,
            snooze_minutes: self.config.snooze_minutes,
            allow_snooze,
            theme: self.config.theme,
            language: lang,
        });
    }

    fn handle_popup_actions(&mut self, ctx: &egui::Context) {
        for action in self.popup.drain_actions() {
            match action {
                PopupAction::StartBreak => {
                    self.scheduler.complete_front_alert(&mut self.config, true);
                    if !self.scheduler.active_alerts.is_empty() {
                        self.show_corner_popup_for_front_alert();
                    }
                }
                PopupAction::Done | PopupAction::Dismiss => {
                    self.scheduler.complete_front_alert(&mut self.config, false);
                    if !self.scheduler.active_alerts.is_empty() {
                        self.show_corner_popup_for_front_alert();
                    }
                }
                PopupAction::Snooze => {
                    self.scheduler.snooze_front_alert(&self.config);
                    if !self.scheduler.active_alerts.is_empty() {
                        self.show_corner_popup_for_front_alert();
                    }
                }
                PopupAction::OpenApp => {
                    self.show_from_tray(ctx);
                }
            }
        }
    }

    fn handle_tray_events(&mut self, ctx: &egui::Context) -> bool {
        let lang = self.config.language;
        let s = i18n::t(lang);
        for ev in self.tray.drain_events() {
            match ev {
                TrayEvent::ShowWindow => self.show_from_tray(ctx),
                TrayEvent::TogglePause => self.scheduler.toggle_pause(lang),
                TrayEvent::StartBreakNow => {
                    self.scheduler.start_break_now(
                        5,
                        s.quick_break_title.to_string(),
                        s.quick_break_desc.to_string(),
                        MascotStyle::TeaBreak,
                        false,
                    );
                    self.show_from_tray(ctx);
                }
                TrayEvent::ToggleMute => {
                    self.config.muted = !self.config.muted;
                    self.config.save();
                }
                TrayEvent::Quit => {
                    self.request_full_quit(ctx);
                    return true;
                }
            }
        }
        false
    }

    fn background_tick(&mut self, ctx: &egui::Context) {
        if self.handle_tray_events(ctx) {
            return;
        }
        self.handle_popup_actions(ctx);

        let actions = self.hotkeys.drain_triggered();
        for act in actions {
            self.execute_hotkey_action(act, ctx);
        }

        let ev = self.scheduler.tick(&mut self.config);
        if ev.config_dirty {
            self.config.save();
        }
        if ev.is_break_finish_chime {
            self.audio.play_break_finished(&self.config);
        } else if let Some(snd) = &ev.play_sound {
            self.audio.play_choice(snd, &self.config);
        }
        if ev.attention_needed {
            self.bring_attention(ctx);
        }

        self.update_tray_tooltip();
    }

    fn update_tray_tooltip(&mut self) {
        let lang = self.config.language;
        let s = i18n::t(lang);
        let time_str = format_mm_ss(self.scheduler.remaining_secs);
        let tip = if !self.scheduler.is_running {
            i18n::fmt_tray_paused(lang, &time_str)
        } else {
            match &self.scheduler.phase {
                CyclePhase::Working => {
                    let step_title = self
                        .scheduler
                        .current_step(&self.config)
                        .map(|st| st.title.as_str())
                        .unwrap_or(s.tray_tip_fallback_step);
                    format!("MochiBreak — {} · {}", time_str, step_title)
                }
                CyclePhase::OnBreak { .. } => i18n::fmt_tray_break(lang, &time_str),
            }
        };
        self.tray.set_tooltip(tip);
    }

    fn execute_hotkey_action(&mut self, action: HotkeyAction, ctx: &egui::Context) {
        let lang = self.config.language;
        let s = i18n::t(lang);
        match action {
            HotkeyAction::TogglePause => {
                self.scheduler.toggle_pause(lang);
            }
            HotkeyAction::ResetTimer => {
                self.scheduler.reset_current(&self.config);
            }
            HotkeyAction::SkipPhase => {
                if !self.scheduler.active_alerts.is_empty() {
                    self.scheduler.complete_front_alert(&mut self.config, false);
                } else {
                    self.scheduler.advance_to_next_step(&self.config);
                    self.scheduler.set_toast(s.toast_next_step);
                }
            }
            HotkeyAction::Snooze => {
                self.scheduler.snooze_front_alert(&self.config);
            }
            HotkeyAction::StartBreakNow => {
                self.scheduler.start_break_now(
                    5,
                    s.quick_break_title.to_string(),
                    s.quick_break_desc.to_string(),
                    MascotStyle::TeaBreak,
                    false,
                );
                self.scheduler.set_toast(s.toast_quick_break_started);
            }
            HotkeyAction::ToggleMute => {
                self.config.muted = !self.config.muted;
                self.config.save();
                self.scheduler.set_toast(if self.config.muted {
                    s.toast_sound_muted
                } else {
                    s.toast_sound_unmuted
                });
            }
            HotkeyAction::ToggleWindow => {
                if self.hidden_in_tray {
                    self.show_from_tray(ctx);
                } else {
                    self.hide_to_tray(ctx);
                }
            }
        }
    }

    fn bring_attention(&mut self, ctx: &egui::Context) {
        if self.config.bring_to_front_on_alert {
            self.show_corner_popup_for_front_alert();
        } else if self.hidden_in_tray {
            if let Some(alert) = self.scheduler.active_alerts.front() {
                self.tray.show_balloon(&alert.title, &alert.description);
            }
        }
        ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(
            egui::UserAttentionType::Informational,
        ));
    }

    /// Renders an RPG pixel-art beveled panel card (Stardew Valley / Vampire Survivors vibe).
    fn rpg_card<R>(
        ui: &mut egui::Ui,
        palette: &ThemePalette,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let resp = palette.card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            add_contents(ui)
        });
        palette.paint_rpg_bevel(ui.painter(), resp.response.rect);
        resp
    }

    /// Chunky 16-bit pixel RPG button with crisp dark outline & 3D bevel highlight/shadow.
    fn pill_button(
        ui: &mut egui::Ui,
        label: &str,
        fill: Color32,
        text_color: Color32,
        stroke: Stroke,
    ) -> egui::Response {
        let _ = stroke;
        let btn = egui::Button::new(RichText::new(label).color(text_color).size(14.0).strong())
            .fill(fill)
            .stroke(Stroke::new(2.0_f32, Color32::from_black_alpha(170)))
            .corner_radius(CornerRadius::ZERO)
            .min_size(Vec2::new(0.0, 34.0));
        let resp = ui.add(btn);
        let r = resp.rect.shrink(2.0);
        if r.width() > 6.0 && r.height() > 6.0 {
            let p = ui.painter();
            let top_col = if resp.is_pointer_button_down_on() {
                Color32::from_black_alpha(65)
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, 90)
            };
            let bot_col = if resp.is_pointer_button_down_on() {
                Color32::from_rgba_unmultiplied(255, 255, 255, 50)
            } else {
                Color32::from_black_alpha(65)
            };
            p.rect_filled(
                egui::Rect::from_min_size(r.left_top(), Vec2::new(r.width(), 2.0)),
                CornerRadius::ZERO,
                top_col,
            );
            p.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(r.left(), r.bottom() - 2.0),
                    Vec2::new(r.width(), 2.0),
                ),
                CornerRadius::ZERO,
                bot_col,
            );
        }
        resp
    }

    fn small_pill_button(
        ui: &mut egui::Ui,
        label: &str,
        fill: Color32,
        text_color: Color32,
        border: Color32,
    ) -> egui::Response {
        let btn = egui::Button::new(RichText::new(label).color(text_color).size(12.5).strong())
            .fill(fill)
            .stroke(Stroke::new(2.0_f32, border))
            .corner_radius(CornerRadius::ZERO)
            .min_size(Vec2::new(0.0, 26.0));
        let resp = ui.add(btn);
        let r = resp.rect.shrink(2.0);
        if r.width() > 6.0 && r.height() > 6.0 {
            ui.painter().rect_filled(
                egui::Rect::from_min_size(r.left_top(), Vec2::new(r.width(), 2.0)),
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(255, 255, 255, 65),
            );
        }
        resp
    }

    /// Clean editable numeric input with `-` / `+` buttons so users can type
    /// minutes directly with the keyboard (including clearing with Backspace).
    fn minutes_input(
        ui: &mut egui::Ui,
        id_salt: impl std::hash::Hash,
        value: &mut u32,
        min: u32,
        max: u32,
        palette: &ThemePalette,
        lang: Language,
    ) -> bool {
        let unit = i18n::t(lang).unit_min;
        let mut changed = false;
        let id = ui.make_persistent_id(id_salt);
        let mut draft = ui
            .data(|d| d.get_temp::<String>(id))
            .unwrap_or_else(|| value.to_string());

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;

            if Self::small_pill_button(ui, "-", palette.surface_alt, palette.text, palette.border)
                .clicked()
            {
                let next = value.saturating_sub(1).max(min);
                if next != *value {
                    *value = next;
                    changed = true;
                }
                draft = value.to_string();
                ui.data_mut(|d| d.insert_temp(id, draft.clone()));
            }

            let resp = ui.add(
                egui::TextEdit::singleline(&mut draft)
                    .desired_width(48.0)
                    .horizontal_align(Align::Center)
                    .hint_text(unit),
            );

            if resp.changed() {
                draft.retain(|c| c.is_ascii_digit());
                if let Ok(parsed) = draft.parse::<u32>() {
                    let clamped = parsed.clamp(min, max);
                    if clamped != *value {
                        *value = clamped;
                        changed = true;
                    }
                }
                ui.data_mut(|d| d.insert_temp(id, draft.clone()));
            } else if resp.lost_focus() {
                if let Ok(parsed) = draft.parse::<u32>() {
                    let clamped = parsed.clamp(min, max);
                    if clamped != *value {
                        *value = clamped;
                        changed = true;
                    }
                }
                ui.data_mut(|d| d.remove::<String>(id));
            } else if !resp.has_focus() {
                // Keep synced when external preset pills change `*value`
                ui.data_mut(|d| d.remove::<String>(id));
            }

            if Self::small_pill_button(ui, "+", palette.surface_alt, palette.text, palette.border)
                .clicked()
            {
                let next = value.saturating_add(1).min(max);
                if next != *value {
                    *value = next;
                    changed = true;
                }
                draft = value.to_string();
                ui.data_mut(|d| d.insert_temp(id, draft.clone()));
            }

            ui.label(RichText::new(unit).size(12.5).color(palette.text_muted));
        });

        changed
    }

    fn current_mascot_pose(&self) -> MascotPose {
        if let Some(alert) = self.scheduler.active_alerts.front() {
            return MascotPose::from_style(alert.style);
        }
        if !self.scheduler.is_running {
            return MascotPose::Sleeping;
        }
        match &self.scheduler.phase {
            CyclePhase::Working => MascotPose::Focusing,
            CyclePhase::OnBreak { style, .. } => MascotPose::from_style(*style),
        }
    }

    fn glitch_hash(seed: u64) -> u64 {
        let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^ (x >> 31)
    }

    fn render_glitch_title(
        ui: &mut egui::Ui,
        text: &str,
        palette: &ThemePalette,
        time: f64,
    ) {
        let font_id = egui::FontId::proportional(20.0);
        let base_galley = ui
            .painter()
            .layout_no_wrap(text.to_string(), font_id.clone(), palette.text);
        let base_size = base_galley.size();
        let (rect, resp) = ui.allocate_exact_size(
            Vec2::new(base_size.x + 10.0, base_size.y + 2.0),
            egui::Sense::hover(),
        );
        let origin = egui::pos2(rect.left(), rect.top() + 1.0);

        if !resp.hovered() {
            ui.painter().galley(origin, base_galley, palette.text);
            return;
        }

        // Cap glitch animation to ~18 FPS (matches glitch tick cadence)
        ui.ctx().request_repaint_after(Duration::from_millis(55));

        let tick = (time * 18.0).floor() as u64;
        let chars: Vec<char> = text.chars().collect();
        let char_count = chars.len().max(1);

        // Determine which character is closest to the cursor
        let hover_char_idx = resp
            .hover_pos()
            .map(|p| {
                let rel = ((p.x - origin.x) / base_size.x.max(1.0)).clamp(0.0, 0.999);
                (rel * char_count as f32) as usize
            })
            .unwrap_or(char_count / 2);

        // Build corrupted string (tears & corrupts characters near cursor)
        const GLITCH_GLYPHS: &[char] = &['#', '%', '@', '/', '\\', '░', '▒', '▓', '¤', '§', '0', '1', 'X'];
        let mut corrupted = String::with_capacity(text.len() + 8);
        for (idx, &ch) in chars.iter().enumerate() {
            let dist = idx.abs_diff(hover_char_idx);
            let h = Self::glitch_hash(tick.wrapping_mul(31).wrapping_add(idx as u64 + 7));
            let corrupt_chance = match dist {
                0 => 72,
                1 => 42,
                2 => 16,
                _ => 5,
            };
            if (h % 100) < corrupt_chance {
                let g = GLITCH_GLYPHS[(h as usize / 100) % GLITCH_GLYPHS.len()];
                corrupted.push(g);
            } else {
                corrupted.push(ch);
            }
        }

        // RGB chromatic split offsets
        let h_split = Self::glitch_hash(tick.wrapping_add(101));
        let split_x = 1.8 + ((h_split % 40) as f32) * 0.1; // 1.8..5.7 px
        let split_y = (((h_split >> 8) % 3) as f32 - 1.0) * 1.0; // -1..1 px

        let cyan_col = Color32::from_rgba_unmultiplied(48, 240, 255, 175);
        let magenta_col = Color32::from_rgba_unmultiplied(255, 58, 148, 175);

        let cyan_galley = ui
            .painter()
            .layout_no_wrap(corrupted.clone(), font_id.clone(), cyan_col);
        let magenta_galley = ui
            .painter()
            .layout_no_wrap(corrupted.clone(), font_id.clone(), magenta_col);
        let main_galley = ui
            .painter()
            .layout_no_wrap(corrupted, font_id, palette.text);

        let painter = ui.painter();
        painter.galley(
            origin + Vec2::new(-split_x, split_y),
            cyan_galley,
            cyan_col,
        );
        painter.galley(
            origin + Vec2::new(split_x, -split_y),
            magenta_galley,
            magenta_col,
        );

        // Horizontal tearing: split text into 3 horizontal slices with independent X offsets
        let h = rect.height();
        let cut1 = rect.top() + h * (0.28 + ((h_split >> 12) % 15) as f32 * 0.01);
        let cut2 = rect.top() + h * (0.60 + ((h_split >> 16) % 16) as f32 * 0.01);
        let bands = [
            (rect.top(), cut1, 0u64, 3.0_f32),
            (cut1, cut2, 1u64, 6.5_f32),
            (cut2, rect.bottom(), 2u64, 3.5_f32),
        ];

        for (y0, y1, band_idx, max_shift) in bands {
            let hb = Self::glitch_hash(tick.wrapping_mul(17).wrapping_add(band_idx * 97 + 13));
            let norm = ((hb % 201) as f32 / 100.0) - 1.0; // -1.0..1.0
            let dx = (norm * max_shift).round();
            let band_rect = egui::Rect::from_min_max(
                egui::pos2(rect.left() - 10.0, y0),
                egui::pos2(rect.right() + 10.0, y1),
            );
            painter
                .with_clip_rect(band_rect)
                .galley(origin + Vec2::new(dx, 0.0), Arc::clone(&main_galley), palette.text);
        }

        // Crisp 1-2px horizontal tear scanline on active glitch ticks
        if (h_split % 3) != 0 {
            let line_y = if (h_split % 2) == 0 { cut1 } else { cut2 };
            let line_col = if (h_split % 4) == 0 {
                cyan_col
            } else {
                magenta_col
            };
            painter.rect_filled(
                egui::Rect::from_min_size(
                    egui::pos2(rect.left(), line_y.round()),
                    Vec2::new(base_size.x, 1.5),
                ),
                CornerRadius::ZERO,
                line_col,
            );
        }
    }

    fn render_header(&mut self, ui: &mut egui::Ui, palette: &ThemePalette, ctx: &egui::Context) {
        let lang = self.config.language;
        let s = i18n::t(lang);
        ui.horizontal(|ui| {
            // Mini cute mascot avatar
            let (avatar_rect, _) = ui.allocate_exact_size(Vec2::new(42.0, 42.0), egui::Sense::hover());
            paint_mochi_mascot(
                ui.painter(),
                avatar_rect,
                if self.scheduler.is_running {
                    MascotPose::Focusing
                } else {
                    MascotPose::Sleeping
                },
                palette,
                ctx.input(|i| i.time),
            );

            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                Self::render_glitch_title(ui, "MochiBreak", palette, ctx.input(|i| i.time));
                ui.label(
                    RichText::new(s.subtitle)
                        .size(12.0)
                        .color(palette.text_muted),
                );
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Quick language switcher pill (RU / EN)
                if Self::small_pill_button(
                    ui,
                    lang.short_code(),
                    palette.surface_alt,
                    palette.text,
                    palette.border,
                )
                .on_hover_text(s.header_lang_hover)
                .clicked()
                {
                    self.apply_language(lang.next(), ctx);
                }

                // Quick theme switcher pill
                if Self::small_pill_button(
                    ui,
                    &format!("{}: {}", s.header_theme_prefix, self.config.theme.short_label(lang)),
                    palette.accent_soft,
                    palette.text,
                    palette.border,
                )
                .on_hover_text(s.header_theme_hover)
                .clicked()
                {
                    self.config.theme = self.config.theme.next();
                    ThemePalette::for_theme(self.config.theme).apply_to_ctx(ctx);
                    self.config.save();
                }

                // Quick mute toggle
                let mute_label = if self.config.muted {
                    s.sound_off
                } else {
                    s.sound_on
                };
                if Self::small_pill_button(
                    ui,
                    mute_label,
                    if self.config.muted {
                        palette.surface_alt
                    } else {
                        palette.break_soft
                    },
                    palette.text,
                    palette.border,
                )
                .clicked()
                {
                    self.config.muted = !self.config.muted;
                    self.config.save();
                }

                // Daily stats badge
                egui::Frame::new()
                    .fill(palette.surface)
                    .stroke(Stroke::new(2.0_f32, palette.border))
                    .corner_radius(CornerRadius::ZERO)
                    .inner_margin(Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(i18n::fmt_today_stats(
                                lang,
                                self.config.stats.stretches_done,
                                self.config.stats.breaks_done,
                            ))
                            .size(12.0)
                            .color(palette.text_muted),
                        );
                    });
            });
        });

        ui.add_space(10.0);

        // Retro RPG navigation tab bar
        let active_custom_count = self
            .config
            .custom_reminders
            .iter()
            .filter(|r| r.enabled)
            .count();
        let enabled_steps_count = self.config.routine_steps.iter().filter(|s| s.enabled).count();

        let nav_resp = egui::Frame::new()
            .fill(palette.surface)
            .stroke(Stroke::new(2.0_f32, palette.border_dark))
            .corner_radius(CornerRadius::ZERO)
            .inner_margin(Margin::same(5))
            .shadow(egui::Shadow {
                offset: [3, 3],
                blur: 0,
                spread: 0,
                color: Color32::from_black_alpha(if palette.is_dark { 120 } else { 45 }),
            })
            .show(ui, |ui| {
                ui.columns(4, |cols| {
                    let tabs = [
                        (ActiveTab::Timer, s.tab_timer.to_string()),
                        (
                            ActiveTab::Cycle,
                            format!("{} ({})", s.tab_cycle, enabled_steps_count),
                        ),
                        (
                            ActiveTab::Reminders,
                            if active_custom_count > 0 {
                                format!("{} ({})", s.tab_reminders, active_custom_count)
                            } else {
                                s.tab_reminders.to_string()
                            },
                        ),
                        (ActiveTab::Settings, s.tab_settings.to_string()),
                    ];

                    for (idx, (tab_id, label)) in tabs.into_iter().enumerate() {
                        let selected = self.tab == tab_id;
                        let fill = if selected {
                            palette.accent
                        } else {
                            palette.surface_alt
                        };
                        let text_col = if selected {
                            palette.accent_text
                        } else {
                            palette.text
                        };
                        let btn = egui::Button::new(
                            RichText::new(label).size(13.5).strong().color(text_col),
                        )
                        .fill(fill)
                        .stroke(Stroke::new(
                            2.0_f32,
                            if selected {
                                palette.border_dark
                            } else {
                                palette.border
                            },
                        ))
                        .corner_radius(CornerRadius::ZERO)
                        .min_size(Vec2::new(cols[idx].available_width(), 32.0));
                        let r = cols[idx].add(btn);
                        if selected {
                            cols[idx].painter().rect_filled(
                                egui::Rect::from_min_size(
                                    egui::pos2(r.rect.left() + 2.0, r.rect.top() + 2.0),
                                    Vec2::new(r.rect.width() - 4.0, 2.0),
                                ),
                                CornerRadius::ZERO,
                                Color32::from_rgba_unmultiplied(255, 255, 255, 85),
                            );
                        }
                        if r.clicked() {
                            self.tab = tab_id;
                            self.recording_hotkey = None;
                        }
                    }
                });
            });
        let _ = nav_resp;
    }

    fn render_timer_tab(&mut self, ui: &mut egui::Ui, palette: &ThemePalette, ctx: &egui::Context) {
        let lang = self.config.language;
        let s = i18n::t(lang);
        let time_sec = ctx.input(|i| i.time);
        let is_break = matches!(self.scheduler.phase, CyclePhase::OnBreak { .. });

        let (phase_badge, phase_title, phase_desc) = match &self.scheduler.phase {
            CyclePhase::Working => {
                if let Some(step) = self.scheduler.current_step(&self.config) {
                    let badge = if self.scheduler.is_running {
                        if step.break_minutes > 0 {
                            i18n::fmt_until_break(lang, step.break_minutes)
                        } else {
                            s.badge_until_stretch.to_string()
                        }
                    } else {
                        s.badge_paused.to_string()
                    };
                    (badge, step.title.clone(), step.description.clone())
                } else {
                    (
                        s.badge_no_steps.to_string(),
                        s.no_steps_hint.to_string(),
                        String::new(),
                    )
                }
            }
            CyclePhase::OnBreak {
                title, description, ..
            } => (
                s.badge_on_break.to_string(),
                title.clone(),
                description.clone(),
            ),
        };

        // Main Hero RPG Card with Chroma Waves backdrop behind Mochi & timer
        let mut waves_bg_idx = None;
        let hero_resp = Self::rpg_card(ui, palette, |ui| {
            waves_bg_idx = Some(ui.painter().add(egui::Shape::Noop));
            ui.horizontal(|ui| {
                // Left column: Cute animated Pixel Mascot + RPG Speech Box
                ui.vertical_centered(|ui| {
                    ui.set_width(210.0);
                    let speech = if !self.scheduler.is_running {
                        s.speech_paused
                    } else if is_break {
                        s.speech_break
                    } else {
                        s.speech_working
                    };

                    egui::Frame::new()
                        .fill(if is_break {
                            palette.break_soft
                        } else {
                            palette.accent_soft
                        })
                        .stroke(Stroke::new(2.0_f32, palette.border))
                        .corner_radius(CornerRadius::ZERO)
                        .inner_margin(Margin::symmetric(10, 6))
                        .show(ui, |ui| {
                            ui.label(RichText::new(speech).size(12.0).strong().color(palette.text));
                        });

                    ui.add_space(6.0);
                    let (mascot_rect, _) =
                        ui.allocate_exact_size(Vec2::new(160.0, 156.0), egui::Sense::hover());
                    paint_mochi_mascot(
                        ui.painter(),
                        mascot_rect,
                        self.current_mascot_pose(),
                        palette,
                        time_sec,
                    );
                });

                ui.add_space(12.0);

                // Right column: Ring timer + phase description
                ui.vertical_centered(|ui| {
                    ui.set_width(ui.available_width());

                    let ring_size = 186.0;
                    let (ring_rect, _) =
                        ui.allocate_exact_size(Vec2::new(ring_size, ring_size), egui::Sense::hover());
                    let ring_color = if is_break {
                        palette.break_accent
                    } else {
                        palette.accent
                    };
                    let time_str = format_mm_ss(self.scheduler.remaining_secs);
                    paint_timer_ring(
                        ui.painter(),
                        ring_rect.center(),
                        ring_size * 0.43,
                        11.0,
                        self.scheduler.progress_fraction(),
                        ring_color,
                        palette.ring_track,
                        &time_str,
                        &phase_badge,
                        palette,
                    );

                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&phase_title)
                            .size(17.0)
                            .strong()
                            .color(palette.text),
                    );
                    if !phase_desc.is_empty() {
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(&phase_desc)
                                .size(13.0)
                                .color(palette.text_muted),
                        );
                    }
                });
            });

            ui.add_space(14.0);

            // Primary controls bar
            ui.horizontal_wrapped(|ui| {
                let primary_label = if self.scheduler.is_running {
                    s.btn_pause
                } else {
                    s.btn_start
                };
                if Self::pill_button(
                    ui,
                    primary_label,
                    if is_break {
                        palette.break_accent
                    } else {
                        palette.accent
                    },
                    palette.accent_text,
                    Stroke::NONE,
                )
                .clicked()
                {
                    self.scheduler.toggle_pause(lang);
                }

                if Self::pill_button(
                    ui,
                    s.btn_reset,
                    palette.surface_alt,
                    palette.text,
                    Stroke::new(1.0_f32, palette.border),
                )
                .clicked()
                {
                    self.scheduler.reset_current(&self.config);
                }

                if Self::pill_button(
                    ui,
                    if is_break {
                        s.btn_finish_break
                    } else {
                        s.btn_next_step
                    },
                    palette.surface_alt,
                    palette.text,
                    Stroke::new(1.0_f32, palette.border),
                )
                .clicked()
                {
                    self.scheduler.advance_to_next_step(&self.config);
                    self.scheduler.set_toast(s.toast_next_step);
                }

                if !is_break {
                    if Self::pill_button(
                        ui,
                        s.btn_break_5m,
                        palette.break_soft,
                        palette.text,
                        Stroke::new(1.0_f32, palette.break_accent),
                    )
                    .clicked()
                    {
                        self.scheduler.start_break_now(
                            5,
                            s.unscheduled_break_title.to_string(),
                            s.unscheduled_break_desc.to_string(),
                            MascotStyle::TeaBreak,
                            false,
                        );
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if Self::small_pill_button(
                        ui,
                        s.btn_test_alert,
                        palette.surface_alt,
                        palette.text_muted,
                        palette.border,
                    )
                    .on_hover_text(s.btn_test_alert_hover)
                    .clicked()
                    {
                        let ev = self.scheduler.trigger_test_alert(&self.config);
                        if let Some(snd) = &ev.play_sound {
                            self.audio.play_choice(snd, &self.config);
                        }
                        self.show_corner_popup_for_front_alert();
                    }
                });
            });
        });
        if let Some(idx) = waves_bg_idx {
            let inner_rect = hero_resp.response.rect.shrink(6.0);
            ui.painter()
                .set(idx, palette.chroma_waves_shape(inner_rect, time_sec, is_break));
        }

        ui.add_space(12.0);

        // Routine cycle visual strip
        Self::rpg_card(ui, palette, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(s.section_current_cycle)
                        .size(15.0)
                        .strong()
                        .color(palette.text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if Self::small_pill_button(
                        ui,
                        s.btn_edit_cycle,
                        palette.surface_alt,
                        palette.text,
                        palette.border,
                    )
                    .clicked()
                    {
                        self.tab = ActiveTab::Cycle;
                    }
                });
            });

            ui.add_space(8.0);

            let mut clicked_step: Option<usize> = None;
            ui.horizontal_wrapped(|ui| {
                let enabled: Vec<(usize, &RoutineStep)> = self
                    .config
                    .routine_steps
                    .iter()
                    .enumerate()
                    .filter(|(_, st)| st.enabled)
                    .collect();

                for (pos, (orig_idx, step)) in enabled.iter().enumerate() {
                    let is_current = *orig_idx == self.scheduler.current_step_index
                        && matches!(self.scheduler.phase, CyclePhase::Working);

                    let fill = if is_current {
                        palette.accent_soft
                    } else {
                        palette.surface_alt
                    };
                    let stroke = if is_current {
                        Stroke::new(1.8_f32, palette.accent)
                    } else {
                        Stroke::new(1.0_f32, palette.border)
                    };

                    let resp = egui::Frame::new()
                        .fill(fill)
                        .stroke(stroke)
                        .corner_radius(CornerRadius::ZERO)
                        .inner_margin(Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.label(
                                    RichText::new(format!("{}. {}", pos + 1, step.title))
                                        .size(13.0)
                                        .strong()
                                        .color(palette.text),
                                );
                                let timing = i18n::fmt_step_timing(
                                    lang,
                                    step.work_minutes,
                                    step.break_minutes,
                                );
                                ui.label(RichText::new(timing).size(11.5).color(palette.text_muted));
                            });
                        })
                        .response
                        .interact(egui::Sense::click());

                    if resp.on_hover_text(s.step_card_hover).clicked() {
                        clicked_step = Some(*orig_idx);
                    }

                    if pos + 1 < enabled.len() {
                        ui.label(RichText::new("->").size(14.0).color(palette.text_muted));
                    }
                }
            });

            if let Some(idx) = clicked_step {
                self.scheduler.jump_to_step(&self.config, idx);
            }
        });

        ui.add_space(12.0);

        // Active custom reminders preview
        Self::rpg_card(ui, palette, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(s.section_active_reminders)
                        .size(15.0)
                        .strong()
                        .color(palette.text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if Self::small_pill_button(
                        ui,
                        s.btn_add_custom,
                        palette.accent_soft,
                        palette.text,
                        palette.border,
                    )
                    .clicked()
                    {
                        self.tab = ActiveTab::Reminders;
                    }
                });
            });

            let active: Vec<&CustomReminder> = self
                .config
                .custom_reminders
                .iter()
                .filter(|r| r.enabled)
                .collect();

            if active.is_empty() {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(s.no_active_reminders_hint)
                        .size(12.5)
                        .color(palette.text_muted),
                );
            } else {
                ui.add_space(6.0);
                for rem in active {
                    palette.soft_card_frame().show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&rem.title).strong().color(palette.text));
                            ui.label(
                                RichText::new(format!("({})", rem.schedule.summary(lang)))
                                    .size(12.0)
                                    .color(palette.text_muted),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let countdown = match rem.schedule {
                                    ReminderSchedule::Interval { .. }
                                    | ReminderSchedule::OneShot { .. } => {
                                        let secs = self
                                            .scheduler
                                            .custom_remaining_secs(&rem.id)
                                            .unwrap_or(0.0);
                                        i18n::fmt_in_time(lang, &format_mm_ss(secs))
                                    }
                                    ReminderSchedule::DailyTime { hour, minute } => {
                                        i18n::fmt_at_time(lang, hour, minute)
                                    }
                                };
                                ui.label(
                                    RichText::new(countdown)
                                        .size(12.5)
                                        .strong()
                                        .color(palette.accent),
                                );
                            });
                        });
                    });
                }
            }
        });
    }

    fn render_cycle_tab(&mut self, ui: &mut egui::Ui, palette: &ThemePalette) {
        let lang = self.config.language;
        let s = i18n::t(lang);
        Self::rpg_card(ui, palette, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(s.cycle_title)
                            .size(16.0)
                            .strong()
                            .color(palette.text),
                    );
                    ui.label(
                        RichText::new(s.cycle_desc)
                            .size(12.5)
                            .color(palette.text_muted),
                    );
                });
            });

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if Self::pill_button(
                    ui,
                    s.btn_add_step,
                    palette.accent,
                    palette.accent_text,
                    Stroke::NONE,
                )
                .clicked()
                {
                    self.config.routine_steps.push(RoutineStep {
                        id: Uuid::new_v4().to_string(),
                        title: s.new_step_title.to_string(),
                        description: s.new_step_desc.to_string(),
                        work_minutes: 30,
                        break_minutes: 3,
                        enabled: true,
                        style: MascotStyle::Stretch,
                    });
                    self.config.save();
                    self.scheduler.on_routine_edited(&self.config);
                }

                if Self::pill_button(
                    ui,
                    s.btn_reset_default_cycle,
                    palette.surface_alt,
                    palette.text,
                    Stroke::new(1.0_f32, palette.border),
                )
                .clicked()
                {
                    self.config.routine_steps = RoutineStep::default_cycle(lang);
                    self.config.save();
                    self.scheduler.select_first_enabled_step(&self.config);
                    self.scheduler.set_toast(s.toast_default_cycle_restored);
                }
            });
        });

        ui.add_space(10.0);

        let mut changed = false;
        let mut move_up: Option<usize> = None;
        let mut move_down: Option<usize> = None;
        let mut remove_idx: Option<usize> = None;
        let total_steps = self.config.routine_steps.len();

        for idx in 0..total_steps {
            let step = &mut self.config.routine_steps[idx];
            Self::rpg_card(ui, palette, |ui| {
                ui.horizontal(|ui| {
                    if ui.checkbox(&mut step.enabled, "").changed() {
                        changed = true;
                    }
                    ui.label(
                        RichText::new(i18n::fmt_step_number(lang, idx + 1))
                            .size(14.5)
                            .strong()
                            .color(palette.accent),
                    );
                    if idx == self.scheduler.current_step_index {
                        egui::Frame::new()
                            .fill(palette.accent_soft)
                            .corner_radius(CornerRadius::ZERO)
                            .inner_margin(Margin::symmetric(8, 2))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(s.active_now_badge)
                                        .size(11.5)
                                        .color(palette.text),
                                );
                            });
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if total_steps > 1 {
                            if Self::small_pill_button(
                                ui,
                                s.btn_delete,
                                palette.surface_alt,
                                palette.danger,
                                palette.border,
                            )
                            .clicked()
                            {
                                remove_idx = Some(idx);
                            }
                        }
                        if idx + 1 < total_steps
                            && Self::small_pill_button(
                                ui,
                                s.btn_down,
                                palette.surface_alt,
                                palette.text,
                                palette.border,
                            )
                            .clicked()
                        {
                            move_down = Some(idx);
                        }
                        if idx > 0
                            && Self::small_pill_button(
                                ui,
                                s.btn_up,
                                palette.surface_alt,
                                palette.text,
                                palette.border,
                            )
                            .clicked()
                        {
                            move_up = Some(idx);
                        }
                    });
                });

                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    ui.label(RichText::new(s.field_task).size(13.0).color(palette.text_muted));
                    if ui
                        .add(
                            egui::TextEdit::singleline(&mut step.title)
                                .desired_width(ui.available_width()),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.field_hint)
                            .size(13.0)
                            .color(palette.text_muted),
                    );
                    if ui
                        .add(
                            egui::TextEdit::multiline(&mut step.description)
                                .desired_rows(2)
                                .desired_width(ui.available_width()),
                        )
                        .changed()
                    {
                        changed = true;
                    }
                });

                ui.add_space(4.0);

                // Work duration
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(s.field_remind_in)
                            .size(13.0)
                            .color(palette.text_muted),
                    );
                    if Self::minutes_input(
                        ui,
                        ("cycle_work_min", &step.id),
                        &mut step.work_minutes,
                        1,
                        240,
                        palette,
                        lang,
                    ) {
                        changed = true;
                    }
                    for preset in [15u32, 20, 25, 30, 45, 60] {
                        let active = step.work_minutes == preset;
                        if Self::small_pill_button(
                            ui,
                            &format!("{}{}", preset, s.unit_min_short),
                            if active {
                                palette.accent
                            } else {
                                palette.surface_alt
                            },
                            if active {
                                palette.accent_text
                            } else {
                                palette.text
                            },
                            palette.border,
                        )
                        .clicked()
                        {
                            step.work_minutes = preset;
                            changed = true;
                        }
                    }
                });

                // Break duration
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(s.field_break_duration)
                            .size(13.0)
                            .color(palette.text_muted),
                    );
                    if Self::minutes_input(
                        ui,
                        ("cycle_break_min", &step.id),
                        &mut step.break_minutes,
                        0,
                        60,
                        palette,
                        lang,
                    ) {
                        changed = true;
                    }
                    for preset in [0u32, 2, 5, 10, 15] {
                        let lbl = if preset == 0 {
                            s.no_timer_preset.to_string()
                        } else {
                            format!("{}{}", preset, s.unit_min_short)
                        };
                        let active = step.break_minutes == preset;
                        if Self::small_pill_button(
                            ui,
                            &lbl,
                            if active {
                                palette.break_accent
                            } else {
                                palette.surface_alt
                            },
                            if active {
                                palette.accent_text
                            } else {
                                palette.text
                            },
                            palette.border,
                        )
                        .clicked()
                        {
                            step.break_minutes = preset;
                            changed = true;
                        }
                    }
                });

                // Mascot pose selector
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(s.field_mascot_mood)
                            .size(13.0)
                            .color(palette.text_muted),
                    );
                    for st in MascotStyle::ALL {
                        let selected = step.style == st;
                        if Self::small_pill_button(
                            ui,
                            st.label(lang),
                            if selected {
                                palette.accent_soft
                            } else {
                                palette.surface_alt
                            },
                            palette.text,
                            if selected {
                                palette.accent
                            } else {
                                palette.border
                            },
                        )
                        .clicked()
                        {
                            step.style = st;
                            changed = true;
                        }
                    }
                });
            });
            ui.add_space(8.0);
        }

        if let Some(i) = move_up {
            self.config.routine_steps.swap(i, i - 1);
            changed = true;
        }
        if let Some(i) = move_down {
            self.config.routine_steps.swap(i, i + 1);
            changed = true;
        }
        if let Some(i) = remove_idx {
            self.config.routine_steps.remove(i);
            changed = true;
        }

        if changed {
            // Ensure at least one step stays enabled
            if self.config.routine_steps.iter().all(|s| !s.enabled) {
                if let Some(first) = self.config.routine_steps.first_mut() {
                    first.enabled = true;
                }
            }
            self.config.save();
            self.scheduler.on_routine_edited(&self.config);
        }
    }

    fn render_reminders_tab(&mut self, ui: &mut egui::Ui, palette: &ThemePalette) {
        let lang = self.config.language;
        let s = i18n::t(lang);
        let suffix_min = format!(" {}", s.unit_min);
        let suffix_hour = format!(" {}", s.unit_hour_short);

        // Add new custom reminder card
        Self::rpg_card(ui, palette, |ui| {
            ui.label(
                RichText::new(s.rem_add_title)
                    .size(16.0)
                    .strong()
                    .color(palette.text),
            );
            ui.label(
                RichText::new(s.rem_add_desc)
                    .size(12.5)
                    .color(palette.text_muted),
            );

            ui.add_space(8.0);

            ui.horizontal(|ui| {
                ui.label(RichText::new(s.field_name).size(13.0).color(palette.text_muted));
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_rem.title)
                        .hint_text(s.rem_name_hint)
                        .desired_width(ui.available_width()),
                );
            });

            ui.horizontal(|ui| {
                ui.label(RichText::new(s.field_note).size(13.0).color(palette.text_muted));
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_rem.note)
                        .hint_text(s.rem_note_hint)
                        .desired_width(ui.available_width()),
                );
            });

            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(s.field_type).size(13.0).color(palette.text_muted));
                for (kind, lbl) in [
                    (NewReminderKind::Interval, s.rem_kind_interval),
                    (NewReminderKind::DailyTime, s.rem_kind_daily),
                    (NewReminderKind::OneShot, s.rem_kind_oneshot),
                ] {
                    let selected = self.new_rem.kind == kind;
                    if Self::small_pill_button(
                        ui,
                        lbl,
                        if selected {
                            palette.accent
                        } else {
                            palette.surface_alt
                        },
                        if selected {
                            palette.accent_text
                        } else {
                            palette.text
                        },
                        palette.border,
                    )
                    .clicked()
                    {
                        self.new_rem.kind = kind;
                    }
                }
            });

            ui.horizontal_wrapped(|ui| match self.new_rem.kind {
                NewReminderKind::Interval => {
                    ui.label(
                        RichText::new(s.field_every)
                            .size(13.0)
                            .color(palette.text_muted),
                    );
                    ui.add(
                        egui::DragValue::new(&mut self.new_rem.every_minutes)
                            .range(1..=480)
                            .suffix(suffix_min.clone()),
                    );
                }
                NewReminderKind::DailyTime => {
                    ui.label(RichText::new(s.field_time).size(13.0).color(palette.text_muted));
                    ui.add(
                        egui::DragValue::new(&mut self.new_rem.hour)
                            .range(0..=23)
                            .suffix(suffix_hour.clone()),
                    );
                    ui.label(":");
                    ui.add(
                        egui::DragValue::new(&mut self.new_rem.minute)
                            .range(0..=59)
                            .suffix(suffix_min.clone()),
                    );
                }
                NewReminderKind::OneShot => {
                    ui.label(
                        RichText::new(s.field_remind_in)
                            .size(13.0)
                            .color(palette.text_muted),
                    );
                    ui.add(
                        egui::DragValue::new(&mut self.new_rem.one_shot_minutes)
                            .range(1..=480)
                            .suffix(suffix_min.clone()),
                    );
                }
            });

            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(s.field_break_timer_opt)
                        .size(13.0)
                        .color(palette.text_muted),
                );
                ui.add(
                    egui::DragValue::new(&mut self.new_rem.break_minutes)
                        .range(0..=60)
                        .suffix(suffix_min.clone()),
                );

                ui.add_space(10.0);
                ui.label(RichText::new(s.field_style).size(13.0).color(palette.text_muted));
                egui::ComboBox::from_id_salt("new_rem_style")
                    .selected_text(self.new_rem.style.label(lang))
                    .show_ui(ui, |ui| {
                        for st in MascotStyle::ALL {
                            ui.selectable_value(&mut self.new_rem.style, st, st.label(lang));
                        }
                    });
            });

            ui.add_space(6.0);
            let can_add = !self.new_rem.title.trim().is_empty();
            ui.add_enabled_ui(can_add, |ui| {
                if Self::pill_button(
                    ui,
                    s.btn_add_reminder,
                    palette.accent,
                    palette.accent_text,
                    Stroke::NONE,
                )
                .clicked()
                {
                    let schedule = match self.new_rem.kind {
                        NewReminderKind::Interval => ReminderSchedule::Interval {
                            every_minutes: self.new_rem.every_minutes.max(1),
                        },
                        NewReminderKind::DailyTime => ReminderSchedule::DailyTime {
                            hour: self.new_rem.hour.min(23),
                            minute: self.new_rem.minute.min(59),
                        },
                        NewReminderKind::OneShot => ReminderSchedule::OneShot {
                            in_minutes: self.new_rem.one_shot_minutes.max(1),
                        },
                    };
                    let rem = CustomReminder {
                        id: Uuid::new_v4().to_string(),
                        title: self.new_rem.title.trim().to_string(),
                        note: self.new_rem.note.trim().to_string(),
                        schedule,
                        break_minutes: self.new_rem.break_minutes,
                        enabled: true,
                        style: self.new_rem.style,
                        sound_override: None,
                    };
                    self.config.custom_reminders.push(rem);
                    self.config.save();
                    self.scheduler.sync_custom_reminders(&self.config);
                    self.scheduler.set_toast(s.toast_reminder_added);
                    self.new_rem.title.clear();
                    self.new_rem.note.clear();
                }
            });
        });

        ui.add_space(12.0);

        // List of custom reminders
        let mut changed = false;
        let mut delete_id: Option<String> = None;
        let mut trigger_idx: Option<usize> = None;

        if self.config.custom_reminders.is_empty() {
            Self::rpg_card(ui, palette, |ui| {
                ui.label(RichText::new(s.rem_empty_list).color(palette.text_muted));
            });
        } else {
            for idx in 0..self.config.custom_reminders.len() {
                let rem_id = self.config.custom_reminders[idx].id.clone();
                let is_editing = self.editing_reminder_id.as_deref() == Some(rem_id.as_str());
                let remaining_opt = self.scheduler.custom_remaining_secs(&rem_id);

                Self::rpg_card(ui, palette, |ui| {
                    let rem = &mut self.config.custom_reminders[idx];

                    ui.horizontal(|ui| {
                        if ui.checkbox(&mut rem.enabled, "").changed() {
                            changed = true;
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    RichText::new(&rem.title)
                                        .size(14.5)
                                        .strong()
                                        .color(if rem.enabled {
                                            palette.text
                                        } else {
                                            palette.text_muted
                                        }),
                                );
                                egui::Frame::new()
                                    .fill(palette.surface_alt)
                                    .corner_radius(CornerRadius::ZERO)
                                    .inner_margin(Margin::symmetric(8, 2))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(rem.schedule.summary(lang))
                                                .size(11.5)
                                                .color(palette.text_muted),
                                        );
                                    });
                                if rem.enabled {
                                    if matches!(
                                        rem.schedule,
                                        ReminderSchedule::Interval { .. }
                                            | ReminderSchedule::OneShot { .. }
                                    ) {
                                        if let Some(secs) = remaining_opt {
                                            ui.label(
                                                RichText::new(i18n::fmt_in_time(
                                                    lang,
                                                    &format_mm_ss(secs),
                                                ))
                                                .size(12.0)
                                                .strong()
                                                .color(palette.accent),
                                            );
                                        }
                                    }
                                }
                            });
                            if !rem.note.is_empty() {
                                ui.label(
                                    RichText::new(&rem.note)
                                        .size(12.5)
                                        .color(palette.text_muted),
                                );
                            }
                        });

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if Self::small_pill_button(
                                ui,
                                s.btn_delete,
                                palette.surface_alt,
                                palette.danger,
                                palette.border,
                            )
                            .clicked()
                            {
                                delete_id = Some(rem_id.clone());
                            }
                            if Self::small_pill_button(
                                ui,
                                if is_editing { s.btn_collapse } else { s.btn_edit },
                                palette.surface_alt,
                                palette.text,
                                palette.border,
                            )
                            .clicked()
                            {
                                if is_editing {
                                    self.editing_reminder_id = None;
                                } else {
                                    self.editing_reminder_id = Some(rem_id.clone());
                                }
                            }
                            if Self::small_pill_button(
                                ui,
                                s.btn_test,
                                palette.accent_soft,
                                palette.text,
                                palette.border,
                            )
                            .clicked()
                            {
                                trigger_idx = Some(idx);
                            }
                        });
                    });

                    if is_editing {
                        ui.add_space(8.0);
                        ui.separator();
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(s.field_name);
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut rem.title)
                                        .desired_width(ui.available_width()),
                                )
                                .changed()
                            {
                                changed = true;
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(s.field_note);
                            if ui
                                .add(
                                    egui::TextEdit::singleline(&mut rem.note)
                                        .desired_width(ui.available_width()),
                                )
                                .changed()
                            {
                                changed = true;
                            }
                        });
                        ui.horizontal_wrapped(|ui| match &mut rem.schedule {
                            ReminderSchedule::Interval { every_minutes } => {
                                ui.label(s.field_every);
                                if ui
                                    .add(
                                        egui::DragValue::new(every_minutes)
                                            .range(1..=480)
                                            .suffix(suffix_min.clone()),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                            ReminderSchedule::DailyTime { hour, minute } => {
                                ui.label(s.field_time);
                                if ui
                                    .add(
                                        egui::DragValue::new(hour)
                                            .range(0..=23)
                                            .suffix(suffix_hour.clone()),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                                ui.label(":");
                                if ui
                                    .add(
                                        egui::DragValue::new(minute)
                                            .range(0..=59)
                                            .suffix(suffix_min.clone()),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                            ReminderSchedule::OneShot { in_minutes } => {
                                ui.label(s.field_in);
                                if ui
                                    .add(
                                        egui::DragValue::new(in_minutes)
                                            .range(1..=480)
                                            .suffix(suffix_min.clone()),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.label(s.field_break_short);
                            if ui
                                .add(
                                    egui::DragValue::new(&mut rem.break_minutes)
                                        .range(0..=60)
                                        .suffix(suffix_min.clone()),
                                )
                                .changed()
                            {
                                changed = true;
                            }
                            ui.add_space(8.0);
                            ui.label(s.field_style);
                            for st in MascotStyle::ALL {
                                let sel = rem.style == st;
                                if Self::small_pill_button(
                                    ui,
                                    st.label(lang),
                                    if sel {
                                        palette.accent_soft
                                    } else {
                                        palette.surface_alt
                                    },
                                    palette.text,
                                    if sel { palette.accent } else { palette.border },
                                )
                                .clicked()
                                {
                                    rem.style = st;
                                    changed = true;
                                }
                            }
                        });
                    }
                });
                ui.add_space(8.0);
            }
        }

        if let Some(idx) = trigger_idx {
            let rem = self.config.custom_reminders[idx].clone();
            let ev = self.scheduler.trigger_custom_now(&rem, &self.config);
            if let Some(snd) = &ev.play_sound {
                self.audio.play_choice(snd, &self.config);
            }
            self.show_corner_popup_for_front_alert();
        }

        if let Some(id) = delete_id {
            self.config.custom_reminders.retain(|r| r.id != id);
            changed = true;
        }

        if changed {
            self.config.save();
            self.scheduler.sync_custom_reminders(&self.config);
        }
    }

    fn render_settings_tab(&mut self, ui: &mut egui::Ui, palette: &ThemePalette, ctx: &egui::Context) {
        let lang = self.config.language;
        let s = i18n::t(lang);

        // 0. Language card
        Self::rpg_card(ui, palette, |ui| {
            ui.label(
                RichText::new(s.settings_lang_title)
                    .size(16.0)
                    .strong()
                    .color(palette.text),
            );
            ui.label(
                RichText::new(s.settings_lang_desc)
                    .size(12.5)
                    .color(palette.text_muted),
            );
            ui.add_space(8.0);
            let mut next_lang: Option<Language> = None;
            ui.horizontal_wrapped(|ui| {
                for l in Language::ALL {
                    let selected = lang == l;
                    if Self::pill_button(
                        ui,
                        &format!("{} ({})", l.native_name(), l.short_code()),
                        if selected {
                            palette.accent
                        } else {
                            palette.surface_alt
                        },
                        if selected {
                            palette.accent_text
                        } else {
                            palette.text
                        },
                        Stroke::new(1.0_f32, palette.border),
                    )
                    .clicked()
                    {
                        next_lang = Some(l);
                    }
                }
            });
            if let Some(l) = next_lang {
                self.apply_language(l, ctx);
            }
        });

        ui.add_space(12.0);

        // 1. Themes card
        Self::rpg_card(ui, palette, |ui| {
            ui.label(
                RichText::new(s.settings_themes_title)
                    .size(16.0)
                    .strong()
                    .color(palette.text),
            );
            ui.label(
                RichText::new(s.settings_themes_desc)
                    .size(12.5)
                    .color(palette.text_muted),
            );
            ui.add_space(8.0);

            egui::Grid::new("themes_grid")
                .num_columns(3)
                .spacing(Vec2::new(10.0, 10.0))
                .show(ui, |ui| {
                    let card_w = ((ui.available_width() - 20.0) / 3.0).max(165.0);
                    for (idx, theme_id) in ThemeId::ALL.into_iter().enumerate() {
                        let tp = ThemePalette::for_theme(theme_id);
                        let selected = self.config.theme == theme_id;
                        let resp = egui::Frame::new()
                            .fill(tp.bg)
                            .stroke(Stroke::new(
                                if selected { 3.0_f32 } else { 2.0_f32 },
                                if selected { tp.accent } else { tp.border_dark },
                            ))
                            .corner_radius(CornerRadius::ZERO)
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.set_width(card_w - 22.0);
                                ui.horizontal(|ui| {
                                    // Pixel-art swatch squares
                                    let (sw_rect, _) = ui.allocate_exact_size(
                                        Vec2::new(56.0, 18.0),
                                        egui::Sense::hover(),
                                    );
                                    let p = ui.painter();
                                    let y = sw_rect.center().y.round();
                                    for (ox, col) in [(2.0, tp.accent), (20.0, tp.break_accent), (38.0, tp.surface)] {
                                        let r = egui::Rect::from_min_size(
                                            egui::pos2((sw_rect.left() + ox).round(), y - 7.0),
                                            Vec2::splat(14.0),
                                        );
                                        p.rect_filled(r.expand(1.0), CornerRadius::ZERO, tp.border_dark);
                                        p.rect_filled(r, CornerRadius::ZERO, col);
                                    }
                                    if selected {
                                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                            ui.label(
                                                RichText::new(s.theme_selected)
                                                    .size(11.0)
                                                    .strong()
                                                    .color(tp.accent),
                                            );
                                        });
                                    }
                                });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(theme_id.label(lang))
                                        .size(12.5)
                                        .strong()
                                        .color(tp.text),
                                );
                            })
                            .response
                            .interact(egui::Sense::click());

                        if resp.clicked() {
                            self.config.theme = theme_id;
                            tp.apply_to_ctx(ctx);
                            self.config.save();
                        }

                        if idx % 3 == 2 {
                            ui.end_row();
                        }
                    }
                });
        });

        ui.add_space(12.0);

        // 2. Notification Sounds card
        Self::rpg_card(ui, palette, |ui| {
            ui.label(
                RichText::new(s.settings_sound_title)
                    .size(16.0)
                    .strong()
                    .color(palette.text),
            );
            ui.label(
                RichText::new(s.settings_sound_desc)
                    .size(12.5)
                    .color(palette.text_muted),
            );

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(s.field_volume).size(13.5).color(palette.text));
                let mut vol_pct = (self.config.volume * 100.0).round();
                if ui
                    .add(egui::Slider::new(&mut vol_pct, 0.0..=100.0).suffix("%"))
                    .changed()
                {
                    self.config.volume = (vol_pct / 100.0).clamp(0.0, 1.0);
                    self.config.save();
                }
                if ui.checkbox(&mut self.config.muted, s.check_mute).changed() {
                    self.config.save();
                }
            });

            ui.add_space(8.0);

            // Built-in pleasant chimes
            for b in BuiltInSound::ALL {
                let selected = self.config.sound == SoundChoice::BuiltIn(b);
                palette.soft_card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        if ui.radio(selected, "").clicked() {
                            self.config.sound = SoundChoice::BuiltIn(b);
                            self.config.save();
                            self.audio.play_choice_force(
                                &self.config.sound,
                                &self.config,
                                self.config.volume.max(0.45),
                            );
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(RichText::new(b.label(lang)).strong().color(palette.text));
                            ui.label(
                                RichText::new(b.description(lang))
                                    .size(12.0)
                                    .color(palette.text_muted),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if Self::small_pill_button(
                                ui,
                                s.btn_preview_sound,
                                palette.accent_soft,
                                palette.text,
                                palette.border,
                            )
                            .clicked()
                            {
                                self.audio.play_choice_force(
                                    &SoundChoice::BuiltIn(b),
                                    &self.config,
                                    self.config.volume.max(0.45),
                                );
                            }
                        });
                    });
                });
            }

            // Custom uploaded sounds
            let mut remove_sound_id: Option<String> = None;
            for entry in self.config.custom_sounds.clone() {
                let choice = SoundChoice::Custom {
                    id: entry.id.clone(),
                };
                let selected = self.config.sound == choice;
                palette.soft_card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        if ui.radio(selected, "").clicked() {
                            self.config.sound = choice.clone();
                            self.config.save();
                            self.audio.play_choice_force(
                                &choice,
                                &self.config,
                                self.config.volume.max(0.45),
                            );
                        }
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(
                                RichText::new(format!("{}: {}", s.custom_sound_prefix, entry.name))
                                    .strong()
                                    .color(palette.accent),
                            );
                            ui.label(
                                RichText::new(entry.path.to_string_lossy().to_string())
                                    .size(11.0)
                                    .color(palette.text_muted),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if Self::small_pill_button(
                                ui,
                                s.btn_delete,
                                palette.surface,
                                palette.danger,
                                palette.border,
                            )
                            .clicked()
                            {
                                remove_sound_id = Some(entry.id.clone());
                            }
                            if Self::small_pill_button(
                                ui,
                                s.btn_preview_sound,
                                palette.accent_soft,
                                palette.text,
                                palette.border,
                            )
                            .clicked()
                            {
                                self.audio.play_choice_force(
                                    &choice,
                                    &self.config,
                                    self.config.volume.max(0.45),
                                );
                            }
                        });
                    });
                });
            }

            if let Some(rm_id) = remove_sound_id {
                if let Some(entry) = self.config.custom_sounds.iter().find(|s| s.id == rm_id) {
                    let _ = std::fs::remove_file(&entry.path);
                }
                self.config.custom_sounds.retain(|s| s.id != rm_id);
                if self.config.sound == (SoundChoice::Custom { id: rm_id }) {
                    self.config.sound = SoundChoice::default();
                }
                self.config.save();
            }

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if Self::pill_button(
                    ui,
                    s.btn_upload_sound,
                    palette.accent,
                    palette.accent_text,
                    Stroke::NONE,
                )
                .clicked()
                {
                    match pick_and_import_custom_sound(lang) {
                        Ok(Some(entry)) => {
                            let choice = SoundChoice::Custom {
                                id: entry.id.clone(),
                            };
                            let name = entry.name.clone();
                            self.config.custom_sounds.push(entry);
                            self.config.sound = choice.clone();
                            self.config.save();
                            self.audio.play_choice_force(
                                &choice,
                                &self.config,
                                self.config.volume.max(0.55),
                            );
                            self.audio_feedback =
                                Some((i18n::fmt_sound_loaded(lang, &name), false));
                        }
                        Ok(None) => {}
                        Err(err) => {
                            self.audio_feedback = Some((err, true));
                        }
                    }
                }

                let silent_sel = self.config.sound == SoundChoice::Silent;
                if Self::small_pill_button(
                    ui,
                    if silent_sel {
                        s.btn_silent_selected
                    } else {
                        s.btn_silent
                    },
                    if silent_sel {
                        palette.accent_soft
                    } else {
                        palette.surface_alt
                    },
                    palette.text,
                    palette.border,
                )
                .clicked()
                {
                    self.config.sound = SoundChoice::Silent;
                    self.config.save();
                }
            });

            if let Some((msg, is_err)) = &self.audio_feedback {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(msg)
                        .size(12.5)
                        .color(if *is_err {
                            palette.danger
                        } else {
                            palette.success
                        }),
                );
            }
        });

        ui.add_space(12.0);

        // 3. Keyboard Shortcuts card
        Self::rpg_card(ui, palette, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(s.settings_hotkeys_title)
                            .size(16.0)
                            .strong()
                            .color(palette.text),
                    );
                    ui.label(
                        RichText::new(s.settings_hotkeys_desc)
                            .size(12.5)
                            .color(palette.text_muted),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if Self::small_pill_button(
                        ui,
                        s.btn_reset_defaults,
                        palette.surface_alt,
                        palette.text,
                        palette.border,
                    )
                    .clicked()
                    {
                        self.config.hotkeys = HotkeyConfig::default();
                        self.config.save();
                        self.hotkeys.reload(self.config.hotkeys.clone());
                        self.recording_hotkey = None;
                        self.scheduler.set_toast(s.toast_hotkeys_reset);
                    }
                });
            });

            ui.add_space(6.0);
            if ui
                .checkbox(
                    &mut self.config.hotkeys.global_enabled,
                    s.check_global_hotkeys,
                )
                .changed()
            {
                self.config.save();
                self.hotkeys.reload(self.config.hotkeys.clone());
            }

            ui.add_space(6.0);

            for action in HotkeyAction::ALL {
                let is_recording = self.recording_hotkey == Some(action);
                let binding = self.config.hotkeys.bindings.get(&action).copied().flatten();
                let status = self.hotkeys.status_of(action);

                palette.soft_card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(action.label(lang)).size(13.5).color(palette.text));

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if binding.is_some()
                                && Self::small_pill_button(
                                    ui,
                                    s.btn_clear,
                                    palette.surface,
                                    palette.text_muted,
                                    palette.border,
                                )
                                .clicked()
                            {
                                self.config.hotkeys.bindings.insert(action, None);
                                self.config.save();
                                self.hotkeys.reload(self.config.hotkeys.clone());
                            }

                            let btn_text = if is_recording {
                                s.hotkey_press_keys.to_string()
                            } else if let Some(b) = binding {
                                b.format_display()
                            } else {
                                s.hotkey_unbound.to_string()
                            };

                            let btn_fill = if is_recording {
                                palette.accent
                            } else {
                                palette.surface
                            };
                            let btn_col = if is_recording {
                                palette.accent_text
                            } else {
                                palette.text
                            };

                            if Self::small_pill_button(
                                ui,
                                &btn_text,
                                btn_fill,
                                btn_col,
                                if is_recording {
                                    palette.accent
                                } else {
                                    palette.border
                                },
                            )
                            .clicked()
                            {
                                if is_recording {
                                    self.recording_hotkey = None;
                                } else {
                                    self.recording_hotkey = Some(action);
                                }
                            }

                            let (status_txt, status_col) = match status {
                                BindingStatus::GlobalActive => (s.status_global, palette.success),
                                BindingStatus::InAppOnly => (s.status_in_app, palette.text_muted),
                                BindingStatus::Conflict => (s.status_conflict, palette.warning),
                                BindingStatus::Unbound => ("—", palette.text_muted),
                            };
                            ui.label(RichText::new(status_txt).size(11.5).color(status_col));
                        });
                    });
                });
            }
        });

        ui.add_space(12.0);

        // 4. General behavior card
        Self::rpg_card(ui, palette, |ui| {
            ui.label(
                RichText::new(s.settings_behavior_title)
                    .size(16.0)
                    .strong()
                    .color(palette.text),
            );
            ui.add_space(6.0);

            let mut dirty = false;
            ui.horizontal(|ui| {
                ui.label(s.field_snooze_by);
                if Self::minutes_input(
                    ui,
                    "settings_snooze_min",
                    &mut self.config.snooze_minutes,
                    1,
                    30,
                    palette,
                    lang,
                ) {
                    dirty = true;
                }
            });
            if ui
                .checkbox(
                    &mut self.config.minimize_to_tray_on_close,
                    s.check_minimize_to_tray,
                )
                .changed()
            {
                dirty = true;
            }
            if ui
                .checkbox(
                    &mut self.config.bring_to_front_on_alert,
                    s.check_corner_popup,
                )
                .changed()
            {
                dirty = true;
            }
            if ui
                .checkbox(&mut self.config.auto_start_break, s.check_auto_start_break)
                .changed()
            {
                dirty = true;
            }
            if ui
                .checkbox(&mut self.config.auto_start_timer, s.check_auto_start_timer)
                .changed()
            {
                dirty = true;
            }
            if dirty {
                self.config.save();
            }

            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                if Self::small_pill_button(
                    ui,
                    s.btn_minimize_now,
                    palette.accent_soft,
                    palette.text,
                    palette.border,
                )
                .clicked()
                {
                    self.hide_to_tray(ctx);
                }
                if Self::small_pill_button(
                    ui,
                    s.btn_quit_full,
                    palette.surface_alt,
                    palette.danger,
                    palette.border,
                )
                .clicked()
                {
                    self.request_full_quit(ctx);
                }
            });
        });
    }

    fn render_alert_modal(&mut self, ctx: &egui::Context, palette: &ThemePalette) {
        let Some(alert) = self.scheduler.active_alerts.front().cloned() else {
            return;
        };
        let lang = self.config.language;
        let s = i18n::t(lang);
        let queue_extra = self.scheduler.active_alerts.len().saturating_sub(1);
        let screen = ctx.screen_rect();

        // Dimmed overlay backdrop
        egui::Area::new(Id::new("alert_backdrop"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
                ui.painter().rect_filled(
                    rect,
                    0.0,
                    Color32::from_black_alpha(if palette.is_dark { 165 } else { 110 }),
                );
            });

        // Pixel-art RPG floating reminder modal
        let modal_resp = egui::Window::new("mochi_alert_modal")
            .title_bar(false)
            .resizable(false)
            .collapsible(false)
            .order(egui::Order::Tooltip)
            .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
            .min_width(400.0)
            .max_width(430.0)
            .frame(
                egui::Frame::new()
                    .fill(palette.surface)
                    .stroke(Stroke::new(3.0_f32, palette.border_dark))
                    .corner_radius(CornerRadius::ZERO)
                    .inner_margin(Margin::same(22))
                    .shadow(egui::Shadow {
                        offset: [6, 6],
                        blur: 0,
                        spread: 0,
                        color: Color32::from_black_alpha(150),
                    }),
            )
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(140.0, 136.0), egui::Sense::hover());
                    paint_mochi_mascot(
                        ui.painter(),
                        rect,
                        MascotPose::from_style(alert.style),
                        palette,
                        ctx.input(|i| i.time),
                    );

                    ui.add_space(6.0);
                    let tag = match alert.source {
                        AlertSource::RoutineStep { .. } => {
                            if alert.break_minutes > 0 {
                                i18n::fmt_break_mins(lang, alert.break_minutes)
                            } else {
                                s.alert_badge_stretch.to_string()
                            }
                        }
                        AlertSource::CustomReminder { .. } => s.alert_badge_custom.to_string(),
                        AlertSource::BreakFinished => s.alert_badge_break_done.to_string(),
                        AlertSource::Test => s.alert_badge_test.to_string(),
                    };

                    egui::Frame::new()
                        .fill(if alert.break_minutes > 0 {
                            palette.break_soft
                        } else {
                            palette.accent_soft
                        })
                        .stroke(Stroke::new(2.0_f32, palette.border))
                        .corner_radius(CornerRadius::ZERO)
                        .inner_margin(Margin::symmetric(12, 4))
                        .show(ui, |ui| {
                            ui.label(RichText::new(tag).size(12.0).strong().color(palette.text));
                        });

                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(&alert.title)
                            .size(20.0)
                            .strong()
                            .color(palette.text),
                    );
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(&alert.description)
                            .size(14.0)
                            .color(palette.text_muted),
                    );

                    ui.add_space(16.0);

                    if alert.break_minutes > 0 {
                        if Self::pill_button(
                            ui,
                            &i18n::fmt_start_break_mins(lang, alert.break_minutes),
                            palette.break_accent,
                            palette.accent_text,
                            Stroke::NONE,
                        )
                        .clicked()
                        {
                            self.popup.dismiss();
                            self.scheduler.complete_front_alert(&mut self.config, true);
                        }
                        ui.add_space(8.0);
                    }

                    ui.horizontal(|ui| {
                        ui.add_space(12.0);
                        let done_text = if alert.break_minutes > 0 {
                            s.btn_skip_break
                        } else if matches!(alert.source, AlertSource::RoutineStep { .. }) {
                            s.btn_done_stretched
                        } else {
                            s.btn_done
                        };
                        if Self::pill_button(
                            ui,
                            done_text,
                            if alert.break_minutes > 0 {
                                palette.surface_alt
                            } else {
                                palette.accent
                            },
                            if alert.break_minutes > 0 {
                                palette.text
                            } else {
                                palette.accent_text
                            },
                            Stroke::new(1.0_f32, palette.border),
                        )
                        .clicked()
                        {
                            self.popup.dismiss();
                            self.scheduler.complete_front_alert(&mut self.config, false);
                        }

                        if !matches!(alert.source, AlertSource::BreakFinished | AlertSource::Test) {
                            if Self::pill_button(
                                ui,
                                &i18n::fmt_snooze_btn(lang, self.config.snooze_minutes),
                                palette.surface_alt,
                                palette.text,
                                Stroke::new(1.0_f32, palette.border),
                            )
                            .clicked()
                            {
                                self.popup.dismiss();
                                self.scheduler.snooze_front_alert(&self.config);
                            }
                        }
                    });

                    ui.add_space(8.0);
                    if let Some(snd) = &alert.sound {
                        if Self::small_pill_button(
                            ui,
                            s.btn_replay_sound,
                            palette.surface_alt,
                            palette.text_muted,
                            palette.border,
                        )
                        .clicked()
                        {
                            self.audio.play_choice_force(
                                snd,
                                &self.config,
                                self.config.volume.max(0.45),
                            );
                        }
                    }

                    if queue_extra > 0 {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(i18n::fmt_queue_more(lang, queue_extra))
                                .size(11.5)
                                .color(palette.text_muted),
                        );
                    }
                });
            });
        if let Some(ir) = modal_resp {
            palette.paint_rpg_bevel(
                &ctx.layer_painter(ir.response.layer_id),
                ir.response.rect,
            );
        }
    }
}

impl MochiBreakState {
    fn update_ui(&mut self, ctx: &egui::Context) {
        // Intercept window close button (X) -> hide to system tray instead of exiting
        if ctx.input(|i| i.viewport().close_requested()) {
            if !self.force_quit && self.config.minimize_to_tray_on_close {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                self.hide_to_tray(ctx);
                return;
            } else {
                self.config.save();
                self.popup.shutdown();
                self.tray.shutdown();
                return;
            }
        }

        // Complete deferred hide-to-tray after draining any pending repaint timer
        if self.pending_hide_to_tray {
            self.perform_hide_to_tray(ctx);
            return;
        }

        // Process system tray clicks & context menu commands
        if self.handle_tray_events(ctx) {
            return;
        }
        self.handle_popup_actions(ctx);

        // 1. Handle shortcut recording mode if active
        if let Some(target_action) = self.recording_hotkey {
            match capture_shortcut_from_input(ctx) {
                CaptureResult::Cancel => {
                    self.recording_hotkey = None;
                }
                CaptureResult::Captured(binding) => {
                    // Remove duplicate from other actions if any
                    for (&act, slot) in self.config.hotkeys.bindings.iter_mut() {
                        if act != target_action && *slot == Some(binding) {
                            *slot = None;
                        }
                    }
                    self.config
                        .hotkeys
                        .bindings
                        .insert(target_action, Some(binding));
                    self.config.save();
                    self.hotkeys.reload(self.config.hotkeys.clone());
                    self.recording_hotkey = None;
                    self.scheduler.set_toast(i18n::fmt_hotkey_bound(
                        self.config.language,
                        target_action.label(self.config.language),
                        &binding.format_display(),
                    ));
                }
                CaptureResult::None => {}
            }
        } else {
            // 2. Process global & in-app hotkeys
            let mut actions = self.hotkeys.drain_triggered();
            actions.extend(poll_in_app_hotkeys(ctx, &self.config.hotkeys, &self.hotkeys));
            for act in actions {
                self.execute_hotkey_action(act, ctx);
            }
        }

        // 3. Tick scheduler
        let ev = self.scheduler.tick(&mut self.config);
        if ev.config_dirty {
            self.config.save();
        }
        if ev.is_break_finish_chime {
            self.audio.play_break_finished(&self.config);
        } else if let Some(snd) = &ev.play_sound {
            self.audio.play_choice(snd, &self.config);
        }
        if ev.attention_needed {
            self.bring_attention(ctx);
        }

        self.update_tray_tooltip();

        // Skip heavy UI rendering & repaint loop while hidden in tray
        if self.hidden_in_tray || self.pending_hide_to_tray {
            return;
        }

        // Skip heavy rendering when window is minimized on taskbar
        let is_minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if is_minimized {
            ctx.request_repaint_after(Duration::from_millis(500));
            return;
        }

        let palette = ThemePalette::for_theme(self.config.theme);

        // 4. Main UI layout with subtle pixel-art backdrop
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(palette.bg)
                    .inner_margin(Margin::same(16)),
            )
            .show(ctx, |ui| {
                palette.paint_pixel_backdrop(ui.painter(), ui.max_rect());
                self.render_header(ui, &palette, ctx);
                ui.add_space(12.0);

                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.tab {
                        ActiveTab::Timer => self.render_timer_tab(ui, &palette, ctx),
                        ActiveTab::Cycle => self.render_cycle_tab(ui, &palette),
                        ActiveTab::Reminders => self.render_reminders_tab(ui, &palette),
                        ActiveTab::Settings => self.render_settings_tab(ui, &palette, ctx),
                    });
            });

        // 5. Pixel-art status toast banner at bottom-right
        if let Some(toast) = self.scheduler.current_toast() {
            egui::Area::new(Id::new("mochi_toast"))
                .order(egui::Order::Foreground)
                .anchor(egui::Align2::RIGHT_BOTTOM, Vec2::new(-18.0, -16.0))
                .show(ctx, |ui| {
                    egui::Frame::new()
                        .fill(palette.text)
                        .stroke(Stroke::new(2.0_f32, palette.border_dark))
                        .corner_radius(CornerRadius::ZERO)
                        .inner_margin(Margin::symmetric(14, 8))
                        .show(ui, |ui| {
                            ui.label(RichText::new(toast).size(12.5).strong().color(palette.surface));
                        });
                });
        }

        // 6. Active reminder overlay modal
        if !self.scheduler.active_alerts.is_empty() {
            self.render_alert_modal(ctx, &palette);
        }

        // 7. Schedule next repaint ONLY if window stays visible after this frame
        if !self.hidden_in_tray && !self.pending_hide_to_tray {
            let repaint_ms = if self.tab == ActiveTab::Timer || !self.scheduler.active_alerts.is_empty() {
                100
            } else {
                500
            };
            ctx.request_repaint_after(Duration::from_millis(repaint_ms));
        }
    }
}

impl eframe::App for MochiBreakApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Ok(mut st) = self.inner.lock() {
            st.update_ui(ctx);
        }
    }

    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        if let Ok(st) = self.inner.lock() {
            st.config.save();
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.bg_stop.store(true, Ordering::Relaxed);
        if let Ok(mut st) = self.inner.lock() {
            st.force_quit = true;
            st.config.save();
            st.popup.shutdown();
            st.tray.shutdown();
        }
    }
}

impl Drop for MochiBreakApp {
    fn drop(&mut self) {
        self.bg_stop.store(true, Ordering::Relaxed);
        if let Ok(st) = self.inner.lock() {
            st.config.save();
        }
    }
}
