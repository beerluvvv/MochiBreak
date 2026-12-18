use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Language {
    Ru,
    En,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::En, Language::Ru];

    /// Detects the default UI language from the OS.
    /// Russian Windows / locale -> `Language::Ru`, everything else (Europe, world) -> `Language::En`.
    pub fn detect_system() -> Self {
        #[cfg(windows)]
        {
            // Primary language ID is stored in the low 10 bits of LANGID.
            // LANG_RUSSIAN = 0x19.
            const LANG_RUSSIAN: u16 = 0x19;
            let lang_id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
            if (lang_id & 0x03FF) == LANG_RUSSIAN {
                Language::Ru
            } else {
                Language::En
            }
        }
        #[cfg(not(windows))]
        {
            for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
                if let Ok(val) = std::env::var(var) {
                    let lower = val.to_ascii_lowercase();
                    if lower.starts_with("ru") {
                        return Language::Ru;
                    }
                    if !lower.is_empty() && lower != "c" && lower != "posix" {
                        return Language::En;
                    }
                }
            }
            Language::En
        }
    }

    pub fn short_code(self) -> &'static str {
        match self {
            Language::Ru => "RU",
            Language::En => "EN",
        }
    }

    pub fn native_name(self) -> &'static str {
        match self {
            Language::Ru => "Русский",
            Language::En => "English",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Language::Ru => Language::En,
            Language::En => Language::Ru,
        }
    }
}

impl Default for Language {
    fn default() -> Self {
        Self::detect_system()
    }
}

pub struct Strings {
    // Window & Tray
    pub window_title: &'static str,
    pub tray_default_tip: &'static str,
    pub tray_open: &'static str,
    pub tray_toggle_pause: &'static str,
    pub tray_break_now: &'static str,
    pub tray_toggle_mute: &'static str,
    pub tray_quit: &'static str,
    pub tray_balloon_title: &'static str,
    pub tray_balloon_body: &'static str,
    pub tray_tip_fallback_step: &'static str,

    // Header & Nav
    pub subtitle: &'static str,
    pub header_theme_prefix: &'static str,
    pub header_theme_hover: &'static str,
    pub header_lang_hover: &'static str,
    pub sound_off: &'static str,
    pub sound_on: &'static str,
    pub tab_timer: &'static str,
    pub tab_cycle: &'static str,
    pub tab_reminders: &'static str,
    pub tab_settings: &'static str,

    // Timer tab
    pub badge_until_stretch: &'static str,
    pub badge_paused: &'static str,
    pub badge_no_steps: &'static str,
    pub no_steps_hint: &'static str,
    pub badge_on_break: &'static str,
    pub speech_paused: &'static str,
    pub speech_break: &'static str,
    pub speech_working: &'static str,
    pub btn_pause: &'static str,
    pub btn_start: &'static str,
    pub btn_reset: &'static str,
    pub btn_finish_break: &'static str,
    pub btn_next_step: &'static str,
    pub btn_break_5m: &'static str,
    pub btn_test_alert: &'static str,
    pub btn_test_alert_hover: &'static str,
    pub quick_break_title: &'static str,
    pub quick_break_desc: &'static str,
    pub unscheduled_break_title: &'static str,
    pub unscheduled_break_desc: &'static str,
    pub section_current_cycle: &'static str,
    pub btn_edit_cycle: &'static str,
    pub step_card_hover: &'static str,
    pub section_active_reminders: &'static str,
    pub btn_add_custom: &'static str,
    pub no_active_reminders_hint: &'static str,

    // Cycle tab
    pub cycle_title: &'static str,
    pub cycle_desc: &'static str,
    pub btn_add_step: &'static str,
    pub new_step_title: &'static str,
    pub new_step_desc: &'static str,
    pub btn_reset_default_cycle: &'static str,
    pub toast_default_cycle_restored: &'static str,
    pub active_now_badge: &'static str,
    pub btn_delete: &'static str,
    pub btn_down: &'static str,
    pub btn_up: &'static str,
    pub field_task: &'static str,
    pub field_hint: &'static str,
    pub field_remind_in: &'static str,
    pub field_break_duration: &'static str,
    pub no_timer_preset: &'static str,
    pub field_mascot_mood: &'static str,
    pub unit_min: &'static str,
    pub unit_min_short: &'static str,
    pub unit_hour_short: &'static str,

