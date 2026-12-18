use crate::i18n::{self, Language};
use chrono::Local;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeId {
    SakuraMilk,
    MatchaCream,
    LavenderNight,
    PeachSorbet,
    SkyMint,
    MidnightMocha,
}

impl ThemeId {
    pub const ALL: [ThemeId; 6] = [
        ThemeId::SakuraMilk,
        ThemeId::MatchaCream,
        ThemeId::PeachSorbet,
        ThemeId::SkyMint,
        ThemeId::LavenderNight,
        ThemeId::MidnightMocha,
    ];

    pub fn label(self, lang: Language) -> &'static str {
        match (lang, self) {
            (Language::Ru, ThemeId::SakuraMilk) => "Клубничный моти",
            (Language::Ru, ThemeId::MatchaCream) => "Матча-латте",
            (Language::Ru, ThemeId::PeachSorbet) => "Персиковое облако",
            (Language::Ru, ThemeId::SkyMint) => "Небесная мята",
            (Language::Ru, ThemeId::LavenderNight) => "Лавандовый сон (тёмная)",
            (Language::Ru, ThemeId::MidnightMocha) => "Полночный котик (тёмная)",
            (Language::En, ThemeId::SakuraMilk) => "Strawberry Mochi",
            (Language::En, ThemeId::MatchaCream) => "Matcha Latte",
            (Language::En, ThemeId::PeachSorbet) => "Peach Cloud",
            (Language::En, ThemeId::SkyMint) => "Sky Mint",
            (Language::En, ThemeId::LavenderNight) => "Lavender Night (dark)",
            (Language::En, ThemeId::MidnightMocha) => "Midnight Mocha (dark)",
        }
    }

    pub fn short_label(self, lang: Language) -> &'static str {
        match (lang, self) {
            (Language::Ru, ThemeId::SakuraMilk) => "Клубника",
            (Language::Ru, ThemeId::MatchaCream) => "Матча",
            (Language::Ru, ThemeId::PeachSorbet) => "Персик",
            (Language::Ru, ThemeId::SkyMint) => "Мята",
            (Language::Ru, ThemeId::LavenderNight) => "Лаванда",
            (Language::Ru, ThemeId::MidnightMocha) => "Мокко",
            (Language::En, ThemeId::SakuraMilk) => "Sakura",
            (Language::En, ThemeId::MatchaCream) => "Matcha",
            (Language::En, ThemeId::PeachSorbet) => "Peach",
            (Language::En, ThemeId::SkyMint) => "Mint",
            (Language::En, ThemeId::LavenderNight) => "Lavender",
            (Language::En, ThemeId::MidnightMocha) => "Mocha",
        }
    }

    pub fn next(self) -> Self {
        let idx = Self::ALL.iter().position(|&t| t == self).unwrap_or(0);
        Self::ALL[(idx + 1) % Self::ALL.len()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuiltInSound {
    #[serde(
        alias = "WarmKalimba",
        alias = "CrystalChime",
        alias = "CozyHarp",
        alias = "SoftMarimba"
    )]
    DefaultChime,
    SunHop,
}

impl BuiltInSound {
    pub const ALL: [BuiltInSound; 2] = [BuiltInSound::DefaultChime, BuiltInSound::SunHop];

