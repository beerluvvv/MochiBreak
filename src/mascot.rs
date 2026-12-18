use crate::config::MascotStyle;
use crate::theme::ThemePalette;
use egui::{Color32, CornerRadius, Pos2, Rect, Shape, Stroke, Vec2};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::OnceLock;

const WIZARD_CAT_PNG: &[u8] = include_bytes!("../assets/wizard_cat.png");
const WIZARD_CAT_ICON_PNG: &[u8] = include_bytes!("../assets/wizard_cat_icon.png");

fn decode_png_rgba(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().expect("valid embedded PNG");
    let buf_size = reader
        .output_buffer_size()
        .expect("PNG output buffer size");
    let mut buf = vec![0; buf_size];
    let info = reader.next_frame(&mut buf).expect("decode embedded PNG");
    buf.truncate(info.buffer_size());

    let rgba = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in buf.chunks_exact(3) {
                out.extend_from_slice(&[chunk[0], chunk[1], chunk[2], 255]);
            }
            out
        }
        png::ColorType::GrayscaleAlpha => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for chunk in buf.chunks_exact(2) {
                out.extend_from_slice(&[chunk[0], chunk[0], chunk[0], chunk[1]]);
            }
            out
        }
        png::ColorType::Grayscale => {
            let mut out = Vec::with_capacity((info.width * info.height * 4) as usize);
            for &g in &buf {
                out.extend_from_slice(&[g, g, g, 255]);
            }
            out
        }
        _ => buf,
    };

    (info.width, info.height, rgba)
}

fn wizard_cat_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::new("mochi_wizard_cat_tex");
    if let Some(handle) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id)) {
        return handle;
    }
    let (w, h, rgba) = decode_png_rgba(WIZARD_CAT_PNG);
    let color_img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
    let handle = ctx.load_texture("wizard_cat_sprite", color_img, egui::TextureOptions::NEAREST);
    ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
    handle
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MascotPose {
    Focusing,
    Sleeping,
    Stretching,
    TeaBreak,
    WaterDrop,
    EyesRest,
    Celebrating,
}

impl MascotPose {
    pub fn from_style(style: MascotStyle) -> Self {
        match style {
            MascotStyle::Stretch => MascotPose::Stretching,
            MascotStyle::TeaBreak => MascotPose::TeaBreak,
            MascotStyle::Water => MascotPose::WaterDrop,
            MascotStyle::Eyes => MascotPose::EyesRest,
            MascotStyle::Star => MascotPose::Celebrating,
        }
    }
}

struct PixelGrid<'a> {
    painter: &'a egui::Painter,
    origin: Pos2,
    px: f32,
}

impl<'a> PixelGrid<'a> {
    fn new(painter: &'a egui::Painter, rect: Rect, grid_size: i32) -> Self {
        let side = rect.width().min(rect.height());
        let px = (side / grid_size as f32).floor().max(1.0);
        let used = px * grid_size as f32;
        let origin = Pos2::new(
            (rect.center().x - used * 0.5).floor(),
            (rect.center().y - used * 0.5).floor(),
        );
        Self { painter, origin, px }
    }

    fn dot(&self, x: i32, y: i32, color: Color32) {
        let r = Rect::from_min_size(
            Pos2::new(self.origin.x + x as f32 * self.px, self.origin.y + y as f32 * self.px),
            Vec2::splat(self.px),
        );
        self.painter.rect_filled(r, CornerRadius::ZERO, color);
    }

    fn rect(&self, x: i32, y: i32, w: i32, h: i32, color: Color32) {
        let r = Rect::from_min_size(
            Pos2::new(self.origin.x + x as f32 * self.px, self.origin.y + y as f32 * self.px),
            Vec2::new(w as f32 * self.px, h as f32 * self.px),
        );
        self.painter.rect_filled(r, CornerRadius::ZERO, color);
    }

    fn draw_map(&self, ox: i32, oy: i32, rows: &[&str], color_fn: impl Fn(u8) -> Option<Color32>) {
        for (ry, row) in rows.iter().enumerate() {
            for (rx, &ch) in row.as_bytes().iter().enumerate() {
                if let Some(col) = color_fn(ch) {
                    self.dot(ox + rx as i32, oy + ry as i32, col);
                }
            }
        }
    }
}