    // Reminders tab
    pub rem_add_title: &'static str,
    pub rem_add_desc: &'static str,
    pub field_name: &'static str,
    pub rem_name_hint: &'static str,
    pub field_note: &'static str,
    pub rem_note_hint: &'static str,
    pub field_type: &'static str,
    pub rem_kind_interval: &'static str,
    pub rem_kind_daily: &'static str,
    pub rem_kind_oneshot: &'static str,
    pub field_every: &'static str,
    pub field_time: &'static str,
    pub field_in: &'static str,
    pub field_break_timer_opt: &'static str,
    pub field_break_short: &'static str,
    pub field_style: &'static str,
    pub btn_add_reminder: &'static str,
    pub toast_reminder_added: &'static str,
    pub rem_empty_list: &'static str,
    pub btn_collapse: &'static str,
    pub btn_edit: &'static str,
    pub btn_test: &'static str,

    // Settings tab
    pub settings_lang_title: &'static str,
    pub settings_lang_desc: &'static str,
    pub settings_themes_title: &'static str,
    pub settings_themes_desc: &'static str,
    pub theme_selected: &'static str,
    pub settings_sound_title: &'static str,
    pub settings_sound_desc: &'static str,
    pub field_volume: &'static str,
    pub check_mute: &'static str,
    pub btn_preview_sound: &'static str,
    pub custom_sound_prefix: &'static str,
    pub btn_upload_sound: &'static str,
    pub btn_silent_selected: &'static str,
    pub btn_silent: &'static str,
    pub settings_hotkeys_title: &'static str,
    pub settings_hotkeys_desc: &'static str,
    pub btn_reset_defaults: &'static str,
    pub toast_hotkeys_reset: &'static str,
    pub check_global_hotkeys: &'static str,
    pub btn_clear: &'static str,
    pub hotkey_press_keys: &'static str,
    pub hotkey_unbound: &'static str,
    pub status_global: &'static str,
    pub status_in_app: &'static str,
    pub status_conflict: &'static str,
    pub settings_behavior_title: &'static str,
    pub field_snooze_by: &'static str,
    pub check_minimize_to_tray: &'static str,
    pub check_corner_popup: &'static str,
    pub check_auto_start_break: &'static str,
    pub check_auto_start_timer: &'static str,
    pub btn_minimize_now: &'static str,
    pub btn_quit_full: &'static str,

    // Alert modal & Corner popup
    pub alert_badge_stretch: &'static str,
    pub alert_badge_custom: &'static str,
    pub alert_badge_break_done: &'static str,
    pub alert_badge_test: &'static str,
    pub btn_skip_break: &'static str,
    pub btn_done_stretched: &'static str,
    pub btn_done: &'static str,
    pub btn_replay_sound: &'static str,
    pub popup_done: &'static str,
    pub popup_got_it: &'static str,
    pub popup_open: &'static str,

    // Scheduler toasts & alerts
    pub toast_timer_started: &'static str,
    pub toast_timer_paused: &'static str,
    pub toast_timer_reset: &'static str,
    pub toast_next_step: &'static str,
    pub toast_quick_break_started: &'static str,
    pub toast_sound_muted: &'static str,
    pub toast_sound_unmuted: &'static str,
    pub test_alert_title: &'static str,
    pub test_alert_desc: &'static str,
    pub custom_fallback_desc: &'static str,
    pub toast_great_continue: &'static str,
    pub toast_reminder_done: &'static str,
    pub toast_welcome_back: &'static str,
    pub toast_test_ok: &'static str,
    pub break_finished_title: &'static str,

    // Audio dialog & errors
    pub audio_dialog_title: &'static str,
    pub audio_dialog_filter: &'static str,
    pub audio_default_name: &'static str,
    pub audio_err_open: &'static str,
    pub audio_err_decode: &'static str,
    pub audio_err_mkdir: &'static str,
    pub audio_err_copy: &'static str,

