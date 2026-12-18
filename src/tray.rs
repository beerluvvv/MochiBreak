#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    ShowWindow,
    TogglePause,
    StartBreakNow,
    ToggleMute,
    Quit,
}

#[cfg(windows)]
mod win_impl {
    use super::TrayEvent;
    use crate::i18n::{self, Language};
    use crate::mascot::generate_window_icon;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::{Arc, Mutex};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::{
        CreateBitmap, CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        DIB_RGB_COLORS, HBITMAP,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD,
        NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
        DestroyIcon, DestroyMenu, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
        GetWindowLongPtrW, GetWindowRect, PostMessageW, PostQuitMessage, RegisterClassW,
        RegisterWindowMessageW, SetForegroundWindow, SetMenuDefaultItem, SetWindowLongPtrW,
        SetWindowPos, ShowWindow, TrackPopupMenu, TranslateMessage, GWL_EXSTYLE, GWLP_USERDATA,
        HICON, ICONINFO, MF_SEPARATOR, MF_STRING, MSG, SWP_FRAMECHANGED, SWP_NOACTIVATE,
        SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_RESTORE, SW_SHOW, SW_SHOWNA, TPM_BOTTOMALIGN,
        TPM_LEFTALIGN, TPM_RIGHTBUTTON, WM_APP, WM_COMMAND, WM_CONTEXTMENU, WM_DESTROY,
        WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP, WNDCLASSW, WS_EX_APPWINDOW,
        WS_EX_TOOLWINDOW,
    };

    const WM_TRAY_CALLBACK: u32 = WM_APP + 10;
    const WM_TRAY_UPDATE_TIP: u32 = WM_APP + 11;
    const WM_TRAY_BALLOON: u32 = WM_APP + 12;
    const WM_TRAY_SHUTDOWN: u32 = WM_APP + 13;

    static SAVED_WINDOW_POS: Mutex<Option<(i32, i32)>> = Mutex::new(None);

    pub fn restore_win_window(hwnd: usize) {
        if hwnd == 0 {
            return;
        }
        unsafe {
            let h = hwnd as HWND;
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
            let next_ex = (ex & !(WS_EX_TOOLWINDOW as isize)) | (WS_EX_APPWINDOW as isize);
            if next_ex != ex {
                ShowWindow(h, SW_HIDE);
                SetWindowLongPtrW(h, GWL_EXSTYLE, next_ex);
            }
            if let Ok(mut guard) = SAVED_WINDOW_POS.lock() {
                if let Some((x, y)) = guard.take() {
                    SetWindowPos(
                        h,
                        std::ptr::null_mut(),
                        x,
                        y,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED,
                    );
                }
            }
            ShowWindow(h, SW_SHOW);
            ShowWindow(h, SW_RESTORE);
            SetForegroundWindow(h);
        }
    }