/// Animated pixel-art Wizard Cat mascot with RPG portrait framing, breathing/hopping motion,
/// magic staff shimmer, and pose-specific pixel accents.
pub fn paint_mochi_mascot(
    painter: &egui::Painter,
    rect: Rect,
    pose: MascotPose,
    palette: &ThemePalette,
    time_sec: f64,
) {
    let t = time_sec as f32;
    let is_large = rect.width() >= 90.0;
    let g = PixelGrid::new(painter, rect, 24);

    // RPG pixel portrait frame for larger portraits
    if is_large {
        let bg = match pose {
            MascotPose::TeaBreak => palette.break_soft,
            MascotPose::Stretching | MascotPose::Celebrating => palette.accent_soft,
            _ => palette.surface_alt,
        };
        g.rect(1, 1, 22, 22, palette.border_dark);
        g.rect(2, 2, 20, 20, bg);
        g.dot(2, 2, palette.border);
        g.dot(21, 2, palette.border);
        g.dot(2, 21, palette.border);
        g.dot(21, 21, palette.border);
    }

    // Pose-aware breathing, squash-and-stretch, and bounce animation
    let (bob_px, scale_x, scale_y, tint) = match pose {
        MascotPose::Stretching | MascotPose::Celebrating => {
            let hop = (t * 4.8).sin().abs();
            let bob = -hop * if is_large { 5.5 } else { 2.0 };
            let sx = 1.0 - hop * 0.035;
            let sy = 1.0 + hop * 0.04;
            (bob, sx, sy, Color32::WHITE)
        }
        MascotPose::Sleeping => {
            let breath = (t * 1.5).sin();
            let sx = 1.0 + breath * 0.018;
            let sy = 1.0 - breath * 0.018;
            (0.0, sx, sy, Color32::from_rgba_unmultiplied(215, 215, 232, 245))
        }
        MascotPose::TeaBreak => {
            let sway = (t * 2.0).sin();
            let bob = sway * if is_large { 2.2 } else { 1.0 };
            let sx = 1.0 + sway * 0.015;
            let sy = 1.0 - sway * 0.015;
            (bob, sx, sy, Color32::WHITE)
        }
        _ => {
            // Cozy idle breathing & subtle bobbing
            let breath = (t * 2.4).sin();
            let bob = breath * if is_large { 2.4 } else { 1.0 };
            let sx = 1.0 + breath * 0.018;
            let sy = 1.0 - breath * 0.018;
            (bob, sx, sy, Color32::WHITE)
        }
    };

    // Subtle ground shadow under the wizard cat (only on large portrait)
    if is_large {
        let shadow_shrink = (bob_px.abs() * 0.25).min(2.0) as i32;
        g.rect(
            6 + shadow_shrink,
            20,
            (12 - shadow_shrink * 2).max(6),
            1,
            Color32::from_black_alpha(if palette.is_dark { 95 } else { 42 }),
        );
    }

    // Soft pulsing cyan magic aura around the crystal staff tip (top-right of sprite)
    let side = if is_large {
        rect.width().min(rect.height()) * 0.78
    } else {
        rect.width().min(rect.height()) * 0.96
    };
    let w = side * scale_x;
    let h = side * scale_y;
    let anchor_bottom = if is_large {
        rect.bottom() - rect.height() * 0.13
    } else {
        rect.bottom() - 1.0
    };
    let sprite_rect = Rect::from_min_size(
        Pos2::new(
            (rect.center().x - w * 0.5).round(),
            (anchor_bottom - h + bob_px).round(),
        ),
        Vec2::new(w, h),
    );

    if is_large && !matches!(pose, MascotPose::Sleeping) {
        let pulse = 0.5 + 0.5 * (t * 3.6).sin();
        let crystal_pos = Pos2::new(
            sprite_rect.left() + sprite_rect.width() * 0.84,
            sprite_rect.top() + sprite_rect.height() * 0.34,
        );
        let glow_alpha = (28.0 + pulse * 46.0) as u8;
        painter.circle_filled(
            crystal_pos,
            sprite_rect.width() * (0.09 + pulse * 0.03),
            Color32::from_rgba_unmultiplied(92, 232, 255, glow_alpha),
        );
    }

    // Render crisp nearest-neighbor pixel-art wizard cat texture
    let tex = wizard_cat_texture(painter.ctx());
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    painter.image(tex.id(), sprite_rect, uv, tint);

    // Pose-specific animated pixel accents on large portraits
    if is_large {
        match pose {
            MascotPose::Stretching | MascotPose::Celebrating => {
                let hy = 2 + if ((t * 2.5) as i32) % 2 == 0 { 0 } else { 1 };
                g.draw_map(
                    3,
                    hy,
                    &[".H.H.", "HHHHH", ".HHH.", "..H.."],
                    |ch| (ch == b'H').then_some(palette.accent),
                );
                if ((t * 3.0) as i32) % 2 == 0 {
                    g.dot(19, 3, palette.warning);
                    g.dot(4, 8, palette.warning);
                } else {
                    g.dot(20, 4, palette.accent);
                    g.dot(3, 7, palette.accent);
                }
            }
            MascotPose::Sleeping => {
                let zp = ((t * 1.6) as i32) % 3;
                g.draw_map(
                    17,
                    4 - zp,
                    &["ZZZ", "..Z", ".Z.", "ZZZ"],
                    |ch| (ch == b'Z').then_some(palette.accent),
                );
            }
            MascotPose::WaterDrop => {
                let dy = 2 + if ((t * 2.2) as i32) % 2 == 0 { 0 } else { 1 };
                let blue = Color32::from_rgb(76, 178, 244);
                g.draw_map(
                    17,
                    dy,
                    &["..O..", ".OBO.", "OBWBO", "OBBBO", ".OOO."],
                    |ch| match ch {
                        b'O' => Some(palette.mascot_outline),
                        b'B' => Some(blue),
                        b'W' => Some(Color32::WHITE),
                        _ => None,
                    },
                );
            }
            MascotPose::EyesRest => {
                let p = ((t * 2.4) as i32) % 2;
                let c1 = if p == 0 { palette.break_accent } else { palette.warning };
                let c2 = if p == 0 { palette.accent } else { palette.break_accent };
                g.draw_map(18, 3, &[".S.", "SSS", ".S."], |ch| (ch == b'S').then_some(c1));
                g.draw_map(3, 4, &[".S.", "SSS", ".S."], |ch| (ch == b'S').then_some(c2));
            }
            MascotPose::TeaBreak => {
                let p = ((t * 2.2) as i32) % 3;
                g.dot(4, 6 - p, palette.break_accent);
                g.dot(6, 5 - ((p + 1) % 3), palette.warning);
            }
            MascotPose::Focusing => {}
        }
    }
}