    // Default cycle & examples
    pub default_stretch_title: &'static str,
    pub default_stretch_desc: &'static str,
    pub default_break_title: &'static str,
    pub default_break_desc: &'static str,
    pub default_water_title: &'static str,
    pub default_water_note: &'static str,
    pub default_eyes_title: &'static str,
    pub default_eyes_note: &'static str,
}

static RU: Strings = Strings {
    window_title: "MochiBreak — Напоминания о разминке",
    tray_default_tip: "MochiBreak — Напоминания о разминке",
    tray_open: "Открыть MochiBreak",
    tray_toggle_pause: "Старт / Пауза таймера",
    tray_break_now: "Перерыв 5 мин сейчас",
    tray_toggle_mute: "Включить / выключить звук",
    tray_quit: "Выход",
    tray_balloon_title: "MochiBreak работает в трее",
    tray_balloon_body: "Таймер продолжает идти! Нажми на котика в трее, чтобы вернуть окно, или ПКМ -> Выход.",
    tray_tip_fallback_step: "Разминка",

    subtitle: "Уютные напоминания о разминке и перерывах",
    header_theme_prefix: "Тема",
    header_theme_hover: "Нажми, чтобы переключить тему",
    header_lang_hover: "Сменить язык интерфейса (RU / EN)",
    sound_off: "Звук: Выкл",
    sound_on: "Звук: Вкл",
    tab_timer: "Таймер",
    tab_cycle: "Цикл",
    tab_reminders: "Напоминания",
    tab_settings: "Настройки",

    badge_until_stretch: "До разминки",
    badge_paused: "Таймер на паузе",
    badge_no_steps: "Нет активных этапов",
    no_steps_hint: "Включи этап во вкладке «Цикл»",
    badge_on_break: "Идёт перерыв — отдыхай!",
    speech_paused: "Моти дремлет... Нажми Старт!",
    speech_break: "Отдохни и попей вкусного чаю!",
    speech_working: "Работаем спокойно, я напомню!",
    btn_pause: "Пауза",
    btn_start: "Старт",
    btn_reset: "Сброс",
    btn_finish_break: "Завершить перерыв",
    btn_next_step: "Следующий этап",
    btn_break_5m: "Перерыв 5 мин",
    btn_test_alert: "Тест уведомления",
    btn_test_alert_hover: "Проверить звук и всплывающую карточку справа внизу",
    quick_break_title: "Быстрый перерыв",
    quick_break_desc: "Разомнись, сделай глубокий вдох и отдохни 5 минут!",
    unscheduled_break_title: "Внеплановый перерыв",
    unscheduled_break_desc: "Потянись, посмотри вдаль и переключи внимание на 5 минут!",
    section_current_cycle: "Текущий цикл разминок",
    btn_edit_cycle: "Изменить цикл",
    step_card_hover: "Нажми, чтобы перейти к этому этапу",
    section_active_reminders: "Активные личные напоминания",
    btn_add_custom: "+ Добавить своё",
    no_active_reminders_hint: "Пока нет включённых личных напоминаний. Можно добавить «Выпить воды», «Гимнастику для глаз» или любое другое во вкладке «Напоминания»!",

    cycle_title: "Настройка цикла разминок и перерывов",
    cycle_desc: "Этапы повторяются по кругу. Настрой интервалы, названия, подсказки и длительность перерыва под свой ритм.",
    btn_add_step: "+ Добавить этап в цикл",
    new_step_title: "Новый этап разминки",
    new_step_desc: "Сделай паузу, потянись и улыбнись!",
    btn_reset_default_cycle: "Стандартный цикл (30 / 30 + 5 мин)",
    toast_default_cycle_restored: "Восстановлен стандартный цикл",
    active_now_badge: "Сейчас активен",
    btn_delete: "Удалить",
    btn_down: "Вниз",
    btn_up: "Вверх",
    field_task: "Задача:",
    field_hint: "Подсказка:",
    field_remind_in: "Напомнить через:",
    field_break_duration: "Длительность перерыва:",
    no_timer_preset: "Без таймера",
    field_mascot_mood: "Настроение Моти:",
    unit_min: "мин",
    unit_min_short: "м",
    unit_hour_short: "ч",

    rem_add_title: "Добавить своё напоминание",
    rem_add_desc: "Создай дополнительные напоминания: регулярные (вода, глаза, осанка), на конкретное время дня (витамины, обед) или разовый таймер.",
    field_name: "Название:",
    rem_name_hint: "Например: Выпить стакан воды / Проверить осанку",
    field_note: "Заметка:",
    rem_note_hint: "Необязательное тёплое сообщение для себя",
    field_type: "Тип:",
    rem_kind_interval: "Повторять по интервалу",
    rem_kind_daily: "Каждый день в ЧЧ:ММ",
    rem_kind_oneshot: "Разовый таймер",
    field_every: "Каждые:",
    field_time: "Время:",
    field_in: "Через:",
    field_break_timer_opt: "Таймер перерыва (0 = без таймера):",
    field_break_short: "Перерыв:",
    field_style: "Стиль:",
    btn_add_reminder: "+ Добавить напоминание",
    toast_reminder_added: "Напоминание добавлено!",
    rem_empty_list: "Список своих напоминаний пока пуст — создай первое выше!",
    btn_collapse: "Свернуть",
    btn_edit: "Изменить",
    btn_test: "Тест",

    settings_lang_title: "Язык интерфейса / Language",
    settings_lang_desc: "При первом запуске выбирается автоматически по языку Windows (русский для RU, английский для остальных стран).",
    settings_themes_title: "Тема оформления",
    settings_themes_desc: "Выбери уютную светлую или мягкую тёмную палитру.",
    theme_selected: "Выбрана",
    settings_sound_title: "Звук уведомлений",
    settings_sound_desc: "Используй встроенный звук уведомления или загрузи свой файл (WAV, MP3, OGG, FLAC).",
    field_volume: "Громкость:",
    check_mute: "Отключить звук",
    btn_preview_sound: "Прослушать",
    custom_sound_prefix: "Мой звук",
    btn_upload_sound: "+ Загрузить свой звук (WAV / MP3 / OGG / FLAC)",
    btn_silent_selected: "Без звука (выбрано)",
    btn_silent: "Без звука",
    settings_hotkeys_title: "Комбинации клавиш",
    settings_hotkeys_desc: "Нажми на кнопку с сочетанием, затем нажми нужную комбинацию клавиш (Esc — отмена).",
    btn_reset_defaults: "Сбросить по умолчанию",
    toast_hotkeys_reset: "Горячие клавиши сброшены",
    check_global_hotkeys: "Глобальные горячие клавиши (работают даже когда окно свёрнуто; требуется Ctrl / Alt / Shift или F1–F12)",
    btn_clear: "Очистить",
    hotkey_press_keys: "Нажмите клавиши...",
    hotkey_unbound: "Не назначено",
    status_global: "Глобально",
    status_in_app: "В окне",
    status_conflict: "Занято в ОС",
    settings_behavior_title: "Поведение приложения",
    field_snooze_by: "Откладывать напоминание на:",
    check_minimize_to_tray: "Сворачивать в трей при нажатии «Закрыть» (×) вместо выхода",
    check_corner_popup: "Показывать красивую карточку уведомления справа внизу поверх всех окон",
    check_auto_start_break: "Автоматически запускать обратный отсчёт перерыва (без нажатия кнопки)",
    check_auto_start_timer: "Запускать таймер автоматически при открытии приложения",
    btn_minimize_now: "Свернуть в трей сейчас",
    btn_quit_full: "Выйти из приложения полностью",

    alert_badge_stretch: "Пора размяться!",
    alert_badge_custom: "Твоё напоминание",
    alert_badge_break_done: "Перерыв окончен",
    alert_badge_test: "Тестовое уведомление",
    btn_skip_break: "Пропустить перерыв",
    btn_done_stretched: "Готово, я размялся!",
    btn_done: "Готово!",
    btn_replay_sound: "Повторить звук",
    popup_done: "Готово",
    popup_got_it: "Понятно!",
    popup_open: "Открыть",

    toast_timer_started: "Таймер запущен",
    toast_timer_paused: "Таймер на паузе",
    toast_timer_reset: "Текущий таймер сброшен",
    toast_next_step: "Переключено на следующий этап",
    toast_quick_break_started: "Запущен перерыв на 5 минут!",
    toast_sound_muted: "Звук уведомлений выключен",
    toast_sound_unmuted: "Звук уведомлений включён",
    test_alert_title: "Тестовое напоминание!",
    test_alert_desc: "Вот так Моти будет звать тебя размяться или сделать уютный перерыв.",
    custom_fallback_desc: "Время выполнить твоё напоминание!",
    toast_great_continue: "Отлично! Продолжаем цикл",
    toast_reminder_done: "Напоминание выполнено!",
    toast_welcome_back: "С возвращением к делам!",
    toast_test_ok: "Проверка уведомления прошла отлично!",
    break_finished_title: "Перерыв завершён!",

    audio_dialog_title: "Выберите приятный звук уведомления",
    audio_dialog_filter: "Аудиофайлы",
    audio_default_name: "Мой звук",
    audio_err_open: "Не удалось открыть файл",
    audio_err_decode: "Формат аудио не поддерживается или файл повреждён",
    audio_err_mkdir: "Ошибка создания папки звуков",
    audio_err_copy: "Не удалось скопировать звук",

    default_stretch_title: "Встать и размяться",
    default_stretch_desc: "Встань из-за стола, потянись вверх, разомни шею, плечи и спину — сделай пару шагов по комнате.",
    default_break_title: "Размяться и переключить внимание",
    default_break_desc: "Пора сделать 5-минутный перерыв: разомнись, посмотри в окно вдаль, выпей воды или завари чай и дай голове отдохнуть!",
    default_water_title: "Выпить стакан воды",
    default_water_note: "Сделай несколько глотков чистой воды — организм скажет спасибо!",
    default_eyes_title: "Гимнастика для глаз (20-20-20)",
    default_eyes_note: "Посмотри на объект вдали минимум 20 секунд и мягко поморгай.",
};

