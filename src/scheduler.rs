use crate::config::{AppConfig, CustomReminder, MascotStyle, ReminderSchedule, RoutineStep, SoundChoice};
use crate::i18n::{self, Language};
use chrono::{Local, Timelike};
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CyclePhase {
    Working,
    OnBreak {
        title: String,
        description: String,
        style: MascotStyle,
        from_routine: bool,
    },
}

#[derive(Debug, Clone)]
pub struct ActiveAlert {
    pub title: String,
    pub description: String,
    pub style: MascotStyle,
    pub break_minutes: u32,
    pub sound: Option<SoundChoice>,
    pub source: AlertSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlertSource {
    RoutineStep { step_index: usize },
    CustomReminder { reminder_id: String },
    BreakFinished,
    Test,
}

#[derive(Debug, Clone)]
pub struct SchedulerEvent {
    pub play_sound: Option<SoundChoice>,
    pub is_break_finish_chime: bool,
    pub attention_needed: bool,
    pub config_dirty: bool,
}

impl SchedulerEvent {
    fn none() -> Self {
        Self {
            play_sound: None,
            is_break_finish_chime: false,
            attention_needed: false,
            config_dirty: false,
        }
    }
}

#[derive(Debug, Clone)]
struct CustomRuntime {
    remaining_secs: f64,
    last_daily_fired_date: Option<String>,
    last_schedule: ReminderSchedule,
}

pub struct Scheduler {
    pub current_step_index: usize,
    pub phase: CyclePhase,
    pub remaining_secs: f64,
    pub total_secs: f64,
    pub is_running: bool,
    pub active_alerts: VecDeque<ActiveAlert>,
    last_tick: Instant,
    custom_states: HashMap<String, CustomRuntime>,
    snoozed_custom: Vec<(Instant, ActiveAlert)>,
    pub last_status_toast: Option<(String, Instant)>,
}

impl Scheduler {
    pub fn new(config: &AppConfig) -> Self {
        let mut sched = Self {
            current_step_index: 0,
            phase: CyclePhase::Working,
            remaining_secs: 30.0 * 60.0,
            total_secs: 30.0 * 60.0,
            is_running: config.auto_start_timer,
            active_alerts: VecDeque::new(),
            last_tick: Instant::now(),
            custom_states: HashMap::new(),
            snoozed_custom: Vec::new(),
            last_status_toast: None,
        };
        sched.select_first_enabled_step(config);
        sched.sync_custom_reminders(config);
        sched
    }

    pub fn set_toast(&mut self, msg: impl Into<String>) {
        self.last_status_toast = Some((msg.into(), Instant::now()));
    }

    pub fn current_toast(&self) -> Option<&str> {
        if let Some((msg, at)) = &self.last_status_toast {
            if at.elapsed() < Duration::from_secs(4) {
                return Some(msg.as_str());
            }
        }
        None
    }

    pub fn enabled_step_indices(config: &AppConfig) -> Vec<usize> {
        config
            .routine_steps
            .iter()
            .enumerate()
            .filter(|(_, s)| s.enabled)
            .map(|(i, _)| i)
            .collect()
    }