    pub fn label(self, lang: Language) -> &'static str {
        match (lang, self) {
            (Language::Ru, BuiltInSound::DefaultChime) => "Основной звук уведомления",
            (Language::En, BuiltInSound::DefaultChime) => "Default notification chime",
            (_, BuiltInSound::SunHop) => "SunHop",
        }
    }

    pub fn description(self, lang: Language) -> &'static str {
        match (lang, self) {
            (Language::Ru, BuiltInSound::DefaultChime) => "Встроенный приятный сигнал уведомления",
            (Language::Ru, BuiltInSound::SunHop) => "Встроенный лёгкий игровой сигнал",
            (Language::En, BuiltInSound::DefaultChime) => "Built-in gentle notification chime",
            (Language::En, BuiltInSound::SunHop) => "Built-in upbeat playful chime",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SoundChoice {
    BuiltIn(BuiltInSound),
    Custom { id: String },
    Silent,
}

impl Default for SoundChoice {
    fn default() -> Self {
        SoundChoice::BuiltIn(BuiltInSound::DefaultChime)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomSoundEntry {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MascotStyle {
    Stretch,
    TeaBreak,
    Water,
    Eyes,
    Star,
}

impl MascotStyle {
    pub const ALL: [MascotStyle; 5] = [
        MascotStyle::Stretch,
        MascotStyle::TeaBreak,
        MascotStyle::Water,
        MascotStyle::Eyes,
        MascotStyle::Star,
    ];

    pub fn label(self, lang: Language) -> &'static str {
        match (lang, self) {
            (Language::Ru, MascotStyle::Stretch) => "Разминка",
            (Language::Ru, MascotStyle::TeaBreak) => "Перерыв с чаем",
            (Language::Ru, MascotStyle::Water) => "Водичка",
            (Language::Ru, MascotStyle::Eyes) => "Отдых глазам",
            (Language::Ru, MascotStyle::Star) => "Особая задача",
            (Language::En, MascotStyle::Stretch) => "Stretch",
            (Language::En, MascotStyle::TeaBreak) => "Tea break",
            (Language::En, MascotStyle::Water) => "Water",
            (Language::En, MascotStyle::Eyes) => "Eye rest",
            (Language::En, MascotStyle::Star) => "Special task",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutineStep {
    pub id: String,
    pub title: String,
    pub description: String,
    pub work_minutes: u32,
    pub break_minutes: u32,
    pub enabled: bool,
    pub style: MascotStyle,
}

impl RoutineStep {
    pub fn default_cycle(lang: Language) -> Vec<RoutineStep> {
        let s = i18n::t(lang);
        vec![
            RoutineStep {
                id: "default-stretch".to_string(),
                title: s.default_stretch_title.to_string(),
                description: s.default_stretch_desc.to_string(),
                work_minutes: 30,
                break_minutes: 0,
                enabled: true,
                style: MascotStyle::Stretch,
            },
            RoutineStep {
                id: "default-break".to_string(),
                title: s.default_break_title.to_string(),
                description: s.default_break_desc.to_string(),
                work_minutes: 30,
                break_minutes: 5,
                enabled: true,
                style: MascotStyle::TeaBreak,
            },
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReminderSchedule {
    Interval { every_minutes: u32 },
    DailyTime { hour: u8, minute: u8 },
    OneShot { in_minutes: u32 },
}

impl ReminderSchedule {
    pub fn summary(&self, lang: Language) -> String {
        match (lang, self) {
            (Language::Ru, ReminderSchedule::Interval { every_minutes }) => {
                format!("Каждые {} мин", every_minutes)
            }
            (Language::Ru, ReminderSchedule::DailyTime { hour, minute }) => {
                format!("Ежедневно в {:02}:{:02}", hour, minute)
            }
            (Language::Ru, ReminderSchedule::OneShot { in_minutes }) => {
                format!("Разово через {} мин", in_minutes)
            }
            (Language::En, ReminderSchedule::Interval { every_minutes }) => {
                format!("Every {} min", every_minutes)
            }
            (Language::En, ReminderSchedule::DailyTime { hour, minute }) => {
                format!("Daily at {:02}:{:02}", hour, minute)
            }
            (Language::En, ReminderSchedule::OneShot { in_minutes }) => {
                format!("Once in {} min", in_minutes)
            }
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomReminder {
    pub id: String,
    pub title: String,
    pub note: String,
    pub schedule: ReminderSchedule,
    pub break_minutes: u32,
    pub enabled: bool,
    pub style: MascotStyle,
    pub sound_override: Option<SoundChoice>,
}

impl CustomReminder {
    pub fn default_examples(lang: Language) -> Vec<CustomReminder> {
        let s = i18n::t(lang);
        vec![
            CustomReminder {
                id: Uuid::new_v4().to_string(),
                title: s.default_water_title.to_string(),
                note: s.default_water_note.to_string(),
                schedule: ReminderSchedule::Interval { every_minutes: 45 },
                break_minutes: 0,
                enabled: false,
                style: MascotStyle::Water,
                sound_override: None,
            },
            CustomReminder {
                id: Uuid::new_v4().to_string(),
                title: s.default_eyes_title.to_string(),
                note: s.default_eyes_note.to_string(),
                schedule: ReminderSchedule::Interval { every_minutes: 20 },
                break_minutes: 0,
                enabled: false,
                style: MascotStyle::Eyes,
                sound_override: None,
            },
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum HotkeyAction {
    TogglePause,
    ResetTimer,
    SkipPhase,
    Snooze,
    StartBreakNow,
    ToggleMute,
    ToggleWindow,
}

impl HotkeyAction {
    pub const ALL: [HotkeyAction; 7] = [
        HotkeyAction::TogglePause,
        HotkeyAction::ResetTimer,
        HotkeyAction::SkipPhase,
        HotkeyAction::Snooze,
        HotkeyAction::StartBreakNow,
        HotkeyAction::ToggleMute,
        HotkeyAction::ToggleWindow,
    ];

    pub fn label(self, lang: Language) -> &'static str {
        match (lang, self) {
            (Language::Ru, HotkeyAction::TogglePause) => "Старт / Пауза таймера",
            (Language::Ru, HotkeyAction::ResetTimer) => "Сбросить текущий таймер",
            (Language::Ru, HotkeyAction::SkipPhase) => "Следующий этап цикла",
            (Language::Ru, HotkeyAction::Snooze) => "Отложить напоминание (+5 мин)",
            (Language::Ru, HotkeyAction::StartBreakNow) => "Начать перерыв прямо сейчас",
            (Language::Ru, HotkeyAction::ToggleMute) => "Включить / выключить звук",
            (Language::Ru, HotkeyAction::ToggleWindow) => "Показать / свернуть окно",
            (Language::En, HotkeyAction::TogglePause) => "Start / Pause timer",
            (Language::En, HotkeyAction::ResetTimer) => "Reset current timer",
            (Language::En, HotkeyAction::SkipPhase) => "Next cycle step",
            (Language::En, HotkeyAction::Snooze) => "Snooze reminder (+5 min)",
            (Language::En, HotkeyAction::StartBreakNow) => "Start break right now",
            (Language::En, HotkeyAction::ToggleMute) => "Mute / Unmute sound",
            (Language::En, HotkeyAction::ToggleWindow) => "Show / Hide window",
        }
    }

    pub fn id_number(self) -> i32 {
        match self {
            HotkeyAction::TogglePause => 101,
            HotkeyAction::ResetTimer => 102,
            HotkeyAction::SkipPhase => 103,
            HotkeyAction::Snooze => 104,
            HotkeyAction::StartBreakNow => 105,
            HotkeyAction::ToggleMute => 106,
            HotkeyAction::ToggleWindow => 107,
        }
    }

    pub fn from_id_number(id: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.id_number() == id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeyCode {
    A, B, C, D, E, F, G, H, I, J, K, L, M,
    N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Num0, Num1, Num2, Num3, Num4, Num5, Num6, Num7, Num8, Num9,
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    Space,
    Enter,
    Tab,
    Backspace,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
}

impl KeyCode {
    pub fn label(self) -> &'static str {
        match self {
            KeyCode::A => "A",
            KeyCode::B => "B",
            KeyCode::C => "C",
            KeyCode::D => "D",
            KeyCode::E => "E",
            KeyCode::F => "F",
            KeyCode::G => "G",
            KeyCode::H => "H",
            KeyCode::I => "I",
            KeyCode::J => "J",
            KeyCode::K => "K",
            KeyCode::L => "L",
            KeyCode::M => "M",
            KeyCode::N => "N",
            KeyCode::O => "O",
            KeyCode::P => "P",
            KeyCode::Q => "Q",
            KeyCode::R => "R",
            KeyCode::S => "S",
            KeyCode::T => "T",
            KeyCode::U => "U",
            KeyCode::V => "V",
            KeyCode::W => "W",
            KeyCode::X => "X",
            KeyCode::Y => "Y",
            KeyCode::Z => "Z",
            KeyCode::Num0 => "0",
            KeyCode::Num1 => "1",
            KeyCode::Num2 => "2",
            KeyCode::Num3 => "3",
            KeyCode::Num4 => "4",
            KeyCode::Num5 => "5",
            KeyCode::Num6 => "6",
            KeyCode::Num7 => "7",
            KeyCode::Num8 => "8",
            KeyCode::Num9 => "9",
            KeyCode::F1 => "F1",
            KeyCode::F2 => "F2",
            KeyCode::F3 => "F3",
            KeyCode::F4 => "F4",
            KeyCode::F5 => "F5",
            KeyCode::F6 => "F6",
            KeyCode::F7 => "F7",
            KeyCode::F8 => "F8",
            KeyCode::F9 => "F9",
            KeyCode::F10 => "F10",
            KeyCode::F11 => "F11",
            KeyCode::F12 => "F12",
            KeyCode::Space => "Space",
            KeyCode::Enter => "Enter",
            KeyCode::Tab => "Tab",
            KeyCode::Backspace => "Backspace",
            KeyCode::ArrowUp => "Up",
            KeyCode::ArrowDown => "Down",
            KeyCode::ArrowLeft => "Left",
            KeyCode::ArrowRight => "Right",
        }
    }

    pub fn from_egui_key(key: egui::Key) -> Option<Self> {
        use egui::Key;
        match key {
            Key::A => Some(KeyCode::A),
            Key::B => Some(KeyCode::B),
            Key::C => Some(KeyCode::C),
            Key::D => Some(KeyCode::D),
            Key::E => Some(KeyCode::E),
            Key::F => Some(KeyCode::F),
            Key::G => Some(KeyCode::G),
            Key::H => Some(KeyCode::H),
            Key::I => Some(KeyCode::I),
            Key::J => Some(KeyCode::J),
            Key::K => Some(KeyCode::K),
            Key::L => Some(KeyCode::L),
            Key::M => Some(KeyCode::M),
            Key::N => Some(KeyCode::N),
            Key::O => Some(KeyCode::O),
            Key::P => Some(KeyCode::P),
            Key::Q => Some(KeyCode::Q),
            Key::R => Some(KeyCode::R),
            Key::S => Some(KeyCode::S),
            Key::T => Some(KeyCode::T),
            Key::U => Some(KeyCode::U),
            Key::V => Some(KeyCode::V),
            Key::W => Some(KeyCode::W),
            Key::X => Some(KeyCode::X),
            Key::Y => Some(KeyCode::Y),
            Key::Z => Some(KeyCode::Z),
            Key::Num0 => Some(KeyCode::Num0),
            Key::Num1 => Some(KeyCode::Num1),
            Key::Num2 => Some(KeyCode::Num2),
            Key::Num3 => Some(KeyCode::Num3),
            Key::Num4 => Some(KeyCode::Num4),
            Key::Num5 => Some(KeyCode::Num5),
            Key::Num6 => Some(KeyCode::Num6),
            Key::Num7 => Some(KeyCode::Num7),
            Key::Num8 => Some(KeyCode::Num8),
            Key::Num9 => Some(KeyCode::Num9),
            Key::F1 => Some(KeyCode::F1),
            Key::F2 => Some(KeyCode::F2),
            Key::F3 => Some(KeyCode::F3),
            Key::F4 => Some(KeyCode::F4),
            Key::F5 => Some(KeyCode::F5),
            Key::F6 => Some(KeyCode::F6),
            Key::F7 => Some(KeyCode::F7),
            Key::F8 => Some(KeyCode::F8),
            Key::F9 => Some(KeyCode::F9),
            Key::F10 => Some(KeyCode::F10),
            Key::F11 => Some(KeyCode::F11),
            Key::F12 => Some(KeyCode::F12),
            Key::Space => Some(KeyCode::Space),
            Key::Enter => Some(KeyCode::Enter),
            Key::Tab => Some(KeyCode::Tab),
            Key::Backspace => Some(KeyCode::Backspace),
            Key::ArrowUp => Some(KeyCode::ArrowUp),
            Key::ArrowDown => Some(KeyCode::ArrowDown),
            Key::ArrowLeft => Some(KeyCode::ArrowLeft),
            Key::ArrowRight => Some(KeyCode::ArrowRight),
            _ => None,
        }
    }

    pub fn to_egui_key(self) -> egui::Key {
        use egui::Key;
        match self {
            KeyCode::A => Key::A,
            KeyCode::B => Key::B,
            KeyCode::C => Key::C,
            KeyCode::D => Key::D,
            KeyCode::E => Key::E,
            KeyCode::F => Key::F,
            KeyCode::G => Key::G,
            KeyCode::H => Key::H,
            KeyCode::I => Key::I,
            KeyCode::J => Key::J,
            KeyCode::K => Key::K,
            KeyCode::L => Key::L,
            KeyCode::M => Key::M,
            KeyCode::N => Key::N,
            KeyCode::O => Key::O,
            KeyCode::P => Key::P,
            KeyCode::Q => Key::Q,
            KeyCode::R => Key::R,
            KeyCode::S => Key::S,
            KeyCode::T => Key::T,
            KeyCode::U => Key::U,
            KeyCode::V => Key::V,
            KeyCode::W => Key::W,
            KeyCode::X => Key::X,
            KeyCode::Y => Key::Y,
            KeyCode::Z => Key::Z,
            KeyCode::Num0 => Key::Num0,
            KeyCode::Num1 => Key::Num1,
            KeyCode::Num2 => Key::Num2,
            KeyCode::Num3 => Key::Num3,
            KeyCode::Num4 => Key::Num4,
            KeyCode::Num5 => Key::Num5,
            KeyCode::Num6 => Key::Num6,
            KeyCode::Num7 => Key::Num7,
            KeyCode::Num8 => Key::Num8,
            KeyCode::Num9 => Key::Num9,
            KeyCode::F1 => Key::F1,
            KeyCode::F2 => Key::F2,
            KeyCode::F3 => Key::F3,
            KeyCode::F4 => Key::F4,
            KeyCode::F5 => Key::F5,
            KeyCode::F6 => Key::F6,
            KeyCode::F7 => Key::F7,
            KeyCode::F8 => Key::F8,
            KeyCode::F9 => Key::F9,
            KeyCode::F10 => Key::F10,
            KeyCode::F11 => Key::F11,
            KeyCode::F12 => Key::F12,
            KeyCode::Space => Key::Space,
            KeyCode::Enter => Key::Enter,
            KeyCode::Tab => Key::Tab,
            KeyCode::Backspace => Key::Backspace,
            KeyCode::ArrowUp => Key::ArrowUp,
            KeyCode::ArrowDown => Key::ArrowDown,
            KeyCode::ArrowLeft => Key::ArrowLeft,
            KeyCode::ArrowRight => Key::ArrowRight,
        }
    }

    #[cfg(windows)]
    pub fn to_win_vk(self) -> u32 {
        match self {
            KeyCode::A => 0x41,
            KeyCode::B => 0x42,
            KeyCode::C => 0x43,
            KeyCode::D => 0x44,
            KeyCode::E => 0x45,
            KeyCode::F => 0x46,
            KeyCode::G => 0x47,
            KeyCode::H => 0x48,
            KeyCode::I => 0x49,
            KeyCode::J => 0x4A,
            KeyCode::K => 0x4B,
            KeyCode::L => 0x4C,
            KeyCode::M => 0x4D,
            KeyCode::N => 0x4E,
            KeyCode::O => 0x4F,
            KeyCode::P => 0x50,
            KeyCode::Q => 0x51,
            KeyCode::R => 0x52,
            KeyCode::S => 0x53,
            KeyCode::T => 0x54,
            KeyCode::U => 0x55,
            KeyCode::V => 0x56,
            KeyCode::W => 0x57,
            KeyCode::X => 0x58,
            KeyCode::Y => 0x59,
            KeyCode::Z => 0x5A,
            KeyCode::Num0 => 0x30,
            KeyCode::Num1 => 0x31,
            KeyCode::Num2 => 0x32,
            KeyCode::Num3 => 0x33,
            KeyCode::Num4 => 0x34,
            KeyCode::Num5 => 0x35,
            KeyCode::Num6 => 0x36,
            KeyCode::Num7 => 0x37,
            KeyCode::Num8 => 0x38,
            KeyCode::Num9 => 0x39,
            KeyCode::F1 => 0x70,
            KeyCode::F2 => 0x71,
            KeyCode::F3 => 0x72,
            KeyCode::F4 => 0x73,
            KeyCode::F5 => 0x74,
            KeyCode::F6 => 0x75,
            KeyCode::F7 => 0x76,
            KeyCode::F8 => 0x77,
            KeyCode::F9 => 0x78,
            KeyCode::F10 => 0x79,
            KeyCode::F11 => 0x7A,
            KeyCode::F12 => KeyCode::F12_VK,
            KeyCode::Space => 0x20,
            KeyCode::Enter => 0x0D,
            KeyCode::Tab => 0x09,
            KeyCode::Backspace => 0x08,
            KeyCode::ArrowUp => 0x26,
            KeyCode::ArrowDown => 0x28,
            KeyCode::ArrowLeft => 0x25,
            KeyCode::ArrowRight => 0x27,
        }
    }

    #[cfg(windows)]
    const F12_VK: u32 = 0x7B;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HotkeyBinding {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub key: KeyCode,
}

impl HotkeyBinding {
    pub fn new(ctrl: bool, alt: bool, shift: bool, key: KeyCode) -> Self {
        Self {
            ctrl,
            alt,
            shift,
            key,
        }
    }

    pub fn format_display(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        parts.push(self.key.label());
        parts.join(" + ")
    }

    pub fn has_modifier(&self) -> bool {
        self.ctrl || self.alt || self.shift
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub global_enabled: bool,
    pub bindings: BTreeMap<HotkeyAction, Option<HotkeyBinding>>,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        let mut bindings = BTreeMap::new();
        bindings.insert(
            HotkeyAction::TogglePause,
            Some(HotkeyBinding::new(true, true, false, KeyCode::Space)),
        );
        bindings.insert(
            HotkeyAction::ResetTimer,
            Some(HotkeyBinding::new(true, true, false, KeyCode::R)),
        );
        bindings.insert(
            HotkeyAction::SkipPhase,
            Some(HotkeyBinding::new(true, true, false, KeyCode::N)),
        );
        bindings.insert(
            HotkeyAction::Snooze,
            Some(HotkeyBinding::new(true, true, false, KeyCode::Z)),
        );
        bindings.insert(
            HotkeyAction::StartBreakNow,
            Some(HotkeyBinding::new(true, true, false, KeyCode::B)),
        );
        bindings.insert(
            HotkeyAction::ToggleMute,
            Some(HotkeyBinding::new(true, true, false, KeyCode::M)),
        );
        bindings.insert(
            HotkeyAction::ToggleWindow,
            Some(HotkeyBinding::new(true, true, false, KeyCode::H)),
        );
        Self {
            global_enabled: true,
            bindings,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyStats {
    pub date: String,
    pub stretches_done: u32,
    pub breaks_done: u32,
    pub custom_done: u32,
}

impl Default for DailyStats {
    fn default() -> Self {
        Self {
            date: today_str(),
            stretches_done: 0,
            breaks_done: 0,
            custom_done: 0,
        }
    }
}

impl DailyStats {
    pub fn ensure_today(&mut self) {
        let today = today_str();
        if self.date != today {
            self.date = today;
            self.stretches_done = 0;
            self.breaks_done = 0;
            self.custom_done = 0;
        }
    }
}

pub fn today_str() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub language: Language,
    pub theme: ThemeId,
    pub sound: SoundChoice,
    pub volume: f32,
    pub muted: bool,
    pub custom_sounds: Vec<CustomSoundEntry>,
    pub routine_steps: Vec<RoutineStep>,
    pub custom_reminders: Vec<CustomReminder>,
    pub hotkeys: HotkeyConfig,
    pub snooze_minutes: u32,
    pub auto_start_break: bool,
    pub bring_to_front_on_alert: bool,
    pub auto_start_timer: bool,
    pub minimize_to_tray_on_close: bool,
    pub stats: DailyStats,
}

impl Default for AppConfig {
    fn default() -> Self {
        let language = Language::detect_system();
        Self {
            language,
            theme: ThemeId::LavenderNight,
            sound: SoundChoice::BuiltIn(BuiltInSound::DefaultChime),
            volume: 0.72,
            muted: false,
            custom_sounds: Vec::new(),
            routine_steps: RoutineStep::default_cycle(language),
            custom_reminders: CustomReminder::default_examples(language),
            hotkeys: HotkeyConfig::default(),
            snooze_minutes: 5,
            auto_start_break: false,
            bring_to_front_on_alert: true,
            auto_start_timer: true,
            minimize_to_tray_on_close: true,
            stats: DailyStats::default(),
        }
    }
}

impl AppConfig {
    pub fn data_dir() -> PathBuf {
        if let Some(proj) = ProjectDirs::from("ru", "MochiBreak", "MochiBreak") {
            proj.data_dir().to_path_buf()
        } else {
            PathBuf::from("mochi_break_data")
        }
    }

    pub fn config_path() -> PathBuf {
        Self::data_dir().join("config.json")
    }

    pub fn sounds_dir() -> PathBuf {
        Self::data_dir().join("sounds")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
                if cfg.routine_steps.is_empty() {
                    cfg.routine_steps = RoutineStep::default_cycle(cfg.language);
                }
                cfg.stats.ensure_today();
                // Ensure all HotkeyAction keys exist
                let defaults = HotkeyConfig::default();
                for action in HotkeyAction::ALL {
                    cfg.hotkeys
                        .bindings
                        .entry(action)
                        .or_insert_with(|| defaults.bindings.get(&action).copied().flatten());
                }
                return cfg;
            }
        }
        Self::default()
    }

    /// Switches UI language and translates untouched default cycle steps & example reminders.
    pub fn switch_language(&mut self, new_lang: Language) {
        let old_lang = self.language;
        if old_lang == new_lang {
            return;
        }
        let old_s = i18n::t(old_lang);
        let new_s = i18n::t(new_lang);

        for step in &mut self.routine_steps {
            if step.title == old_s.default_stretch_title {
                step.title = new_s.default_stretch_title.to_string();
            } else if step.title == old_s.default_break_title {
                step.title = new_s.default_break_title.to_string();
            }
            if step.description == old_s.default_stretch_desc {
                step.description = new_s.default_stretch_desc.to_string();
            } else if step.description == old_s.default_break_desc {
                step.description = new_s.default_break_desc.to_string();
            }
        }

        for rem in &mut self.custom_reminders {
            if rem.title == old_s.default_water_title {
                rem.title = new_s.default_water_title.to_string();
            } else if rem.title == old_s.default_eyes_title {
                rem.title = new_s.default_eyes_title.to_string();
            }
            if rem.note == old_s.default_water_note {
                rem.note = new_s.default_water_note.to_string();
            } else if rem.note == old_s.default_eyes_note {
                rem.note = new_s.default_eyes_note.to_string();
            }
        }

        self.language = new_lang;
        self.save();
    }

    pub fn save(&self) {
        #[cfg(test)]
        {
            return;
        }
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let tmp_path = path.with_extension("json.tmp");
            if fs::write(&tmp_path, &json).is_ok() {
                if fs::rename(&tmp_path, &path).is_err() {
                    let _ = fs::write(&path, &json);
                    let _ = fs::remove_file(&tmp_path);
                }
            } else {
                let _ = fs::write(&path, &json);
            }
        }
    }

    pub fn resolve_sound_path(&self, id: &str) -> Option<PathBuf> {
        self.custom_sounds
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.path.clone())
    }
}