static EN: Strings = Strings {
    window_title: "MochiBreak — Stretch & Break Reminders",
    tray_default_tip: "MochiBreak — Stretch & Break Reminders",
    tray_open: "Open MochiBreak",
    tray_toggle_pause: "Start / Pause timer",
    tray_break_now: "Take 5 min break now",
    tray_toggle_mute: "Mute / Unmute sound",
    tray_quit: "Quit",
    tray_balloon_title: "MochiBreak is running in tray",
    tray_balloon_body: "Timer keeps running! Click the cat icon to restore, or right-click -> Quit.",
    tray_tip_fallback_step: "Stretch",

    subtitle: "Cozy stretch & break reminders",
    header_theme_prefix: "Theme",
    header_theme_hover: "Click to cycle theme",
    header_lang_hover: "Switch interface language (EN / RU)",
    sound_off: "Sound: Off",
    sound_on: "Sound: On",
    tab_timer: "Timer",
    tab_cycle: "Cycle",
    tab_reminders: "Reminders",
    tab_settings: "Settings",

    badge_until_stretch: "Until stretch",
    badge_paused: "Timer paused",
    badge_no_steps: "No active steps",
    no_steps_hint: "Enable a step in the Cycle tab",
    badge_on_break: "Break time — relax!",
    speech_paused: "Mochi is napping... Hit Start!",
    speech_break: "Rest up and enjoy some tea!",
    speech_working: "Focus calmly, I'll remind you!",
    btn_pause: "Pause",
    btn_start: "Start",
    btn_reset: "Reset",
    btn_finish_break: "Finish break",
    btn_next_step: "Next step",
    btn_break_5m: "5 min break",
    btn_test_alert: "Test alert",
    btn_test_alert_hover: "Preview sound and bottom-right popup card",
    quick_break_title: "Quick break",
    quick_break_desc: "Stretch, take a deep breath, and rest for 5 minutes!",
    unscheduled_break_title: "Spontaneous break",
    unscheduled_break_desc: "Stretch, look into the distance, and unwind for 5 minutes!",
    section_current_cycle: "Current stretch cycle",
    btn_edit_cycle: "Edit cycle",
    step_card_hover: "Click to jump to this step",
    section_active_reminders: "Active personal reminders",
    btn_add_custom: "+ Add custom",
    no_active_reminders_hint: "No active personal reminders yet. You can add \"Drink water\", \"Eye exercise\" or any other in the Reminders tab!",

    cycle_title: "Stretch & break cycle setup",
    cycle_desc: "Steps repeat in a loop. Customize intervals, titles, tips, and break durations to match your rhythm.",
    btn_add_step: "+ Add step to cycle",
    new_step_title: "New stretch step",
    new_step_desc: "Take a pause, stretch out, and smile!",
    btn_reset_default_cycle: "Default cycle (30 / 30 + 5 min)",
    toast_default_cycle_restored: "Default cycle restored",
    active_now_badge: "Active now",
    btn_delete: "Delete",
    btn_down: "Down",
    btn_up: "Up",
    field_task: "Task:",
    field_hint: "Hint:",
    field_remind_in: "Remind after:",
    field_break_duration: "Break duration:",
    no_timer_preset: "No timer",
    field_mascot_mood: "Mochi mood:",
    unit_min: "min",
    unit_min_short: "m",
    unit_hour_short: "h",

    rem_add_title: "Add personal reminder",
    rem_add_desc: "Create extra reminders: recurring intervals (water, eyes, posture), daily time (vitamins, lunch), or a one-shot timer.",
    field_name: "Title:",
    rem_name_hint: "e.g. Drink a glass of water / Check posture",
    field_note: "Note:",
    rem_note_hint: "Optional friendly note for yourself",
    field_type: "Type:",
    rem_kind_interval: "Repeat on interval",
    rem_kind_daily: "Daily at HH:MM",
    rem_kind_oneshot: "One-shot timer",
    field_every: "Every:",
    field_time: "Time:",
    field_in: "In:",
    field_break_timer_opt: "Break timer (0 = no timer):",
    field_break_short: "Break:",
    field_style: "Style:",
    btn_add_reminder: "+ Add reminder",
    toast_reminder_added: "Reminder added!",
    rem_empty_list: "Your personal reminders list is empty — create one above!",
    btn_collapse: "Collapse",
    btn_edit: "Edit",
    btn_test: "Test",

    settings_lang_title: "Language / Язык интерфейса",
    settings_lang_desc: "Automatically detected from your Windows language on first launch (Russian for RU, English for all other regions).",
    settings_themes_title: "Color theme",
    settings_themes_desc: "Choose a cozy light or soft dark palette.",
    theme_selected: "Selected",
    settings_sound_title: "Notification sound",
    settings_sound_desc: "Use a built-in chime or upload your own audio file (WAV, MP3, OGG, FLAC).",
    field_volume: "Volume:",
    check_mute: "Mute sound",
    btn_preview_sound: "Preview",
    custom_sound_prefix: "My sound",
    btn_upload_sound: "+ Upload custom sound (WAV / MP3 / OGG / FLAC)",
    btn_silent_selected: "Silent (selected)",
    btn_silent: "Silent",
    settings_hotkeys_title: "Keyboard shortcuts",
    settings_hotkeys_desc: "Click a shortcut button, then press your desired key combination (Esc to cancel).",
    btn_reset_defaults: "Reset defaults",
    toast_hotkeys_reset: "Hotkeys reset to defaults",
    check_global_hotkeys: "Global hotkeys (work even when minimized; requires Ctrl / Alt / Shift or F1–F12)",
    btn_clear: "Clear",
    hotkey_press_keys: "Press keys...",
    hotkey_unbound: "Not set",
    status_global: "Global",
    status_in_app: "In-app",
    status_conflict: "OS conflict",
    settings_behavior_title: "App behavior",
    field_snooze_by: "Snooze reminder by:",
    check_minimize_to_tray: "Minimize to system tray when clicking Close (×) instead of quitting",
    check_corner_popup: "Show corner popup card on top of all windows",
    check_auto_start_break: "Automatically start break countdown (without clicking Start)",
    check_auto_start_timer: "Start timer automatically on app launch",
    btn_minimize_now: "Minimize to tray now",
    btn_quit_full: "Quit app completely",

    alert_badge_stretch: "Time to stretch!",
    alert_badge_custom: "Personal reminder",
    alert_badge_break_done: "Break finished",
    alert_badge_test: "Test notification",
    btn_skip_break: "Skip break",
    btn_done_stretched: "Done, I stretched!",
    btn_done: "Done!",
    btn_replay_sound: "Replay sound",
    popup_done: "Done",
    popup_got_it: "Got it!",
    popup_open: "Open",

    toast_timer_started: "Timer started",
    toast_timer_paused: "Timer paused",
    toast_timer_reset: "Current timer reset",
    toast_next_step: "Switched to next step",
    toast_quick_break_started: "5-minute break started!",
    toast_sound_muted: "Notification sound muted",
    toast_sound_unmuted: "Notification sound unmuted",
    test_alert_title: "Test reminder!",
    test_alert_desc: "This is how Mochi will remind you to stretch or take a cozy break.",
    custom_fallback_desc: "Time for your reminder!",
    toast_great_continue: "Awesome! Continuing cycle",
    toast_reminder_done: "Reminder completed!",
    toast_welcome_back: "Welcome back to work!",
    toast_test_ok: "Notification test passed!",
    break_finished_title: "Break finished!",

    audio_dialog_title: "Choose a notification sound",
    audio_dialog_filter: "Audio files",
    audio_default_name: "My sound",
    audio_err_open: "Failed to open file",
    audio_err_decode: "Unsupported audio format or corrupted file",
    audio_err_mkdir: "Failed to create sounds folder",
    audio_err_copy: "Failed to copy sound file",

    default_stretch_title: "Stand up & stretch",
    default_stretch_desc: "Step away from your desk, reach up, loosen your neck, shoulders, and back — take a few steps around the room.",
    default_break_title: "Stretch & rest your mind",
    default_break_desc: "Time for a 5-minute break: stretch out, look out the window into the distance, grab water or tea, and let your mind recharge!",
    default_water_title: "Drink a glass of water",
    default_water_note: "Take a few sips of fresh water — your body will thank you!",
    default_eyes_title: "Eye exercise (20-20-20)",
    default_eyes_note: "Look at something far away for at least 20 seconds and blink gently.",
};

