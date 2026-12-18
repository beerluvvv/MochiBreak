use crate::config::{HotkeyAction, HotkeyBinding, HotkeyConfig, KeyCode};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindingStatus {
    GlobalActive,
    InAppOnly,
    Conflict,
    Unbound,
}

pub struct HotkeyManager {
    rx: Receiver<HotkeyAction>,
    statuses: Arc<Mutex<HashMap<HotkeyAction, BindingStatus>>>,
    #[cfg(windows)]
    pending_config: Arc<Mutex<Option<HotkeyConfig>>>,
    #[cfg(windows)]
    thread_id: Arc<Mutex<Option<u32>>>,
}

#[cfg(windows)]
const WM_APP_RELOAD: u32 = 0x8001;

impl HotkeyManager {
    pub fn new(
        initial: HotkeyConfig,
        repaint_ctx: egui::Context,
        hidden_in_tray: Arc<AtomicBool>,
    ) -> Self {
        let (tx, rx) = mpsc::channel::<HotkeyAction>();
        let statuses = Arc::new(Mutex::new(HashMap::new()));

        #[cfg(windows)]
        {
            let pending_config = Arc::new(Mutex::new(Some(initial)));
            let thread_id = Arc::new(Mutex::new(None));

            let statuses_bg = Arc::clone(&statuses);
            let pending_bg = Arc::clone(&pending_config);
            let tid_bg = Arc::clone(&thread_id);
            let hidden_bg = Arc::clone(&hidden_in_tray);

            std::thread::spawn(move || unsafe {
                use windows_sys::Win32::System::Threading::GetCurrentThreadId;
                use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
                    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
                    MOD_SHIFT,
                };
                use windows_sys::Win32::UI::WindowsAndMessaging::{
                    GetMessageW, PeekMessageW, MSG, PM_NOREMOVE, WM_HOTKEY, WM_QUIT,
                };

                // Force message queue creation before storing thread_id
                let mut msg: MSG = std::mem::zeroed();
                PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);

                let tid = GetCurrentThreadId();
                if let Ok(mut guard) = tid_bg.lock() {
                    *guard = Some(tid);
                }

                let mut registered_ids: Vec<i32> = Vec::new();

                let apply_config = |cfg: &HotkeyConfig,
                                    reg_ids: &mut Vec<i32>,
                                    statuses_arc: &Arc<Mutex<HashMap<HotkeyAction, BindingStatus>>>| {
                    for id in reg_ids.drain(..) {
                        UnregisterHotKey(std::ptr::null_mut(), id);
                    }
                    let mut next_statuses = HashMap::new();
                    for action in HotkeyAction::ALL {
                        let binding = cfg.bindings.get(&action).copied().flatten();
                        match binding {
                            None => {
                                next_statuses.insert(action, BindingStatus::Unbound);
                            }
                            Some(b) => {
                                if !cfg.global_enabled {
                                    next_statuses.insert(action, BindingStatus::InAppOnly);
                                    continue;
                                }
                                let is_fn_key = matches!(
                                    b.key,
                                    KeyCode::F1
                                        | KeyCode::F2
                                        | KeyCode::F3
                                        | KeyCode::F4
                                        | KeyCode::F5
                                        | KeyCode::F6
                                        | KeyCode::F7
                                        | KeyCode::F8
                                        | KeyCode::F9
                                        | KeyCode::F10
                                        | KeyCode::F11
                                        | KeyCode::F12
                                );
                                if !b.has_modifier() && !is_fn_key {
                                    // Avoid hijacking plain letter keys globally across Windows
                                    next_statuses.insert(action, BindingStatus::InAppOnly);
                                    continue;
                                }
                                let mut mods = MOD_NOREPEAT;
                                if b.ctrl {
                                    mods |= MOD_CONTROL;
                                }
                                if b.alt {
                                    mods |= MOD_ALT;
                                }
                                if b.shift {
                                    mods |= MOD_SHIFT;
                                }
                                let id = action.id_number();
                                let ok = RegisterHotKey(
                                    std::ptr::null_mut(),
                                    id,
                                    mods,
                                    b.key.to_win_vk(),
                                );
                                if ok != 0 {
                                    reg_ids.push(id);
                                    next_statuses.insert(action, BindingStatus::GlobalActive);
                                } else {
                                    next_statuses.insert(action, BindingStatus::Conflict);
                                }
                            }
                        }
                    }
                    if let Ok(mut s) = statuses_arc.lock() {
                        *s = next_statuses;
                    }
                };

                if let Ok(mut guard) = pending_bg.lock() {
                    if let Some(cfg) = guard.take() {
                        apply_config(&cfg, &mut registered_ids, &statuses_bg);
                    }
                }

                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    if msg.message == WM_HOTKEY {
                        let id = msg.wParam as i32;
                        if let Some(action) = HotkeyAction::from_id_number(id) {
                            let _ = tx.send(action);
                            if !hidden_bg.load(Ordering::Relaxed) {
                                repaint_ctx.request_repaint();
                            }
                        }
                    } else if msg.message == WM_APP_RELOAD {
                        if let Ok(mut guard) = pending_bg.lock() {
                            if let Some(cfg) = guard.take() {
                                apply_config(&cfg, &mut registered_ids, &statuses_bg);
                            }
                        }
                    } else if msg.message == WM_QUIT {
                        break;
                    }
                }

                for id in registered_ids.drain(..) {
                    UnregisterHotKey(std::ptr::null_mut(), id);
                }
            });

            Self {
                rx,
                statuses,
                pending_config,
                thread_id,
            }
        }

        #[cfg(not(windows))]
        {
            let _ = (tx, initial, repaint_ctx, hidden_in_tray);
            Self { rx, statuses }
        }
    }

    pub fn reload(&self, config: HotkeyConfig) {
        #[cfg(windows)]
        {
            if let Ok(mut guard) = self.pending_config.lock() {
                *guard = Some(config);
            }
            if let Ok(tid_guard) = self.thread_id.lock() {
                if let Some(tid) = *tid_guard {
                    unsafe {
                        windows_sys::Win32::UI::WindowsAndMessaging::PostThreadMessageW(
                            tid,
                            WM_APP_RELOAD,
                            0,
                            0,
                        );
                    }
                }
            }
        }
        #[cfg(not(windows))]
        {
            let _ = config;
        }
    }

    pub fn drain_triggered(&self) -> Vec<HotkeyAction> {
        let mut out = Vec::new();
        while let Ok(a) = self.rx.try_recv() {
            out.push(a);
        }
        out
    }

    pub fn status_of(&self, action: HotkeyAction) -> BindingStatus {
        self.statuses
            .lock()
            .ok()
            .and_then(|map| map.get(&action).cloned())
            .unwrap_or(BindingStatus::InAppOnly)
    }
}

