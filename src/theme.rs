use crate::config::ThemeId;
use egui::{Color32, CornerRadius, Margin, Pos2, Rect, Shadow, Stroke, Visuals};

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub is_dark: bool,
    pub bg: Color32,
    pub bg_grid: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub border: Color32,
    pub border_dark: Color32,
    pub bevel_light: Color32,
    pub bevel_shadow: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_text: Color32,
    pub break_accent: Color32,
    pub break_soft: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub ring_track: Color32,
    pub mascot_body: Color32,
    pub mascot_shade: Color32,
    pub mascot_outline: Color32,
    pub mascot_ear_inner: Color32,
    pub mascot_blush: Color32,
    pub mug_color: Color32,
}

impl ThemePalette {
    pub fn for_theme(id: ThemeId) -> Self {
        match id {
            ThemeId::SakuraMilk => Self {
                is_dark: false,
                bg: Color32::from_rgb(252, 236, 240),
                bg_grid: Color32::from_rgb(245, 222, 229),
                surface: Color32::from_rgb(255, 249, 246),
                surface_alt: Color32::from_rgb(248, 226, 232),
                border: Color32::from_rgb(206, 134, 158),
                border_dark: Color32::from_rgb(92, 48, 66),
                bevel_light: Color32::from_rgb(255, 255, 255),
                bevel_shadow: Color32::from_rgb(232, 194, 206),
                text: Color32::from_rgb(64, 34, 48),
                text_muted: Color32::from_rgb(132, 86, 104),
                accent: Color32::from_rgb(228, 96, 142),
                accent_soft: Color32::from_rgb(254, 214, 228),
                accent_text: Color32::WHITE,
                break_accent: Color32::from_rgb(76, 166, 132),
                break_soft: Color32::from_rgb(214, 244, 232),
                success: Color32::from_rgb(72, 162, 114),
                warning: Color32::from_rgb(224, 146, 56),
                danger: Color32::from_rgb(212, 76, 94),
                ring_track: Color32::from_rgb(236, 206, 218),
                mascot_body: Color32::from_rgb(255, 252, 250),
                mascot_shade: Color32::from_rgb(242, 224, 230),
                mascot_outline: Color32::from_rgb(72, 38, 54),
                mascot_ear_inner: Color32::from_rgb(255, 168, 196),
                mascot_blush: Color32::from_rgb(255, 148, 182),
                mug_color: Color32::from_rgb(238, 122, 162),
            },
            ThemeId::MatchaCream => Self {
                is_dark: false,
                bg: Color32::from_rgb(232, 240, 222),
                bg_grid: Color32::from_rgb(218, 230, 205),
                surface: Color32::from_rgb(252, 250, 238),
                surface_alt: Color32::from_rgb(224, 236, 212),
                border: Color32::from_rgb(122, 162, 114),
                border_dark: Color32::from_rgb(54, 78, 52),
                bevel_light: Color32::from_rgb(255, 255, 248),
                bevel_shadow: Color32::from_rgb(196, 216, 182),
                text: Color32::from_rgb(42, 60, 42),
                text_muted: Color32::from_rgb(96, 120, 94),
                accent: Color32::from_rgb(86, 158, 94),
                accent_soft: Color32::from_rgb(210, 238, 212),
                accent_text: Color32::WHITE,
                break_accent: Color32::from_rgb(214, 136, 76),
                break_soft: Color32::from_rgb(250, 230, 208),
                success: Color32::from_rgb(68, 154, 96),
                warning: Color32::from_rgb(218, 148, 56),
                danger: Color32::from_rgb(204, 82, 82),
                ring_track: Color32::from_rgb(206, 224, 194),
                mascot_body: Color32::from_rgb(254, 252, 242),
                mascot_shade: Color32::from_rgb(232, 234, 216),
                mascot_outline: Color32::from_rgb(52, 72, 50),
                mascot_ear_inner: Color32::from_rgb(246, 182, 174),
                mascot_blush: Color32::from_rgb(248, 168, 158),
                mug_color: Color32::from_rgb(112, 178, 118),
            },
            ThemeId::PeachSorbet => Self {
                // Classic Stardew Valley warm wood & parchment palette!
                is_dark: false,
                bg: Color32::from_rgb(246, 224, 194),
                bg_grid: Color32::from_rgb(236, 210, 176),
                surface: Color32::from_rgb(255, 246, 226),
                surface_alt: Color32::from_rgb(248, 226, 196),
                border: Color32::from_rgb(184, 114, 62),
                border_dark: Color32::from_rgb(94, 48, 24),
                bevel_light: Color32::from_rgb(255, 252, 240),
                bevel_shadow: Color32::from_rgb(228, 194, 152),
                text: Color32::from_rgb(70, 38, 22),
                text_muted: Color32::from_rgb(138, 88, 56),
                accent: Color32::from_rgb(224, 112, 56),
                accent_soft: Color32::from_rgb(254, 218, 188),
                accent_text: Color32::WHITE,
                break_accent: Color32::from_rgb(76, 154, 170),
                break_soft: Color32::from_rgb(212, 240, 244),
                success: Color32::from_rgb(76, 158, 102),
                warning: Color32::from_rgb(218, 148, 42),
                danger: Color32::from_rgb(208, 74, 72),
                ring_track: Color32::from_rgb(236, 206, 172),
                mascot_body: Color32::from_rgb(255, 250, 240),
                mascot_shade: Color32::from_rgb(242, 222, 198),
                mascot_outline: Color32::from_rgb(84, 46, 26),
                mascot_ear_inner: Color32::from_rgb(252, 174, 142),
                mascot_blush: Color32::from_rgb(252, 154, 128),
                mug_color: Color32::from_rgb(228, 132, 82),
            },
            ThemeId::SkyMint => Self {
                is_dark: false,
                bg: Color32::from_rgb(224, 240, 252),
                bg_grid: Color32::from_rgb(208, 230, 246),
                surface: Color32::from_rgb(248, 253, 255),
                surface_alt: Color32::from_rgb(216, 236, 250),
                border: Color32::from_rgb(98, 152, 198),
                border_dark: Color32::from_rgb(38, 66, 96),
                bevel_light: Color32::from_rgb(255, 255, 255),
                bevel_shadow: Color32::from_rgb(184, 214, 236),
                text: Color32::from_rgb(34, 56, 78),
                text_muted: Color32::from_rgb(88, 118, 144),
                accent: Color32::from_rgb(64, 144, 214),
                accent_soft: Color32::from_rgb(204, 232, 254),
                accent_text: Color32::WHITE,
                break_accent: Color32::from_rgb(66, 176, 148),
                break_soft: Color32::from_rgb(206, 244, 234),
                success: Color32::from_rgb(56, 166, 130),
                warning: Color32::from_rgb(224, 154, 58),
                danger: Color32::from_rgb(214, 84, 98),
                ring_track: Color32::from_rgb(198, 224, 242),
                mascot_body: Color32::from_rgb(252, 254, 255),
                mascot_shade: Color32::from_rgb(224, 238, 248),
                mascot_outline: Color32::from_rgb(42, 68, 96),
                mascot_ear_inner: Color32::from_rgb(255, 180, 202),
                mascot_blush: Color32::from_rgb(255, 164, 190),
                mug_color: Color32::from_rgb(84, 182, 160),
            },
            ThemeId::LavenderNight => Self {
                // Vampire Survivors gothic pixel dark mode!
                is_dark: true,
                bg: Color32::from_rgb(22, 18, 36),
                bg_grid: Color32::from_rgb(30, 25, 48),
                surface: Color32::from_rgb(34, 29, 54),
                surface_alt: Color32::from_rgb(46, 40, 72),
                border: Color32::from_rgb(138, 114, 204),
                border_dark: Color32::from_rgb(12, 10, 22),
                bevel_light: Color32::from_rgb(76, 66, 114),
                bevel_shadow: Color32::from_rgb(20, 16, 34),
                text: Color32::from_rgb(246, 242, 255),
                text_muted: Color32::from_rgb(178, 170, 212),
                accent: Color32::from_rgb(194, 146, 255),
                accent_soft: Color32::from_rgb(66, 52, 104),
                accent_text: Color32::from_rgb(20, 14, 34),
                break_accent: Color32::from_rgb(104, 218, 186),
                break_soft: Color32::from_rgb(34, 72, 70),
                success: Color32::from_rgb(112, 222, 164),
                warning: Color32::from_rgb(248, 196, 88),
                danger: Color32::from_rgb(246, 112, 134),
                ring_track: Color32::from_rgb(56, 48, 86),
                mascot_body: Color32::from_rgb(246, 240, 254),
                mascot_shade: Color32::from_rgb(214, 202, 234),
                mascot_outline: Color32::from_rgb(24, 18, 40),
                mascot_ear_inner: Color32::from_rgb(246, 160, 206),
                mascot_blush: Color32::from_rgb(248, 142, 194),
                mug_color: Color32::from_rgb(164, 128, 240),
            },
            ThemeId::MidnightMocha => Self {
                // Cozy RPG tavern dark wood & gold!
                is_dark: true,
                bg: Color32::from_rgb(24, 18, 16),
                bg_grid: Color32::from_rgb(34, 26, 22),
                surface: Color32::from_rgb(40, 31, 26),
                surface_alt: Color32::from_rgb(54, 42, 36),
                border: Color32::from_rgb(166, 120, 74),
                border_dark: Color32::from_rgb(12, 8, 6),
                bevel_light: Color32::from_rgb(84, 66, 54),
                bevel_shadow: Color32::from_rgb(24, 18, 14),
                text: Color32::from_rgb(252, 244, 232),
                text_muted: Color32::from_rgb(194, 172, 152),
                accent: Color32::from_rgb(244, 176, 92),
                accent_soft: Color32::from_rgb(78, 56, 38),
                accent_text: Color32::from_rgb(30, 20, 14),
                break_accent: Color32::from_rgb(126, 206, 154),
                break_soft: Color32::from_rgb(40, 68, 52),
                success: Color32::from_rgb(128, 210, 144),
                warning: Color32::from_rgb(250, 198, 92),
                danger: Color32::from_rgb(242, 114, 108),
                ring_track: Color32::from_rgb(66, 52, 44),
                mascot_body: Color32::from_rgb(252, 244, 232),
                mascot_shade: Color32::from_rgb(226, 210, 192),
                mascot_outline: Color32::from_rgb(32, 22, 16),
                mascot_ear_inner: Color32::from_rgb(246, 172, 144),
                mascot_blush: Color32::from_rgb(248, 156, 132),
                mug_color: Color32::from_rgb(232, 152, 84),
            },
        }
    }