pub fn t(lang: Language) -> &'static Strings {
    match lang {
        Language::Ru => &RU,
        Language::En => &EN,
    }
}

// Formatting helpers

pub fn fmt_today_stats(lang: Language, stretches: u32, breaks: u32) -> String {
    match lang {
        Language::Ru => format!("Сегодня: {} разм. · {} перер.", stretches, breaks),
        Language::En => format!("Today: {} str. · {} brk.", stretches, breaks),
    }
}

pub fn fmt_until_break(lang: Language, mins: u32) -> String {
    match lang {
        Language::Ru => format!("До перерыва ({} мин)", mins),
        Language::En => format!("Until break ({} min)", mins),
    }
}

pub fn fmt_break_mins(lang: Language, mins: u32) -> String {
    match lang {
        Language::Ru => format!("Перерыв {} мин", mins),
        Language::En => format!("{} min break", mins),
    }
}

pub fn fmt_start_break_mins(lang: Language, mins: u32) -> String {
    match lang {
        Language::Ru => format!("Начать перерыв ({} мин)", mins),
        Language::En => format!("Start break ({} min)", mins),
    }
}

pub fn fmt_snooze_btn(lang: Language, mins: u32) -> String {
    match lang {
        Language::Ru => format!("Отложить (+{} мин)", mins),
        Language::En => format!("Snooze (+{} min)", mins),
    }
}