impl Drop for HotkeyManager {
    fn drop(&mut self) {
        #[cfg(windows)]
        {
            if let Ok(tid_guard) = self.thread_id.lock() {
                if let Some(tid) = *tid_guard {
                    unsafe {
                        windows_sys::Win32::UI::WindowsAndMessaging::PostThreadMessageW(
                            tid,
                            windows_sys::Win32::UI::WindowsAndMessaging::WM_QUIT,
                            0,
                            0,
                        );
                    }
                }
            }
        }
    }
}

/// Checks in-app keyboard shortcuts when focus is NOT in a text box and not recording.
/// Skips bindings that are already handled globally to prevent double-firing.
pub fn poll_in_app_hotkeys(
    ctx: &egui::Context,
    config: &HotkeyConfig,
    manager: &HotkeyManager,
) -> Vec<HotkeyAction> {
    if ctx.wants_keyboard_input() {
        return Vec::new();
    }
    let mut fired = Vec::new();
    ctx.input(|i| {
        for action in HotkeyAction::ALL {
            if manager.status_of(action) == BindingStatus::GlobalActive {
                continue;
            }
            let Some(Some(b)) = config.bindings.get(&action) else {
                continue;
            };
            let mods_match = i.modifiers.ctrl == b.ctrl
                && i.modifiers.alt == b.alt
                && i.modifiers.shift == b.shift;
            if mods_match && i.key_pressed(b.key.to_egui_key()) {
                fired.push(action);
            }
        }
    });
    fired
}

pub enum CaptureResult {
    None,
    Cancel,
    Captured(HotkeyBinding),
}

pub fn capture_shortcut_from_input(ctx: &egui::Context) -> CaptureResult {
    let mut result = CaptureResult::None;
    ctx.input(|i| {
        if i.key_pressed(egui::Key::Escape) {
            result = CaptureResult::Cancel;
            return;
        }
        for event in &i.events {
            if let egui::Event::Key {
                key,
                pressed: true,
                repeat: false,
                modifiers,
                ..
            } = event
            {
                if let Some(code) = KeyCode::from_egui_key(*key) {
                    result = CaptureResult::Captured(HotkeyBinding::new(
                        modifiers.ctrl,
                        modifiers.alt,
                        modifiers.shift,
                        code,
                    ));
                    return;
                }
            }
        }
    });
    result
}