    pub fn current_step<'a>(&self, config: &'a AppConfig) -> Option<&'a RoutineStep> {
        config
            .routine_steps
            .get(self.current_step_index)
            .filter(|s| s.enabled)
            .or_else(|| config.routine_steps.iter().find(|s| s.enabled))
    }

    pub fn select_first_enabled_step(&mut self, config: &AppConfig) {
        let enabled = Self::enabled_step_indices(config);
        if let Some(&first) = enabled.first() {
            self.current_step_index = first;
            let secs = (config.routine_steps[first].work_minutes.max(1) as f64) * 60.0;
            self.phase = CyclePhase::Working;
            self.total_secs = secs;
            self.remaining_secs = secs;
        } else {
            self.current_step_index = 0;
            self.phase = CyclePhase::Working;
            self.total_secs = 30.0 * 60.0;
            self.remaining_secs = 30.0 * 60.0;
        }
    }

    pub fn on_routine_edited(&mut self, config: &AppConfig) {
        let enabled = Self::enabled_step_indices(config);
        if enabled.is_empty() {
            return;
        }
        if !enabled.contains(&self.current_step_index) {
            self.select_first_enabled_step(config);
            return;
        }
        if matches!(self.phase, CyclePhase::Working) {
            let new_total = (config.routine_steps[self.current_step_index]
                .work_minutes
                .max(1) as f64)
                * 60.0;
            if (new_total - self.total_secs).abs() > 0.5 {
                let elapsed = (self.total_secs - self.remaining_secs).max(0.0);
                self.total_secs = new_total;
                self.remaining_secs = (new_total - elapsed).clamp(1.0, new_total);
            }
        }
    }

    pub fn sync_custom_reminders(&mut self, config: &AppConfig) {
        let active_ids: Vec<String> = config
            .custom_reminders
            .iter()
            .map(|r| r.id.clone())
            .collect();
        self.custom_states.retain(|id, _| active_ids.contains(id));

        for rem in &config.custom_reminders {
            let needs_reset = match self.custom_states.get(&rem.id) {
                None => true,
                Some(rt) => rt.last_schedule != rem.schedule,
            };
            if needs_reset {
                let initial_secs = match rem.schedule {
                    ReminderSchedule::Interval { every_minutes } => {
                        (every_minutes.max(1) as f64) * 60.0
                    }
                    ReminderSchedule::OneShot { in_minutes } => (in_minutes.max(1) as f64) * 60.0,
                    ReminderSchedule::DailyTime { .. } => 0.0,
                };
                self.custom_states.insert(
                    rem.id.clone(),
                    CustomRuntime {
                        remaining_secs: initial_secs,
                        last_daily_fired_date: None,
                        last_schedule: rem.schedule.clone(),
                    },
                );
            }
        }
    }

    pub fn custom_remaining_secs(&self, id: &str) -> Option<f64> {
        self.custom_states.get(id).map(|rt| rt.remaining_secs)
    }

    pub fn toggle_pause(&mut self, lang: Language) {
        self.is_running = !self.is_running;
        self.last_tick = Instant::now();
        let s = i18n::t(lang);
        if self.is_running {
            self.set_toast(s.toast_timer_started);
        } else {
            self.set_toast(s.toast_timer_paused);
        }
    }

    pub fn reset_current(&mut self, config: &AppConfig) {
        match &self.phase {
            CyclePhase::Working => {
                if let Some(step) = self.current_step(config) {
                    let secs = (step.work_minutes.max(1) as f64) * 60.0;
                    self.total_secs = secs;
                    self.remaining_secs = secs;
                }
            }
            CyclePhase::OnBreak { .. } => {
                self.remaining_secs = self.total_secs;
            }
        }
        self.last_tick = Instant::now();
        self.set_toast(i18n::t(config.language).toast_timer_reset);
    }

    pub fn advance_to_next_step(&mut self, config: &AppConfig) {
        let enabled = Self::enabled_step_indices(config);
        if enabled.is_empty() {
            return;
        }
        let pos = enabled
            .iter()
            .position(|&idx| idx == self.current_step_index)
            .unwrap_or(0);
        let next_idx = enabled[(pos + 1) % enabled.len()];
        self.current_step_index = next_idx;
        let secs = (config.routine_steps[next_idx].work_minutes.max(1) as f64) * 60.0;
        self.phase = CyclePhase::Working;
        self.total_secs = secs;
        self.remaining_secs = secs;
        self.last_tick = Instant::now();
    }

    pub fn jump_to_step(&mut self, config: &AppConfig, step_index: usize) {
        if let Some(step) = config.routine_steps.get(step_index) {
            if step.enabled {
                self.current_step_index = step_index;
                let secs = (step.work_minutes.max(1) as f64) * 60.0;
                self.phase = CyclePhase::Working;
                self.total_secs = secs;
                self.remaining_secs = secs;
                self.last_tick = Instant::now();
                self.set_toast(i18n::fmt_toast_step(config.language, &step.title));
            }
        }
    }

    pub fn start_break_now(&mut self, minutes: u32, title: String, description: String, style: MascotStyle, from_routine: bool) {
        let secs = (minutes.max(1) as f64) * 60.0;
        self.phase = CyclePhase::OnBreak {
            title,
            description,
            style,
            from_routine,
        };
        self.total_secs = secs;
        self.remaining_secs = secs;
        self.is_running = true;
        self.last_tick = Instant::now();
    }

    pub fn trigger_test_alert(&mut self, config: &AppConfig) -> SchedulerEvent {
        let s = i18n::t(config.language);
        self.active_alerts.push_front(ActiveAlert {
            title: s.test_alert_title.to_string(),
            description: s.test_alert_desc.to_string(),
            style: MascotStyle::Stretch,
            break_minutes: 0,
            sound: Some(config.sound.clone()),
            source: AlertSource::Test,
        });
        SchedulerEvent {
            play_sound: Some(config.sound.clone()),
            is_break_finish_chime: false,
            attention_needed: true,
            config_dirty: false,
        }
    }

    pub fn trigger_custom_now(&mut self, rem: &CustomReminder, config: &AppConfig) -> SchedulerEvent {
        let s = i18n::t(config.language);
        let sound = rem
            .sound_override
            .clone()
            .unwrap_or_else(|| config.sound.clone());
        self.active_alerts.push_back(ActiveAlert {
            title: rem.title.clone(),
            description: if rem.note.trim().is_empty() {
                s.custom_fallback_desc.to_string()
            } else {
                rem.note.clone()
            },
            style: rem.style,
            break_minutes: rem.break_minutes,
            sound: Some(sound.clone()),
            source: AlertSource::CustomReminder {
                reminder_id: rem.id.clone(),
            },
        });
        SchedulerEvent {
            play_sound: Some(sound),
            is_break_finish_chime: false,
            attention_needed: true,
            config_dirty: false,
        }
    }

    pub fn complete_front_alert(&mut self, config: &mut AppConfig, start_break_if_available: bool) {
        let lang = config.language;
        let s = i18n::t(lang);
        if let Some(alert) = self.active_alerts.pop_front() {
            config.stats.ensure_today();
            match alert.source {
                AlertSource::RoutineStep { .. } => {
                    if start_break_if_available && alert.break_minutes > 0 {
                        self.start_break_now(
                            alert.break_minutes,
                            alert.title,
                            alert.description,
                            alert.style,
                            true,
                        );
                        self.set_toast(i18n::fmt_toast_break_started(lang, alert.break_minutes));
                    } else {
                        if alert.break_minutes > 0 {
                            config.stats.breaks_done += 1;
                        } else {
                            config.stats.stretches_done += 1;
                        }
                        config.save();
                        self.advance_to_next_step(config);
                        self.is_running = true;
                        self.set_toast(s.toast_great_continue);
                    }
                }
                AlertSource::CustomReminder { .. } => {
                    if start_break_if_available && alert.break_minutes > 0 {
                        self.start_break_now(
                            alert.break_minutes,
                            alert.title,
                            alert.description,
                            alert.style,
                            false,
                        );
                    } else {
                        config.stats.custom_done += 1;
                        config.save();
                        self.set_toast(s.toast_reminder_done);
                    }
                }
                AlertSource::BreakFinished => {
                    self.set_toast(s.toast_welcome_back);
                }
                AlertSource::Test => {
                    self.set_toast(s.toast_test_ok);
                }
            }
        }
    }

    pub fn snooze_front_alert(&mut self, config: &AppConfig) {
        let lang = config.language;
        let mins = config.snooze_minutes.max(1);
        if let Some(alert) = self.active_alerts.pop_front() {
            match alert.source {
                AlertSource::RoutineStep { .. } => {
                    self.phase = CyclePhase::Working;
                    self.total_secs = (mins as f64) * 60.0;
                    self.remaining_secs = self.total_secs;
                    self.is_running = true;
                    self.last_tick = Instant::now();
                    self.set_toast(i18n::fmt_toast_snoozed(lang, mins));
                }
                AlertSource::CustomReminder { .. } => {
                    let wake_at = Instant::now() + Duration::from_secs((mins as u64) * 60);
                    self.snoozed_custom.push((wake_at, alert));
                    self.set_toast(i18n::fmt_toast_rem_snoozed(lang, mins));
                }
                AlertSource::BreakFinished | AlertSource::Test => {}
            }
        } else if matches!(self.phase, CyclePhase::Working) {
            self.remaining_secs += (mins as f64) * 60.0;
            self.total_secs = self.total_secs.max(self.remaining_secs);
            self.set_toast(i18n::fmt_toast_added_mins(lang, mins));
        }
    }

    pub fn tick(&mut self, config: &mut AppConfig) -> SchedulerEvent {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f64().min(2.0);
        self.last_tick = now;

        let mut ev = SchedulerEvent::none();

        // 1. Check snoozed custom alerts
        let mut ready_snoozed = Vec::new();
        self.snoozed_custom.retain(|(wake_at, alert)| {
            if now >= *wake_at {
                ready_snoozed.push(alert.clone());
                false
            } else {
                true
            }
        });
        for alert in ready_snoozed {
            ev.play_sound = alert.sound.clone().or_else(|| Some(config.sound.clone()));
            ev.attention_needed = true;
            self.active_alerts.push_back(alert);
        }

        // 2. Main cycle tick (only when running and no blocking routine alert is open)
        let has_blocking_routine_alert = self
            .active_alerts
            .iter()
            .any(|a| matches!(a.source, AlertSource::RoutineStep { .. }));

        if self.is_running && !has_blocking_routine_alert {
            self.remaining_secs -= dt;
            if self.remaining_secs <= 0.0 {
                match self.phase.clone() {
                    CyclePhase::Working => {
                        if let Some(step) = self.current_step(config).cloned() {
                            if config.auto_start_break && step.break_minutes > 0 {
                                self.start_break_now(
                                    step.break_minutes,
                                    step.title.clone(),
                                    step.description.clone(),
                                    step.style,
                                    true,
                                );
                                self.set_toast(i18n::fmt_toast_auto_break(
                                    config.language,
                                    step.break_minutes,
                                    &step.title,
                                ));
                            } else {
                                self.remaining_secs = 0.0;
                                self.active_alerts.push_back(ActiveAlert {
                                    title: step.title,
                                    description: step.description,
                                    style: step.style,
                                    break_minutes: step.break_minutes,
                                    sound: Some(config.sound.clone()),
                                    source: AlertSource::RoutineStep {
                                        step_index: self.current_step_index,
                                    },
                                });
                            }
                            ev.play_sound = Some(config.sound.clone());
                            ev.attention_needed = true;
                        } else {
                            self.remaining_secs = 30.0 * 60.0;
                        }
                    }
                    CyclePhase::OnBreak {
                        title,
                        from_routine,
                        ..
                    } => {
                        config.stats.ensure_today();
                        config.stats.breaks_done += 1;
                        ev.config_dirty = true;
                        if from_routine {
                            self.advance_to_next_step(config);
                        } else {
                            let step_secs = self
                                .current_step(config)
                                .map(|s| (s.work_minutes.max(1) as f64) * 60.0)
                                .unwrap_or(30.0 * 60.0);
                            self.phase = CyclePhase::Working;
                            self.total_secs = step_secs;
                            self.remaining_secs = step_secs;
                        }
                        self.is_running = true;
                        let lang = config.language;
                        self.active_alerts.push_back(ActiveAlert {
                            title: i18n::t(lang).break_finished_title.to_string(),
                            description: i18n::fmt_break_finished_desc(lang, &title),
                            style: MascotStyle::Star,
                            break_minutes: 0,
                            sound: Some(config.sound.clone()),
                            source: AlertSource::BreakFinished,
                        });
                        ev.is_break_finish_chime = true;
                        ev.attention_needed = true;
                    }
                }
            }
        }

        // 3. Independent custom reminders tick
        let local_now = Local::now();
        let today = local_now.format("%Y-%m-%d").to_string();
        let cur_hour = local_now.hour() as u8;
        let cur_min = local_now.minute() as u8;

        for rem in &mut config.custom_reminders {
            if !rem.enabled {
                continue;
            }
            let rt = self.custom_states.entry(rem.id.clone()).or_insert_with(|| {
                let init_secs = match rem.schedule {
                    ReminderSchedule::Interval { every_minutes } => {
                        (every_minutes.max(1) as f64) * 60.0
                    }
                    ReminderSchedule::OneShot { in_minutes } => (in_minutes.max(1) as f64) * 60.0,
                    ReminderSchedule::DailyTime { .. } => 0.0,
                };
                CustomRuntime {
                    remaining_secs: init_secs,
                    last_daily_fired_date: None,
                    last_schedule: rem.schedule.clone(),
                }
            });

            let mut fired = false;
            match rem.schedule {
                ReminderSchedule::Interval { every_minutes } => {
                    rt.remaining_secs -= dt;
                    if rt.remaining_secs <= 0.0 {
                        fired = true;
                        rt.remaining_secs = (every_minutes.max(1) as f64) * 60.0;
                    }
                }
                ReminderSchedule::OneShot { in_minutes } => {
                    rt.remaining_secs -= dt;
                    if rt.remaining_secs <= 0.0 {
                        fired = true;
                        rem.enabled = false;
                        rt.remaining_secs = (in_minutes.max(1) as f64) * 60.0;
                        ev.config_dirty = true;
                    }
                }
                ReminderSchedule::DailyTime { hour, minute } => {
                    if cur_hour == hour && cur_min == minute {
                        if rt.last_daily_fired_date.as_deref() != Some(today.as_str()) {
                            fired = true;
                            rt.last_daily_fired_date = Some(today.clone());
                        }
                    }
                }
            }

            if fired {
                let sound = rem
                    .sound_override
                    .clone()
                    .unwrap_or_else(|| config.sound.clone());
                self.active_alerts.push_back(ActiveAlert {
                    title: rem.title.clone(),
                    description: if rem.note.trim().is_empty() {
                        i18n::t(config.language).custom_fallback_desc.to_string()
                    } else {
                        rem.note.clone()
                    },
                    style: rem.style,
                    break_minutes: rem.break_minutes,
                    sound: Some(sound.clone()),
                    source: AlertSource::CustomReminder {
                        reminder_id: rem.id.clone(),
                    },
                });
                ev.play_sound = Some(sound);
                ev.attention_needed = true;
            }
        }

        ev
    }

    pub fn progress_fraction(&self) -> f32 {
        if self.total_secs <= 0.001 {
            return 1.0;
        }
        (1.0 - (self.remaining_secs / self.total_secs)).clamp(0.0, 1.0) as f32
    }
}