pub fn fmt_popup_snooze(lang: Language, mins: u32) -> String {
    match lang {
        Language::Ru => format!("+{} мин", mins),
        Language::En => format!("+{} min", mins),
    }
}

pub fn fmt_queue_more(lang: Language, count: usize) -> String {
    match lang {
        Language::Ru => format!("Ещё уведомлений в очереди: {}", count),
        Language::En => format!("More alerts in queue: {}", count),
    }
}

pub fn fmt_step_timing(lang: Language, work_min: u32, break_min: u32) -> String {
    match (lang, break_min > 0) {
        (Language::Ru, true) => format!("Через {} мин · перерыв {} мин", work_min, break_min),
        (Language::Ru, false) => format!("Через {} мин · быстрая разминка", work_min),
        (Language::En, true) => format!("In {} min · {} min break", work_min, break_min),
        (Language::En, false) => format!("In {} min · quick stretch", work_min),
    }
}

pub fn fmt_in_time(lang: Language, mm_ss: &str) -> String {
    match lang {
        Language::Ru => format!("через {}", mm_ss),
        Language::En => format!("in {}", mm_ss),
    }
}

pub fn fmt_at_time(lang: Language, hour: u8, minute: u8) -> String {
    match lang {
        Language::Ru => format!("в {:02}:{:02}", hour, minute),
        Language::En => format!("at {:02}:{:02}", hour, minute),
    }
}