/// Paints a smooth circular countdown ring with a round orbiting highlight dot
/// aligned pixel-perfectly on the ring centerline across all themes.
pub fn paint_timer_ring(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    thickness: f32,
    progress: f32,
    ring_color: Color32,
    track_color: Color32,
    time_text: &str,
    sub_text: &str,
    palette: &ThemePalette,
) {
    // Background track ring drawn as a closed polyline so its centerline is
    // strictly at `radius` (unlike `circle_stroke` which strokes outside in egui 0.31).
    let track_segs = 112usize;
    let track_pts: Vec<Pos2> = (0..track_segs)
        .map(|i| {
            let a = TAU * (i as f32 / track_segs as f32);
            Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin())
        })
        .collect();
    painter.add(Shape::closed_line(
        track_pts,
        Stroke::new(thickness, track_color),
    ));

    // Active progress arc starting from 12 o'clock (-PI/2) clockwise
    let clamped = progress.clamp(0.0, 1.0);
    let start = -FRAC_PI_2;
    let end = start + TAU * clamped;
    let start_pt = Pos2::new(center.x + radius * start.cos(), center.y + radius * start.sin());
    let end_pt = Pos2::new(center.x + radius * end.cos(), center.y + radius * end.sin());

    if clamped > 0.0005 {
        let segs = ((clamped * 112.0).ceil() as usize).max(4);
        let pts: Vec<Pos2> = (0..=segs)
            .map(|i| {
                let a = start + (end - start) * (i as f32 / segs as f32);
                Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin())
            })
            .collect();

        // Soft outer glow behind progress arc
        let glow = Color32::from_rgba_unmultiplied(
            ring_color.r(),
            ring_color.g(),
            ring_color.b(),
            if palette.is_dark { 58 } else { 44 },
        );
        painter.add(Shape::line(pts.clone(), Stroke::new(thickness + 5.0, glow)));
        painter.add(Shape::line(pts, Stroke::new(thickness, ring_color)));

        // Smooth rounded start cap right on the centerline
        painter.circle_filled(start_pt, thickness * 0.5, ring_color);
    }

    // Orbiting round pearl indicator — always visible & centered strictly on `radius`
    let dot_halo = Color32::from_rgba_unmultiplied(
        ring_color.r(),
        ring_color.g(),
        ring_color.b(),
        if palette.is_dark { 75 } else { 55 },
    );
    painter.circle_filled(end_pt, thickness * 0.88, dot_halo);
    painter.circle_filled(end_pt, thickness * 0.62, ring_color);
    painter.circle_filled(end_pt, thickness * 0.30, palette.surface);

    // Center big timer typography
    painter.text(
        Pos2::new(center.x, center.y - 6.0),
        egui::Align2::CENTER_CENTER,
        time_text,
        egui::FontId::proportional(radius * 0.44),
        palette.text,
    );
    painter.text(
        Pos2::new(center.x, center.y + radius * 0.30),
        egui::Align2::CENTER_CENTER,
        sub_text,
        egui::FontId::proportional(13.0),
        palette.text_muted,
    );
}

/// Returns the 64x64 pixel-art Wizard Cat RGBA icon decoded from the embedded PNG,
/// used for the window taskbar icon, Windows system tray icon, and corner RPG popup portrait.
pub fn generate_window_icon() -> egui::IconData {
    static CACHED: OnceLock<(u32, u32, Vec<u8>)> = OnceLock::new();
    let (width, height, rgba) = CACHED.get_or_init(|| decode_png_rgba(WIZARD_CAT_ICON_PNG));
    egui::IconData {
        rgba: rgba.clone(),
        width: *width,
        height: *height,
    }
}