pub fn format_mm_ss(secs: f64) -> String {
    let total = secs.max(0.0).ceil() as u64;
    let hours = total / 3600;
    let mins = (total % 3600) / 60;
    let s = total % 60;
    if hours > 0 {
        format!("{:02}:{:02}:{:02}", hours, mins, s)
    } else {
        format!("{:02}:{:02}", mins, s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_cycle_transitions_correctly() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.routine_steps.len(), 2);
        assert_eq!(cfg.routine_steps[0].work_minutes, 30);
        assert_eq!(cfg.routine_steps[0].break_minutes, 0);
        assert_eq!(cfg.routine_steps[1].work_minutes, 30);
        assert_eq!(cfg.routine_steps[1].break_minutes, 5);

        let mut sched = Scheduler::new(&cfg);
        assert_eq!(sched.current_step_index, 0);
        assert!((sched.remaining_secs - 1800.0).abs() < 1.0);

        // Simulate Step 1 firing
        sched.remaining_secs = 0.0;
        let ev = sched.tick(&mut cfg);
        assert!(ev.attention_needed);
        assert_eq!(sched.active_alerts.len(), 1);
        assert_eq!(sched.active_alerts[0].break_minutes, 0);

        // Complete Step 1 -> advances to Step 2 (30 min + 5 min break)
        sched.complete_front_alert(&mut cfg, true);
        assert_eq!(sched.current_step_index, 1);
        assert!((sched.remaining_secs - 1800.0).abs() < 1.0);

        // Simulate Step 2 firing
        sched.remaining_secs = 0.0;
        let ev2 = sched.tick(&mut cfg);
        assert!(ev2.attention_needed);
        assert_eq!(sched.active_alerts[0].break_minutes, 5);

        // Start 5-min break
        sched.complete_front_alert(&mut cfg, true);
        assert!(matches!(sched.phase, CyclePhase::OnBreak { .. }));
        assert!((sched.remaining_secs - 300.0).abs() < 1.0);

        // Finish 5-min break -> returns to Step 0
        sched.remaining_secs = 0.0;
        let ev3 = sched.tick(&mut cfg);
        assert!(ev3.is_break_finish_chime);
        assert_eq!(sched.current_step_index, 0);
        assert!(matches!(sched.phase, CyclePhase::Working));
    }

    #[test]
    fn format_mm_ss_works() {
        assert_eq!(format_mm_ss(0.0), "00:00");
        assert_eq!(format_mm_ss(300.0), "05:00");
        assert_eq!(format_mm_ss(1800.0), "30:00");
        assert_eq!(format_mm_ss(3661.0), "01:01:01");
    }
}