pub fn fmt_step_number(lang: Language, n: usize) -> String {
    match lang {
        Language::Ru => format!("Этап {}", n),
        Language::En => format!("Step {}", n),
    }
}

pub fn fmt_tray_paused(lang: Language, time_str: &str) -> String {
    match lang {
        Language::Ru => format!("MochiBreak — Пауза ({})", time_str),
        Language::En => format!("MochiBreak — Paused ({})", time_str),
    }
}

pub fn fmt_tray_break(lang: Language, time_str: &str) -> String {
    match lang {
        Language::Ru => format!("MochiBreak — Перерыв ({})", time_str),
        Language::En => format!("MochiBreak — Break ({})", time_str),
    }
}

pub fn fmt_toast_step(lang: Language, title: &str) -> String {
    match lang {
        Language::Ru => format!("Этап: {}", title),
        Language::En => format!("Step: {}", title),
    }
}

pub fn fmt_toast_break_started(lang: Language, mins: u32) -> String {
    match lang {
        Language::Ru => format!("Перерыв {} мин начался!", mins),
        Language::En => format!("{}-minute break started!", mins),
    }
}

pub fn fmt_toast_auto_break(lang: Language, mins: u32, title: &str) -> String {
    match lang {
        Language::Ru => format!("Начался перерыв ({} мин): {}", mins, title),
        Language::En => format!("Break started ({} min): {}", mins, title),
    }
}