    pub fn hide_win_window(hwnd: usize) {
        if hwnd == 0 {
            return;
        }
        unsafe {
            let h = hwnd as HWND;
            let mut rect: RECT = std::mem::zeroed();
            if GetWindowRect(h, &mut rect) != 0 && rect.left > -10000 && rect.top > -10000 {
                if let Ok(mut guard) = SAVED_WINDOW_POS.lock() {
                    *guard = Some((rect.left, rect.top));
                }
            }
            // Hide from taskbar & Alt-Tab via WS_EX_TOOLWINDOW and move offscreen while keeping
            // WS_VISIBLE set so Windows still delivers WM_PAINT and winit sleeps in ControlFlow::Wait (~0% CPU).
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
            let next_ex = (ex | (WS_EX_TOOLWINDOW as isize)) & !(WS_EX_APPWINDOW as isize);
            ShowWindow(h, SW_HIDE);
            SetWindowLongPtrW(h, GWL_EXSTYLE, next_ex);
            SetWindowPos(
                h,
                std::ptr::null_mut(),
                -32000,
                -32000,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
            ShowWindow(h, SW_SHOWNA);
        }
    }

    const MENU_SHOW: usize = 2001;
    const MENU_TOGGLE_PAUSE: usize = 2002;
    const MENU_BREAK_NOW: usize = 2003;
    const MENU_TOGGLE_MUTE: usize = 2004;
    const MENU_QUIT: usize = 2005;

    fn to_wide_null(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    fn copy_wide_into(dst: &mut [u16], src: &str) {
        dst.fill(0);
        for (i, ch) in OsStr::new(src).encode_wide().take(dst.len() - 1).enumerate() {
            dst[i] = ch;
        }
    }

    unsafe fn create_hicon_from_rgba(rgba: &[u8], width: i32, height: i32) -> HICON {
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height, // top-down DIB
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [std::mem::zeroed()],
        };

        let mut bits_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let color_bmp: HBITMAP = CreateDIBSection(
            std::ptr::null_mut(),
            &bmi,
            DIB_RGB_COLORS,
            &mut bits_ptr,
            std::ptr::null_mut(),
            0,
        );

        if !color_bmp.is_null() && !bits_ptr.is_null() {
            let total_pixels = (width * height) as usize;
            let dst = std::slice::from_raw_parts_mut(bits_ptr as *mut u8, total_pixels * 4);
            for i in 0..total_pixels {
                let r = rgba[i * 4];
                let g = rgba[i * 4 + 1];
                let b = rgba[i * 4 + 2];
                let a = rgba[i * 4 + 3];
                // Win32 32bpp DIB expects BGRA
                dst[i * 4] = b;
                dst[i * 4 + 1] = g;
                dst[i * 4 + 2] = r;
                dst[i * 4 + 3] = a;
            }
        }

        // Monochrome empty mask bitmap (alpha channel in color_bmp controls transparency)
        let mask_bmp: HBITMAP = CreateBitmap(width, height, 1, 1, std::ptr::null());

        let icon_info = ICONINFO {
            fIcon: 1,
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask_bmp,
            hbmColor: color_bmp,
        };
        let hicon = CreateIconIndirect(&icon_info);

        if !color_bmp.is_null() {
            DeleteObject(color_bmp as _);
        }
        if !mask_bmp.is_null() {
            DeleteObject(mask_bmp as _);
        }

        hicon
    }

    struct TrayShared {
        tooltip: Mutex<String>,
        balloon: Mutex<Option<(String, String)>>,
        language: Mutex<Language>,
    }

    struct WindowState {
        tx: Sender<TrayEvent>,
        repaint_ctx: egui::Context,
        hidden_in_tray: Arc<AtomicBool>,
        shared: Arc<TrayShared>,
        hicon: HICON,
        main_hwnd: usize,
        taskbar_created_msg: u32,
    }

    unsafe fn add_tray_icon(hwnd: HWND, hicon: HICON, tip: &str) {
        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = 1;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY_CALLBACK;
        nid.hIcon = hicon;
        copy_wide_into(&mut nid.szTip, tip);
        Shell_NotifyIconW(NIM_ADD, &nid);
    }

    unsafe fn show_context_menu(hwnd: HWND, lang: Language) {
        let hmenu = CreatePopupMenu();
        if hmenu.is_null() {
            return;
        }

        let s = i18n::t(lang);
        let open_txt = to_wide_null(s.tray_open);
        let pause_txt = to_wide_null(s.tray_toggle_pause);
        let break_txt = to_wide_null(s.tray_break_now);
        let mute_txt = to_wide_null(s.tray_toggle_mute);
        let quit_txt = to_wide_null(s.tray_quit);

        AppendMenuW(hmenu, MF_STRING, MENU_SHOW, open_txt.as_ptr());
        SetMenuDefaultItem(hmenu, MENU_SHOW as u32, 0);
        AppendMenuW(hmenu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(hmenu, MF_STRING, MENU_TOGGLE_PAUSE, pause_txt.as_ptr());
        AppendMenuW(hmenu, MF_STRING, MENU_BREAK_NOW, break_txt.as_ptr());
        AppendMenuW(hmenu, MF_STRING, MENU_TOGGLE_MUTE, mute_txt.as_ptr());
        AppendMenuW(hmenu, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(hmenu, MF_STRING, MENU_QUIT, quit_txt.as_ptr());

        let mut pt: POINT = std::mem::zeroed();
        GetCursorPos(&mut pt);
        SetForegroundWindow(hwnd);
        TrackPopupMenu(
            hmenu,
            TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            hwnd,
            std::ptr::null(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(hmenu);
    }

    unsafe extern "system" fn tray_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut WindowState;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let state = &*ptr;

        if msg == state.taskbar_created_msg && state.taskbar_created_msg != 0 {
            let tip = state
                .shared
                .tooltip
                .lock()
                .map(|g| g.clone())
                .unwrap_or_else(|_| "MochiBreak".to_string());
            add_tray_icon(hwnd, state.hicon, &tip);
            return 0;
        }

        match msg {
            WM_TRAY_CALLBACK => {
                let mouse_msg = (lparam & 0xFFFF) as u32;
                match mouse_msg {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                        let _ = state.tx.send(TrayEvent::ShowWindow);
                        state.hidden_in_tray.store(false, Ordering::Relaxed);
                        restore_win_window(state.main_hwnd);
                        state.repaint_ctx.request_repaint();
                    }
                    WM_RBUTTONUP | WM_CONTEXTMENU => {
                        let lang = state
                            .shared
                            .language
                            .lock()
                            .map(|g| *g)
                            .unwrap_or_default();
                        show_context_menu(hwnd, lang);
                    }
                    _ => {}
                }
                0
            }
            WM_COMMAND => {
                let cmd = wparam & 0xFFFF;
                let ev = match cmd {
                    MENU_SHOW => Some(TrayEvent::ShowWindow),
                    MENU_TOGGLE_PAUSE => Some(TrayEvent::TogglePause),
                    MENU_BREAK_NOW => Some(TrayEvent::StartBreakNow),
                    MENU_TOGGLE_MUTE => Some(TrayEvent::ToggleMute),
                    MENU_QUIT => Some(TrayEvent::Quit),
                    _ => None,
                };
                if let Some(ev) = ev {
                    let _ = state.tx.send(ev);
                    if matches!(
                        ev,
                        TrayEvent::ShowWindow | TrayEvent::StartBreakNow | TrayEvent::Quit
                    ) {
                        state.hidden_in_tray.store(false, Ordering::Relaxed);
                        restore_win_window(state.main_hwnd);
                        state.repaint_ctx.request_repaint();
                    } else if !state.hidden_in_tray.load(Ordering::Relaxed) {
                        state.repaint_ctx.request_repaint();
                    }
                }
                0
            }
            WM_TRAY_UPDATE_TIP => {
                if let Ok(tip) = state.shared.tooltip.lock() {
                    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                    nid.hWnd = hwnd;
                    nid.uID = 1;
                    nid.uFlags = NIF_TIP;
                    copy_wide_into(&mut nid.szTip, &tip);
                    Shell_NotifyIconW(NIM_MODIFY, &nid);
                }
                0
            }
            WM_TRAY_BALLOON => {
                if let Ok(mut guard) = state.shared.balloon.lock() {
                    if let Some((title, body)) = guard.take() {
                        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                        nid.hWnd = hwnd;
                        nid.uID = 1;
                        nid.uFlags = NIF_INFO;
                        nid.dwInfoFlags = NIIF_INFO;
                        copy_wide_into(&mut nid.szInfoTitle, &title);
                        copy_wide_into(&mut nid.szInfo, &body);
                        Shell_NotifyIconW(NIM_MODIFY, &nid);
                    }
                }
                0
            }
            WM_TRAY_SHUTDOWN => {
                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd;
                nid.uID = 1;
                Shell_NotifyIconW(NIM_DELETE, &nid);
                DestroyWindow(hwnd);
                0
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }

    pub struct TrayController {
        rx: Receiver<TrayEvent>,
        hwnd: Arc<Mutex<usize>>,
        shared: Arc<TrayShared>,
        last_tip: String,
    }

    impl TrayController {
        pub fn new(
            repaint_ctx: egui::Context,
            main_hwnd: usize,
            hidden_in_tray: Arc<AtomicBool>,
            language: Language,
        ) -> Self {
            let (tx, rx) = mpsc::channel::<TrayEvent>();
            let hwnd_holder = Arc::new(Mutex::new(0usize));
            let shared = Arc::new(TrayShared {
                tooltip: Mutex::new(i18n::t(language).tray_default_tip.to_string()),
                balloon: Mutex::new(None),
                language: Mutex::new(language),
            });

            let hwnd_bg = Arc::clone(&hwnd_holder);
            let shared_bg = Arc::clone(&shared);
            let hidden_bg = Arc::clone(&hidden_in_tray);

            std::thread::spawn(move || unsafe {
                let hinstance = GetModuleHandleW(std::ptr::null());
                let class_name = to_wide_null("MochiBreakTrayWindowClass");
                let taskbar_msg_name = to_wide_null("TaskbarCreated");
                let taskbar_created_msg = RegisterWindowMessageW(taskbar_msg_name.as_ptr());

                let wc = WNDCLASSW {
                    style: 0,
                    lpfnWndProc: Some(tray_wnd_proc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: hinstance,
                    hIcon: std::ptr::null_mut(),
                    hCursor: std::ptr::null_mut(),
                    hbrBackground: std::ptr::null_mut(),
                    lpszMenuName: std::ptr::null(),
                    lpszClassName: class_name.as_ptr(),
                };
                RegisterClassW(&wc);

                let hwnd = CreateWindowExW(
                    0,
                    class_name.as_ptr(),
                    class_name.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    hinstance,
                    std::ptr::null(),
                );

                if hwnd.is_null() {
                    return;
                }

                let icon_data = generate_window_icon();
                let hicon = create_hicon_from_rgba(
                    &icon_data.rgba,
                    icon_data.width as i32,
                    icon_data.height as i32,
                );

                let state = Box::new(WindowState {
                    tx,
                    repaint_ctx,
                    hidden_in_tray: hidden_bg,
                    shared: Arc::clone(&shared_bg),
                    hicon,
                    main_hwnd,
                    taskbar_created_msg,
                });
                let state_ptr = Box::into_raw(state);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

                if let Ok(mut g) = hwnd_bg.lock() {
                    *g = hwnd as usize;
                }

                let initial_tip = shared_bg
                    .tooltip
                    .lock()
                    .map(|g| g.clone())
                    .unwrap_or_else(|_| "MochiBreak".to_string());
                add_tray_icon(hwnd, hicon, &initial_tip);

                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                // Cleanup
                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd;
                nid.uID = 1;
                Shell_NotifyIconW(NIM_DELETE, &nid);

                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let boxed = Box::from_raw(state_ptr);
                if !boxed.hicon.is_null() {
                    DestroyIcon(boxed.hicon);
                }
            });

            Self {
                rx,
                hwnd: hwnd_holder,
                shared,
                last_tip: String::new(),
            }
        }

        pub fn drain_events(&self) -> Vec<TrayEvent> {
            let mut out = Vec::new();
            while let Ok(ev) = self.rx.try_recv() {
                out.push(ev);
            }
            out
        }

        pub fn set_language(&self, lang: Language) {
            if let Ok(mut g) = self.shared.language.lock() {
                *g = lang;
            }
        }

        pub fn set_tooltip(&mut self, tip: String) {
            if tip == self.last_tip {
                return;
            }
            self.last_tip = tip.clone();
            if let Ok(mut g) = self.shared.tooltip.lock() {
                *g = tip;
            }
            if let Ok(h) = self.hwnd.lock() {
                if *h != 0 {
                    unsafe {
                        PostMessageW(*h as HWND, WM_TRAY_UPDATE_TIP, 0, 0);
                    }
                }
            }
        }

        pub fn show_balloon(&self, title: impl Into<String>, body: impl Into<String>) {
            if let Ok(mut g) = self.shared.balloon.lock() {
                *g = Some((title.into(), body.into()));
            }
            if let Ok(h) = self.hwnd.lock() {
                if *h != 0 {
                    unsafe {
                        PostMessageW(*h as HWND, WM_TRAY_BALLOON, 0, 0);
                    }
                }
            }
        }

        pub fn shutdown(&self) {
            if let Ok(h) = self.hwnd.lock() {
                if *h != 0 {
                    unsafe {
                        PostMessageW(*h as HWND, WM_TRAY_SHUTDOWN, 0, 0);
                    }
                }
            }
        }
    }

    impl Drop for TrayController {
        fn drop(&mut self) {
            self.shutdown();
        }
    }
}

#[cfg(not(windows))]
mod win_impl {
    use super::TrayEvent;
    use std::sync::mpsc::{self, Receiver};

    pub fn restore_win_window(_hwnd: usize) {}
    pub fn hide_win_window(_hwnd: usize) {}

    pub struct TrayController {
        rx: Receiver<TrayEvent>,
    }

    impl TrayController {
        pub fn new(
            _repaint_ctx: egui::Context,
            _main_hwnd: usize,
            _hidden_in_tray: std::sync::Arc<std::sync::atomic::AtomicBool>,
            _language: crate::i18n::Language,
        ) -> Self {
            let (_tx, rx) = mpsc::channel();
            Self { rx }
        }
        pub fn set_language(&self, _lang: crate::i18n::Language) {}
        pub fn drain_events(&self) -> Vec<TrayEvent> {
            let mut out = Vec::new();
            while let Ok(ev) = self.rx.try_recv() {
                out.push(ev);
            }
            out
        }
        pub fn set_tooltip(&mut self, _tip: String) {}
        pub fn show_balloon(&self, _title: impl Into<String>, _body: impl Into<String>) {}
        pub fn shutdown(&self) {}
    }
}

pub use win_impl::{hide_win_window, restore_win_window, TrayController};