    pub fn apply_to_ctx(&self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        let mut visuals = if self.is_dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };

        // Crisp zero-radius pixel-art aesthetic with readable text
        visuals.override_text_color = Some(self.text);
        visuals.panel_fill = self.bg;
        visuals.window_fill = self.surface;
        visuals.extreme_bg_color = self.surface_alt;
        visuals.faint_bg_color = self.surface_alt;
        visuals.window_stroke = Stroke::new(2.0_f32, self.border_dark);
        visuals.window_corner_radius = CornerRadius::ZERO;
        // Crisp retro pixel shadow (zero blur!)
        visuals.window_shadow = Shadow {
            offset: [5, 5],
            blur: 0,
            spread: 0,
            color: Color32::from_black_alpha(if self.is_dark { 150 } else { 70 }),
        };

        visuals.selection.bg_fill = self.accent;
        visuals.selection.stroke = Stroke::new(2.0_f32, self.border_dark);

        visuals.widgets.noninteractive.bg_fill = self.surface;
        visuals.widgets.noninteractive.weak_bg_fill = self.surface_alt;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(2.0_f32, self.border);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.5_f32, self.text);
        visuals.widgets.noninteractive.corner_radius = CornerRadius::ZERO;

        visuals.widgets.inactive.bg_fill = self.surface_alt;
        visuals.widgets.inactive.weak_bg_fill = self.surface_alt;
        visuals.widgets.inactive.bg_stroke = Stroke::new(2.0_f32, self.border_dark);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.6_f32, self.text);
        visuals.widgets.inactive.corner_radius = CornerRadius::ZERO;

        visuals.widgets.hovered.bg_fill = self.accent_soft;
        visuals.widgets.hovered.weak_bg_fill = self.accent_soft;
        visuals.widgets.hovered.bg_stroke = Stroke::new(2.0_f32, self.accent);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.6_f32, self.text);
        visuals.widgets.hovered.corner_radius = CornerRadius::ZERO;

        visuals.widgets.active.bg_fill = self.accent;
        visuals.widgets.active.weak_bg_fill = self.accent;
        visuals.widgets.active.bg_stroke = Stroke::new(2.0_f32, self.border_dark);
        visuals.widgets.active.fg_stroke = Stroke::new(1.6_f32, self.accent_text);
        visuals.widgets.active.corner_radius = CornerRadius::ZERO;

        visuals.widgets.open.bg_fill = self.surface;
        visuals.widgets.open.weak_bg_fill = self.surface_alt;
        visuals.widgets.open.bg_stroke = Stroke::new(2.0_f32, self.accent);
        visuals.widgets.open.fg_stroke = Stroke::new(1.6_f32, self.text);
        visuals.widgets.open.corner_radius = CornerRadius::ZERO;

        style.visuals = visuals;
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(12.0, 7.0);
        style.spacing.window_margin = Margin::same(16);
        style.spacing.slider_width = 180.0;
        style.interaction.selectable_labels = false;

        ctx.set_style(style);
    }

    /// Main RPG panel card: crisp pixel outline, hard pixel drop shadow, zero blur.
    pub fn card_frame(&self) -> egui::Frame {
        egui::Frame::new()
            .fill(self.surface)
            .stroke(Stroke::new(2.0_f32, self.border_dark))
            .corner_radius(CornerRadius::ZERO)
            .inner_margin(Margin::same(16))
            .shadow(Shadow {
                offset: [4, 4],
                blur: 0,
                spread: 0,
                color: Color32::from_black_alpha(if self.is_dark { 130 } else { 52 }),
            })
    }

    /// Inner recessed pixel box for list rows & badges.
    pub fn soft_card_frame(&self) -> egui::Frame {
        egui::Frame::new()
            .fill(self.surface_alt)
            .stroke(Stroke::new(2.0_f32, self.border))
            .corner_radius(CornerRadius::ZERO)
            .inner_margin(Margin::same(10))
    }

    /// Paints Stardew Valley / RPG pixel-art inner bevel + decorative corner rivets on any card rect.
    pub fn paint_rpg_bevel(&self, painter: &egui::Painter, rect: Rect) {
        let inset = rect.shrink(2.0);
        // Inner wood/colored border ring
        painter.rect_stroke(
            inset,
            CornerRadius::ZERO,
            Stroke::new(2.0_f32, self.border),
            egui::StrokeKind::Inside,
        );
        // Inner top-left bright bevel & bottom-right shade bevel
        let b = rect.shrink(4.0);
        painter.line_segment(
            [Pos2::new(b.left(), b.top() + 1.0), Pos2::new(b.right(), b.top() + 1.0)],
            Stroke::new(2.0_f32, self.bevel_light),
        );
        painter.line_segment(
            [Pos2::new(b.left() + 1.0, b.top()), Pos2::new(b.left() + 1.0, b.bottom())],
            Stroke::new(2.0_f32, self.bevel_light),
        );
        painter.line_segment(
            [Pos2::new(b.left(), b.bottom() - 1.0), Pos2::new(b.right(), b.bottom() - 1.0)],
            Stroke::new(2.0_f32, self.bevel_shadow),
        );
        painter.line_segment(
            [Pos2::new(b.right() - 1.0, b.top()), Pos2::new(b.right() - 1.0, b.bottom())],
            Stroke::new(2.0_f32, self.bevel_shadow),
        );
        // 4 little pixel corner rivets (classic RPG dialog box accent!)
        let rivet = 4.0;
        let corners = [
            Pos2::new(rect.left() + 5.0, rect.top() + 5.0),
            Pos2::new(rect.right() - 5.0 - rivet, rect.top() + 5.0),
            Pos2::new(rect.left() + 5.0, rect.bottom() - 5.0 - rivet),
            Pos2::new(rect.right() - 5.0 - rivet, rect.bottom() - 5.0 - rivet),
        ];
        for c in corners {
            let r = Rect::from_min_size(c, egui::vec2(rivet, rivet));
            painter.rect_filled(r, CornerRadius::ZERO, self.border);
        }
    }

    /// Subtle retro pixel-tile dot pattern behind the main panel (single Mesh for low CPU).
    pub fn paint_pixel_backdrop(&self, painter: &egui::Painter, rect: Rect) {
        use egui::epaint::{Mesh, Vertex};

        let step = 32.0;
        let dot = 3.0;
        let col = self.bg_grid;
        let mut mesh = Mesh::default();

        let mut y = rect.top();
        let mut row = 0usize;
        while y < rect.bottom() {
            let mut x = rect.left() + if row % 2 == 0 { 0.0 } else { step * 0.5 };
            while x < rect.right() {
                let idx = mesh.vertices.len() as u32;
                mesh.vertices.push(Vertex {
                    pos: Pos2::new(x, y),
                    uv: egui::epaint::WHITE_UV,
                    color: col,
                });
                mesh.vertices.push(Vertex {
                    pos: Pos2::new(x + dot, y),
                    uv: egui::epaint::WHITE_UV,
                    color: col,
                });
                mesh.vertices.push(Vertex {
                    pos: Pos2::new(x + dot, y + dot),
                    uv: egui::epaint::WHITE_UV,
                    color: col,
                });
                mesh.vertices.push(Vertex {
                    pos: Pos2::new(x, y + dot),
                    uv: egui::epaint::WHITE_UV,
                    color: col,
                });
                mesh.indices
                    .extend_from_slice(&[idx, idx + 1, idx + 2, idx, idx + 2, idx + 3]);
                x += step;
            }
            y += step;
            row += 1;
        }
        painter.add(egui::Shape::mesh(mesh));
    }

    /// Soft flowing light waves with a chromatic shimmer (inspired by Chroma Waves).
    /// Rendered as GPU-accelerated vertex-colored `egui::Mesh` ribbons strictly within `rect`.
    pub fn chroma_waves_shape(&self, rect: Rect, time: f64, is_break: bool) -> egui::Shape {
        use egui::epaint::{Mesh, Vertex};

        if rect.width() < 8.0 || rect.height() < 8.0 {
            return egui::Shape::Noop;
        }

        let t = time as f32;
        let segments: usize = 20;
        let mut mesh = Mesh::default();

        // Smooth iridescent chromatic color that shifts along X and time
        let chroma_at = |u: f32, phase_offset: f32, alpha: u8| -> Color32 {
            let angle = (u * 1.15 + t * 0.18 + phase_offset) * std::f32::consts::TAU;
            let (r, g, b) = if is_break {
                // Mint / aqua / soft lavender shimmer during breaks
                let r = (0.42 + 0.36 * (angle + 2.2).sin()).clamp(0.0, 1.0);
                let g = (0.72 + 0.24 * (angle + 0.4).sin()).clamp(0.0, 1.0);
                let b = (0.76 + 0.22 * (angle + 4.1).sin()).clamp(0.0, 1.0);
                (r, g, b)
            } else if self.is_dark {
                // Rich luminous violet / cyan / rose chromatic shimmer for dark themes
                let r = (0.58 + 0.38 * (angle + 0.0).sin()).clamp(0.0, 1.0);
                let g = (0.48 + 0.38 * (angle + 2.1).sin()).clamp(0.0, 1.0);
                let b = (0.78 + 0.22 * (angle + 4.0).sin()).clamp(0.0, 1.0);
                (r, g, b)
            } else {
                // Airy pastel peach / lavender / sky shimmer for light themes
                let r = (0.68 + 0.28 * (angle + 0.2).sin()).clamp(0.0, 1.0);
                let g = (0.62 + 0.30 * (angle + 2.2).sin()).clamp(0.0, 1.0);
                let b = (0.78 + 0.20 * (angle + 4.2).sin()).clamp(0.0, 1.0);
                (r, g, b)
            };

            // Softly blend toward theme accent so it harmonizes with every palette
            let mix = 0.25;
            let ar = self.accent.r() as f32 / 255.0;
            let ag = self.accent.g() as f32 / 255.0;
            let ab = self.accent.b() as f32 / 255.0;
            let fr = ((r * (1.0 - mix) + ar * mix) * 255.0).round() as u8;
            let fg = ((g * (1.0 - mix) + ag * mix) * 255.0).round() as u8;
            let fb = ((b * (1.0 - mix) + ab * mix) * 255.0).round() as u8;
            Color32::from_rgba_unmultiplied(fr, fg, fb, alpha)
        };

        // 3 overlapping light ribbons: (base_y_frac, amp_px, freq, speed, half_thick, phase, alpha)
        let base_alpha = if self.is_dark { 44.0_f32 } else { 34.0_f32 };
        let waves: [(f32, f32, f32, f32, f32, f32, f32); 3] = [
            (0.28, 22.0, 1.40, 0.55, 58.0, 0.00, 0.90),
            (0.52, 26.0, 1.15, -0.44, 64.0, 0.33, 1.00),
            (0.75, 19.0, 1.65, 0.64, 52.0, 0.66, 0.88),
        ];

        for (base_y_frac, amp, freq, speed, half_thick, phase, alpha_mult) in waves {
            // Render outer soft glow + bright inner core for each wave
            for (thick_scale, peak_mult, phase_shift) in [
                (1.0_f32, 1.0_f32, 0.0_f32),
                (0.28_f32, 0.75_f32, 0.08_f32),
            ] {
                let ht = half_thick * thick_scale;
                let base_idx = mesh.vertices.len() as u32;

                for i in 0..=segments {
                    let u = i as f32 / segments as f32;
                    let x = rect.left() + u * rect.width();

                    let w1 = (u * freq * std::f32::consts::TAU + t * speed + phase * 6.28).sin();
                    let w2 = (u * (freq * 2.1) * std::f32::consts::TAU - t * speed * 0.7 + phase * 3.14).cos() * 0.35;
                    let center_y = rect.top() + rect.height() * base_y_frac + (w1 + w2) * amp;

                    // Gentle fade at left/right edges so waves feel soft inside the card
                    let edge_fade = (u * std::f32::consts::PI).sin().powf(0.45);
                    let shimmer = 0.82 + 0.18 * (u * 5.0 + t * 0.9 + phase * 6.0).sin();
                    let peak_a = (base_alpha * alpha_mult * peak_mult * edge_fade * shimmer)
                        .clamp(0.0, 90.0)
                        .round() as u8;

                    let y_top = (center_y - ht).clamp(rect.top(), rect.bottom());
                    let y_mid = center_y.clamp(rect.top(), rect.bottom());
                    let y_bot = (center_y + ht).clamp(rect.top(), rect.bottom());

                    let c_mid = chroma_at(u, phase + phase_shift, peak_a);
                    let c_edge = Color32::TRANSPARENT;

                    mesh.vertices.push(Vertex {
                        pos: Pos2::new(x, y_top),
                        uv: egui::epaint::WHITE_UV,
                        color: c_edge,
                    });
                    mesh.vertices.push(Vertex {
                        pos: Pos2::new(x, y_mid),
                        uv: egui::epaint::WHITE_UV,
                        color: c_mid,
                    });
                    mesh.vertices.push(Vertex {
                        pos: Pos2::new(x, y_bot),
                        uv: egui::epaint::WHITE_UV,
                        color: c_edge,
                    });

                    if i < segments {
                        let c0 = base_idx + (i as u32) * 3;
                        let c1 = c0 + 3;
                        // Upper half quad (top -> mid)
                        mesh.indices.extend_from_slice(&[c0, c0 + 1, c1, c1, c0 + 1, c1 + 1]);
                        // Lower half quad (mid -> bot)
                        mesh.indices.extend_from_slice(&[c0 + 1, c0 + 2, c1 + 1, c1 + 1, c0 + 2, c1 + 2]);
                    }
                }
            }
        }

        egui::Shape::mesh(mesh)
    }
}