pub fn fmt_toast_snoozed(lang: Language, mins: u32) -> String {
    match lang {
        Language::Ru => format!("Отложено на {} мин", mins),
        Language::En => format!("Snoozed for {} min", mins),
    }
}

pub fn fmt_toast_rem_snoozed(lang: Language, mins: u32) -> String {
    match lang {
        Language::Ru => format!("Напоминание отложено на {} мин", mins),
        Language::En => format!("Reminder snoozed for {} min", mins),
    }
}

pub fn fmt_toast_added_mins(lang: Language, mins: u32) -> String {
    match lang {
        Language::Ru => format!("Добавлено +{} мин к таймеру", mins),
        Language::En => format!("Added +{} min to timer", mins),
    }
}

pub fn fmt_break_finished_desc(lang: Language, title: &str) -> String {
    match lang {
        Language::Ru => format!("«{}» позади — можно спокойно возвращаться к делам.", title),
        Language::En => format!("\"{}\" is over — you can smoothly get back to work.", title),
    }
}

pub fn fmt_sound_loaded(lang: Language, name: &str) -> String {
    match lang {
        Language::Ru => format!("Звук «{}» загружен и выбран!", name),
        Language::En => format!("Sound \"{}\" uploaded and selected!", name),
    }
}

pub fn fmt_hotkey_bound(lang: Language, action_label: &str, combo: &str) -> String {
    match lang {
        Language::Ru => format!("Назначено: {} -> {}", action_label, combo),
        Language::En => format!("Bound: {} -> {}", action_label, combo),
    }
}
