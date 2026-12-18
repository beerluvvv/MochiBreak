use crate::config::ThemeId;
use crate::i18n::Language;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupAction {
    StartBreak,
    Done,
    Snooze,
    OpenApp,
    Dismiss,
}

#[derive(Debug, Clone)]
pub struct PopupPayload {
    pub badge: String,
    pub title: String,
    pub description: String,
    pub break_minutes: u32,
    pub snooze_minutes: u32,
    pub allow_snooze: bool,
    pub theme: ThemeId,
    pub language: Language,
}

#[cfg(windows)]
mod win_impl {
    use super::{PopupAction, PopupPayload};
    use crate::mascot::generate_window_icon;
    use crate::theme::ThemePalette;
    use egui::Color32;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::{Arc, Mutex};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
    };
    use windows_sys::Win32::Graphics::Gdi::{
        BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateDIBSection,
        CreateFontW, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, EndPaint, FillRect,
        InvalidateRect, SelectObject, SetBkMode, SetTextColor, BITMAPINFO, BITMAPINFOHEADER,
        BI_RGB, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH,
        DIB_RGB_COLORS, DT_CENTER, DT_END_ELLIPSIS, DT_LEFT, DT_SINGLELINE, DT_VCENTER,
        DT_WORDBREAK, FF_SWISS, HBITMAP, HDC, HFONT, OUT_DEFAULT_PRECIS, PAINTSTRUCT, SRCCOPY,
        TRANSPARENT,
    };
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
        GetWindowLongPtrW, KillTimer, LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassW,
        SetCursor, SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW, SetWindowPos,
        ShowWindow, SystemParametersInfoW, TranslateMessage, GWLP_USERDATA, HWND_TOPMOST,
        IDC_ARROW, IDC_HAND, LWA_ALPHA, MSG, SPI_GETWORKAREA, SWP_NOACTIVATE, SWP_NOSIZE,
        SWP_SHOWWINDOW, SW_HIDE, WM_APP, WM_DESTROY, WM_ERASEBKGND, WM_LBUTTONUP, WM_MOUSEMOVE,
        WM_PAINT, WM_SETCURSOR, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
    };

    const POPUP_W: i32 = 424;
    const POPUP_H: i32 = 182;
    const ANIM_TIMER_ID: usize = 42;
    const ANIM_STEPS: u32 = 8;

    const WM_POPUP_SHOW: u32 = WM_APP + 30;
    const WM_POPUP_HIDE: u32 = WM_APP + 31;
    const WM_POPUP_QUIT: u32 = WM_APP + 32;

    fn to_wide_null(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(Some(0)).collect()
    }

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().collect()
    }

    fn rgb_ref(c: Color32) -> u32 {
        (c.r() as u32) | ((c.g() as u32) << 8) | ((c.b() as u32) << 16)
    }

    fn blend_color(bg: Color32, fg: Color32, alpha: u8) -> Color32 {
        let a = alpha as f32 / 255.0;
        let inv = 1.0 - a;
        Color32::from_rgb(
            (fg.r() as f32 * a + bg.r() as f32 * inv) as u8,
            (fg.g() as f32 * a + bg.g() as f32 * inv) as u8,
            (fg.b() as f32 * a + bg.b() as f32 * inv) as u8,
        )
    }

    fn pt_in_rect(r: &RECT, x: i32, y: i32) -> bool {
        x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
    }

    unsafe fn fill_solid(hdc: HDC, left: i32, top: i32, right: i32, bottom: i32, col: Color32) {
        let r = RECT {
            left,
            top,
            right,
            bottom,
        };
        let br = CreateSolidBrush(rgb_ref(col));
        FillRect(hdc, &r, br);
        DeleteObject(br as _);
    }

    unsafe fn draw_pixel_border(
        hdc: HDC,
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
        thickness: i32,
        col: Color32,
    ) {
        fill_solid(hdc, left, top, right, top + thickness, col);
        fill_solid(hdc, left, bottom - thickness, right, bottom, col);
        fill_solid(hdc, left, top, left + thickness, bottom, col);
        fill_solid(hdc, right - thickness, top, right, bottom, col);
    }

    #[derive(Clone, Copy)]
    struct ButtonHit {
        rect: RECT,
        action: PopupAction,
        is_primary: bool,
        is_close: bool,
    }

    struct PopupShared {
        pending: Mutex<Option<PopupPayload>>,
    }

    struct PopupState {
        tx: Sender<PopupAction>,
        repaint_ctx: egui::Context,
        hidden_in_tray: Arc<AtomicBool>,
        shared: Arc<PopupShared>,
        current: Option<PopupPayload>,
        buttons: Vec<(ButtonHit, String)>,
        hovered_idx: Option<usize>,
        anim_step: u32,
        target_x: i32,
        target_y: i32,
        icon_rgba: Vec<u8>,
        icon_size: i32,
        font_title: HFONT,
        font_body: HFONT,
        font_badge: HFONT,
        font_btn: HFONT,
    }

    unsafe fn make_font(height: i32, weight: i32) -> HFONT {
        let face = to_wide_null("Segoe UI");
        CreateFontW(
            -height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            CLEARTYPE_QUALITY as u32,
            (DEFAULT_PITCH | FF_SWISS) as u32,
            face.as_ptr(),
        )
    }

    fn compute_buttons(payload: &PopupPayload) -> Vec<(ButtonHit, String)> {
        let mut out = Vec::new();
        // Chunky pixel close '×' button top-right
        out.push((
            ButtonHit {
                rect: RECT {
                    left: POPUP_W - 38,
                    top: 12,
                    right: POPUP_W - 14,
                    bottom: 36,
                },
                action: PopupAction::Dismiss,
                is_primary: false,
                is_close: true,
            },
            "×".to_string(),
        ));

        let btn_top = POPUP_H - 46;
        let btn_bot = POPUP_H - 14;
        let margin_x = 16;
        let avail_w = POPUP_W - margin_x * 2;

        let s = crate::i18n::t(payload.language);
        let mut row: Vec<(PopupAction, String, bool)> = Vec::new();
        if payload.break_minutes > 0 {
            row.push((
                PopupAction::StartBreak,
                crate::i18n::fmt_break_mins(payload.language, payload.break_minutes),
                true,
            ));
        } else {
            let lbl = if payload.allow_snooze {
                s.popup_done.to_string()
            } else {
                s.popup_got_it.to_string()
            };
            row.push((PopupAction::Done, lbl, true));
        }

        if payload.allow_snooze {
            row.push((
                PopupAction::Snooze,
                crate::i18n::fmt_popup_snooze(payload.language, payload.snooze_minutes),
                false,
            ));
        }

        row.push((PopupAction::OpenApp, s.popup_open.to_string(), false));

        let count = row.len() as i32;
        let gap = if count >= 3 { 10 } else { 12 };
        let total_gaps = gap * (count - 1);
        let btn_w = (avail_w - total_gaps) / count;
        let extra = (avail_w - total_gaps) - btn_w * count;

        let mut x = margin_x;
        for (idx, (action, label, is_primary)) in row.into_iter().enumerate() {
            let w = btn_w + if (idx as i32) < extra { 1 } else { 0 };
            out.push((
                ButtonHit {
                    rect: RECT {
                        left: x,
                        top: btn_top,
                        right: x + w,
                        bottom: btn_bot,
                    },
                    action,
                    is_primary,
                    is_close: false,
                },
                label,
            ));
            x += w + gap;
        }

        out
    }

    unsafe fn blit_mochi_icon(
        hdc: HDC,
        x: i32,
        y: i32,
        rgba: &[u8],
        size: i32,
        bg_color: Color32,
    ) {
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: size,
                biHeight: -size,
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
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let hbm: HBITMAP = CreateDIBSection(
            hdc,
            &bmi,
            DIB_RGB_COLORS,
            &mut bits,
            std::ptr::null_mut(),
            0,
        );
        if hbm.is_null() || bits.is_null() {
            return;
        }
        let pixels = (size * size) as usize;
        let dst = std::slice::from_raw_parts_mut(bits as *mut u8, pixels * 4);
        for i in 0..pixels {
            let fg = Color32::from_rgb(rgba[i * 4], rgba[i * 4 + 1], rgba[i * 4 + 2]);
            let a = rgba[i * 4 + 3];
            let blended = blend_color(bg_color, fg, a);
            dst[i * 4] = blended.b();
            dst[i * 4 + 1] = blended.g();
            dst[i * 4 + 2] = blended.r();
            dst[i * 4 + 3] = 255;
        }
        let mem = CreateCompatibleDC(hdc);
        let old = SelectObject(mem, hbm as _);
        BitBlt(hdc, x, y, size, size, mem, 0, 0, SRCCOPY);
        SelectObject(mem, old);
        DeleteDC(mem);
        DeleteObject(hbm as _);
    }

    /// Renders a razor-sharp 16-bit Stardew Valley / Vampire Survivors RPG dialog toast!
    unsafe fn paint_popup(hwnd: HWND, st: &PopupState) {
        let mut ps: PAINTSTRUCT = std::mem::zeroed();
        let hdc = BeginPaint(hwnd, &mut ps);
        let Some(ref payload) = st.current else {
            EndPaint(hwnd, &ps);
            return;
        };

        let palette = ThemePalette::for_theme(payload.theme);
        let accent = if payload.break_minutes > 0 {
            palette.break_accent
        } else {
            palette.accent
        };
        let accent_soft = if payload.break_minutes > 0 {
            palette.break_soft
        } else {
            palette.accent_soft
        };

        // Double-buffer offscreen DC for crisp zero-flicker pixel rendering
        let mem_dc = CreateCompatibleDC(hdc);
        let mem_bmp = CreateCompatibleBitmap(hdc, POPUP_W, POPUP_H);
        let old_bmp = SelectObject(mem_dc, mem_bmp as _);

        // 1. Main parchment / gothic dark surface
        fill_solid(mem_dc, 0, 0, POPUP_W, POPUP_H, palette.surface);

        // 2. Classic 3-layer RPG pixel frame:
        //    Outer 2px dark outline -> 3px colored frame -> 2px inner light/shadow bevel
        draw_pixel_border(mem_dc, 0, 0, POPUP_W, POPUP_H, 2, palette.border_dark);
        draw_pixel_border(mem_dc, 2, 2, POPUP_W - 2, POPUP_H - 2, 3, accent);
        draw_pixel_border(mem_dc, 5, 5, POPUP_W - 5, POPUP_H - 5, 2, palette.border_dark);

        // Inner highlight (top & left) and shadow (bottom & right)
        fill_solid(mem_dc, 7, 7, POPUP_W - 7, 9, palette.bevel_light);
        fill_solid(mem_dc, 7, 7, 9, POPUP_H - 7, palette.bevel_light);
        fill_solid(mem_dc, 7, POPUP_H - 9, POPUP_W - 7, POPUP_H - 7, palette.bevel_shadow);
        fill_solid(mem_dc, POPUP_W - 9, 7, POPUP_W - 7, POPUP_H - 7, palette.bevel_shadow);

        // Decorative 4x4 RPG corner pixel rivets
        let rivet = 4;
        fill_solid(mem_dc, 8, 8, 8 + rivet, 8 + rivet, palette.border);
        fill_solid(mem_dc, POPUP_W - 8 - rivet, 8, POPUP_W - 8, 8 + rivet, palette.border);
        fill_solid(mem_dc, 8, POPUP_H - 8 - rivet, 8 + rivet, POPUP_H - 8, palette.border);
        fill_solid(
            mem_dc,
            POPUP_W - 8 - rivet,
            POPUP_H - 8 - rivet,
            POPUP_W - 8,
            POPUP_H - 8,
            palette.border,
        );

        // 3. Stardew Valley-style Character Portrait Box on the left (76x76)
        let px = 16;
        let py = 20;
        let ps_size = 76;
        fill_solid(mem_dc, px, py, px + ps_size, py + ps_size, accent_soft);
        draw_pixel_border(mem_dc, px, py, px + ps_size, py + ps_size, 2, palette.border_dark);
        // Inner portrait bevel
        fill_solid(mem_dc, px + 2, py + 2, px + ps_size - 2, py + 4, palette.bevel_shadow);
        fill_solid(mem_dc, px + 2, py + 2, px + 4, py + ps_size - 2, palette.bevel_shadow);

        // Blit crisp 64x64 pixel-art Mochi Cat centered inside portrait box
        blit_mochi_icon(
            mem_dc,
            px + 6,
            py + 6,
            &st.icon_rgba,
            st.icon_size,
            accent_soft,
        );

        SetBkMode(mem_dc, TRANSPARENT as i32);

        // 4. Pixel RPG Badge Strip
        let badge_rect = RECT {
            left: 104,
            top: 16,
            right: 294,
            bottom: 38,
        };
        fill_solid(
            mem_dc,
            badge_rect.left,
            badge_rect.top,
            badge_rect.right,
            badge_rect.bottom,
            accent_soft,
        );
        draw_pixel_border(
            mem_dc,
            badge_rect.left,
            badge_rect.top,
            badge_rect.right,
            badge_rect.bottom,
            2,
            palette.border,
        );

        let old_font = SelectObject(mem_dc, st.font_badge as _);
        SetTextColor(mem_dc, rgb_ref(palette.text));
        let mut badge_w = to_wide(&payload.badge);
        let mut badge_text_rect = RECT {
            left: badge_rect.left + 8,
            top: badge_rect.top,
            right: badge_rect.right - 6,
            bottom: badge_rect.bottom,
        };
        DrawTextW(
            mem_dc,
            badge_w.as_mut_ptr(),
            badge_w.len() as i32,
            &mut badge_text_rect,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        // 5. Crisp ultra-readable Russian Title
        SelectObject(mem_dc, st.font_title as _);
        SetTextColor(mem_dc, rgb_ref(palette.text));
        let mut title_w = to_wide(&payload.title);
        let mut title_rect = RECT {
            left: 104,
            top: 43,
            right: POPUP_W - 18,
            bottom: 70,
        };
        DrawTextW(
            mem_dc,
            title_w.as_mut_ptr(),
            title_w.len() as i32,
            &mut title_rect,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );

        // 6. Clean wrapped description text
        SelectObject(mem_dc, st.font_body as _);
        SetTextColor(mem_dc, rgb_ref(palette.text_muted));
        let mut desc_w = to_wide(&payload.description);
        let mut desc_rect = RECT {
            left: 104,
            top: 72,
            right: POPUP_W - 18,
            bottom: POPUP_H - 54,
        };
        DrawTextW(
            mem_dc,
            desc_w.as_mut_ptr(),
            desc_w.len() as i32,
            &mut desc_rect,
            DT_LEFT | DT_WORDBREAK | DT_END_ELLIPSIS,
        );

        // 7. Chunky 16-bit 3D-beveled pixel RPG buttons
        SelectObject(mem_dc, st.font_btn as _);
        for (idx, (btn, label)) in st.buttons.iter().enumerate() {
            let hovered = st.hovered_idx == Some(idx);
            let (fill, text_col) = if btn.is_close {
                if hovered {
                    (palette.danger, Color32::WHITE)
                } else {
                    (palette.surface_alt, palette.text)
                }
            } else if btn.is_primary {
                let f = if hovered {
                    blend_color(accent, Color32::WHITE, 40)
                } else {
                    accent
                };
                (f, palette.accent_text)
            } else if hovered {
                (accent_soft, palette.text)
            } else {
                (palette.surface_alt, palette.text)
            };

            let r = btn.rect;
            // Button fill
            fill_solid(mem_dc, r.left, r.top, r.right, r.bottom, fill);
            // 2px crisp dark pixel outline
            draw_pixel_border(mem_dc, r.left, r.top, r.right, r.bottom, 2, palette.border_dark);
            // 2px 3D top specular highlight & bottom shade bevel
            let hi = blend_color(fill, Color32::WHITE, 90);
            let sh = blend_color(fill, Color32::BLACK, 65);
            fill_solid(mem_dc, r.left + 2, r.top + 2, r.right - 2, r.top + 4, hi);
            fill_solid(mem_dc, r.left + 2, r.bottom - 4, r.right - 2, r.bottom - 2, sh);

            SetTextColor(mem_dc, rgb_ref(text_col));
            let mut lbl_w = to_wide(label);
            let mut tr = r;
            DrawTextW(
                mem_dc,
                lbl_w.as_mut_ptr(),
                lbl_w.len() as i32,
                &mut tr,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
        }

        // Blit finished pixel RPG card to screen
        BitBlt(hdc, 0, 0, POPUP_W, POPUP_H, mem_dc, 0, 0, SRCCOPY);

        SelectObject(mem_dc, old_font);
        SelectObject(mem_dc, old_bmp);
        DeleteObject(mem_bmp as _);
        DeleteDC(mem_dc);

        EndPaint(hwnd, &ps);
    }

    unsafe extern "system" fn popup_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut PopupState;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let st = &mut *ptr;

        match msg {
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                paint_popup(hwnd, st);
                0
            }
            WM_SETCURSOR => {
                let cursor = if st.hovered_idx.is_some() {
                    LoadCursorW(std::ptr::null_mut(), IDC_HAND)
                } else {
                    LoadCursorW(std::ptr::null_mut(), IDC_ARROW)
                };
                SetCursor(cursor);
                1
            }
            WM_MOUSEMOVE => {
                let x = (lparam & 0xFFFF) as i16 as i32;
                let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                let next_hover = st
                    .buttons
                    .iter()
                    .position(|(b, _)| pt_in_rect(&b.rect, x, y));
                if next_hover != st.hovered_idx {
                    st.hovered_idx = next_hover;
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                0
            }
            WM_LBUTTONUP => {
                let x = (lparam & 0xFFFF) as i16 as i32;
                let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
                if let Some((btn, _)) = st.buttons.iter().find(|(b, _)| pt_in_rect(&b.rect, x, y)) {
                    let action = btn.action;
                    KillTimer(hwnd, ANIM_TIMER_ID);
                    ShowWindow(hwnd, SW_HIDE);
                    let _ = st.tx.send(action);
                    if !st.hidden_in_tray.load(Ordering::Relaxed) {
                        st.repaint_ctx.request_repaint();
                    }
                }
                0
            }
            WM_POPUP_SHOW => {
                if let Ok(mut g) = st.shared.pending.lock() {
                    if let Some(payload) = g.take() {
                        st.buttons = compute_buttons(&payload);
                        st.current = Some(payload);
                        st.hovered_idx = None;
                        st.anim_step = 0;

                        let mut work: RECT = std::mem::zeroed();
                        SystemParametersInfoW(
                            SPI_GETWORKAREA,
                            0,
                            &mut work as *mut RECT as *mut _,
                            0,
                        );
                        st.target_x = work.right - POPUP_W - 14;
                        st.target_y = work.bottom - POPUP_H - 12;

                        SetLayeredWindowAttributes(hwnd, 0, 50, LWA_ALPHA);
                        SetWindowPos(
                            hwnd,
                            HWND_TOPMOST,
                            st.target_x,
                            st.target_y + 24,
                            POPUP_W,
                            POPUP_H,
                            SWP_NOACTIVATE | SWP_SHOWWINDOW,
                        );
                        InvalidateRect(hwnd, std::ptr::null(), 0);
                        SetTimer(hwnd, ANIM_TIMER_ID, 18, None);
                    }
                }
                0
            }
            WM_TIMER => {
                if wparam == ANIM_TIMER_ID {
                    st.anim_step += 1;
                    let t = (st.anim_step as f32 / ANIM_STEPS as f32).min(1.0);
                    // Crisp retro 4px stepped slide-up animation
                    let raw_y = ((1.0 - t) * 24.0).round() as i32;
                    let offset_y = (raw_y / 4) * 4;
                    let alpha = (50.0 + t * 205.0).round() as u8;

                    SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
                    SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        st.target_x,
                        st.target_y + offset_y,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOACTIVATE,
                    );

                    if st.anim_step >= ANIM_STEPS {
                        KillTimer(hwnd, ANIM_TIMER_ID);
                    }
                }
                0
            }
            WM_POPUP_HIDE => {
                KillTimer(hwnd, ANIM_TIMER_ID);
                ShowWindow(hwnd, SW_HIDE);
                0
            }
            WM_POPUP_QUIT => {
                KillTimer(hwnd, ANIM_TIMER_ID);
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

    pub struct CornerPopup {
        rx: Receiver<PopupAction>,
        hwnd: Arc<Mutex<usize>>,
        shared: Arc<PopupShared>,
    }

    impl CornerPopup {
        pub fn new(repaint_ctx: egui::Context, hidden_in_tray: Arc<AtomicBool>) -> Self {
            let (tx, rx) = mpsc::channel::<PopupAction>();
            let hwnd_holder = Arc::new(Mutex::new(0usize));
            let shared = Arc::new(PopupShared {
                pending: Mutex::new(None),
            });

            let hwnd_bg = Arc::clone(&hwnd_holder);
            let shared_bg = Arc::clone(&shared);
            let hidden_bg = Arc::clone(&hidden_in_tray);

            std::thread::spawn(move || unsafe {
                let hinstance = GetModuleHandleW(std::ptr::null());
                let class_name = to_wide_null("MochiBreakCornerPopupClass");

                let wc = WNDCLASSW {
                    style: 0,
                    lpfnWndProc: Some(popup_wnd_proc),
                    cbClsExtra: 0,
                    cbWndExtra: 0,
                    hInstance: hinstance,
                    hIcon: std::ptr::null_mut(),
                    hCursor: LoadCursorW(std::ptr::null_mut(), IDC_ARROW),
                    hbrBackground: std::ptr::null_mut(),
                    lpszMenuName: std::ptr::null(),
                    lpszClassName: class_name.as_ptr(),
                };
                RegisterClassW(&wc);

                let hwnd = CreateWindowExW(
                    WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED,
                    class_name.as_ptr(),
                    class_name.as_ptr(),
                    WS_POPUP,
                    0,
                    0,
                    POPUP_W,
                    POPUP_H,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    hinstance,
                    std::ptr::null(),
                );

                if hwnd.is_null() {
                    return;
                }

                // Crisp square pixel corners on Win11 (no blurry DWM rounding!)
                let pref: u32 = DWMWCP_DONOTROUND as u32;
                let _ = DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_WINDOW_CORNER_PREFERENCE as u32,
                    &pref as *const u32 as *const _,
                    std::mem::size_of::<u32>() as u32,
                );

                let icon = generate_window_icon();
                let state = Box::new(PopupState {
                    tx,
                    repaint_ctx,
                    hidden_in_tray: hidden_bg,
                    shared: Arc::clone(&shared_bg),
                    current: None,
                    buttons: Vec::new(),
                    hovered_idx: None,
                    anim_step: 0,
                    target_x: 0,
                    target_y: 0,
                    icon_rgba: icon.rgba,
                    icon_size: icon.width as i32,
                    font_title: make_font(18, 700),
                    font_body: make_font(13, 400),
                    font_badge: make_font(12, 700),
                    font_btn: make_font(13, 700),
                });
                let state_ptr = Box::into_raw(state);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, state_ptr as isize);

                if let Ok(mut g) = hwnd_bg.lock() {
                    *g = hwnd as usize;
                }

                let mut msg: MSG = std::mem::zeroed();
                while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let boxed = Box::from_raw(state_ptr);
                DeleteObject(boxed.font_title as _);
                DeleteObject(boxed.font_body as _);
                DeleteObject(boxed.font_badge as _);
                DeleteObject(boxed.font_btn as _);
            });

            Self {
                rx,
                hwnd: hwnd_holder,
                shared,
            }
        }

        pub fn show(&self, payload: PopupPayload) {
            if let Ok(mut g) = self.shared.pending.lock() {
                *g = Some(payload);
            }
            if let Ok(h) = self.hwnd.lock() {
                if *h != 0 {
                    unsafe {
                        PostMessageW(*h as HWND, WM_POPUP_SHOW, 0, 0);
                    }
                }
            }
        }

        pub fn dismiss(&self) {
            if let Ok(h) = self.hwnd.lock() {
                if *h != 0 {
                    unsafe {
                        PostMessageW(*h as HWND, WM_POPUP_HIDE, 0, 0);
                    }
                }
            }
        }

        pub fn shutdown(&self) {
            if let Ok(h) = self.hwnd.lock() {
                if *h != 0 {
                    unsafe {
                        PostMessageW(*h as HWND, WM_POPUP_QUIT, 0, 0);
                    }
                }
            }
        }

        pub fn drain_actions(&self) -> Vec<PopupAction> {
            let mut out = Vec::new();
            while let Ok(a) = self.rx.try_recv() {
                out.push(a);
            }
            out
        }
    }

    impl Drop for CornerPopup {
        fn drop(&mut self) {
            self.shutdown();
        }
    }
}

#[cfg(not(windows))]
mod win_impl {
    use super::{PopupAction, PopupPayload};
    use std::sync::mpsc::{self, Receiver};

    pub struct CornerPopup {
        rx: Receiver<PopupAction>,
    }

    impl CornerPopup {
        pub fn new(
            _repaint_ctx: egui::Context,
            _hidden_in_tray: std::sync::Arc<std::sync::atomic::AtomicBool>,
        ) -> Self {
            let (_tx, rx) = mpsc::channel();
            Self { rx }
        }
        pub fn show(&self, _payload: PopupPayload) {}
        pub fn dismiss(&self) {}
        pub fn shutdown(&self) {}
        pub fn drain_actions(&self) -> Vec<PopupAction> {
            let mut out = Vec::new();
            while let Ok(a) = self.rx.try_recv() {
                out.push(a);
            }
            out
        }
    }
}

pub use win_impl::CornerPopup;
