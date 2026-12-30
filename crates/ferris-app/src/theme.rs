//! Visual theme — Rust-Orange & Cobalt-Blue rectangular engineering workbench aesthetic,
//! driven by `LayoutConfig` so the feature-gated in-app editor can tune spacing,
//! corner radius, border width, tracking (letter spacing), and accent colors live.

use egui::text::LayoutJob;
use egui::{
    Align2, Color32, CornerRadius, FontFamily, FontId, Margin, Pos2, Rect, Response, Sense,
    Stroke, StrokeKind, TextFormat, Ui, Vec2,
};
use ferris_core::editor_config::LayoutConfig;
use ferris_core::highlighter::{TokenKind, tokenize};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub surface_alt: Color32,
    pub code_bg: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub green: Color32,
    pub green_dark: Color32,
    pub blue: Color32,
    pub blue_dark: Color32,
    pub orange: Color32,
    pub orange_dark: Color32,
    pub purple: Color32,
    pub red: Color32,
    pub red_dark: Color32,
    pub gold: Color32,
    pub dark_mode: bool,
    pub corner_radius: u8,
    pub border_width: f32,
    pub card_padding: f32,
    pub card_gap: f32,
    pub body_font_size: f32,
    pub code_font_size: f32,
    pub heading_scale: f32,
    pub letter_spacing: f32,
}

fn darken(c: Color32, factor: f32) -> Color32 {
    Color32::from_rgb(
        (c.r() as f32 * factor).clamp(0.0, 255.0) as u8,
        (c.g() as f32 * factor).clamp(0.0, 255.0) as u8,
        (c.b() as f32 * factor).clamp(0.0, 255.0) as u8,
    )
}

impl Palette {
    pub fn for_mode(dark_mode: bool, cfg: &LayoutConfig) -> Self {
        let orange = rgb(cfg.accent_orange);
        let blue = rgb(cfg.accent_blue);
        if dark_mode {
            Self {
                bg: Color32::from_rgb(14, 22, 33),
                sidebar: Color32::from_rgb(11, 18, 27),
                surface: Color32::from_rgb(20, 31, 46),
                surface_alt: Color32::from_rgb(28, 43, 62),
                code_bg: Color32::from_rgb(10, 15, 23),
                border: Color32::from_rgb(46, 68, 96),
                text: Color32::from_rgb(236, 243, 250),
                text_muted: Color32::from_rgb(144, 166, 190),
                green: Color32::from_rgb(46, 174, 134),
                green_dark: Color32::from_rgb(30, 128, 96),
                blue,
                blue_dark: darken(blue, 0.72),
                orange,
                orange_dark: darken(orange, 0.72),
                purple: Color32::from_rgb(138, 92, 232),
                red: Color32::from_rgb(235, 82, 76),
                red_dark: Color32::from_rgb(176, 46, 42),
                gold: Color32::from_rgb(245, 166, 42),
                dark_mode: true,
                corner_radius: cfg.corner_radius,
                border_width: cfg.border_width,
                card_padding: cfg.card_padding,
                card_gap: cfg.card_gap,
                body_font_size: cfg.body_font_size,
                code_font_size: cfg.code_font_size,
                heading_scale: cfg.heading_scale,
                letter_spacing: cfg.letter_spacing,
            }
        } else {
            Self {
                bg: Color32::from_rgb(242, 246, 251),
                sidebar: Color32::from_rgb(255, 255, 255),
                surface: Color32::from_rgb(255, 255, 255),
                surface_alt: Color32::from_rgb(230, 238, 247),
                code_bg: Color32::from_rgb(17, 25, 36),
                border: Color32::from_rgb(198, 212, 228),
                text: Color32::from_rgb(20, 32, 48),
                text_muted: Color32::from_rgb(86, 106, 128),
                green: Color32::from_rgb(26, 148, 108),
                green_dark: Color32::from_rgb(18, 110, 80),
                blue: darken(blue, 0.88),
                blue_dark: darken(blue, 0.65),
                orange: darken(orange, 0.92),
                orange_dark: darken(orange, 0.68),
                purple: Color32::from_rgb(106, 62, 196),
                red: Color32::from_rgb(204, 48, 44),
                red_dark: Color32::from_rgb(152, 30, 26),
                gold: Color32::from_rgb(162, 92, 0),
                dark_mode: false,
                corner_radius: cfg.corner_radius,
                border_width: cfg.border_width,
                card_padding: cfg.card_padding,
                card_gap: cfg.card_gap,
                body_font_size: cfg.body_font_size,
                code_font_size: cfg.code_font_size,
                heading_scale: cfg.heading_scale,
                letter_spacing: cfg.letter_spacing,
            }
        }
    }

    pub fn radius(&self) -> CornerRadius {
        CornerRadius::same(self.corner_radius)
    }

    pub fn h(&self, base: f32) -> f32 {
        (base * self.heading_scale).clamp(10.0, 48.0)
    }

    pub fn apply_visuals(&self, ctx: &egui::Context) {
        let mut visuals = if self.dark_mode {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = self.bg;
        visuals.window_fill = self.surface;
        visuals.extreme_bg_color = if self.dark_mode {
            self.code_bg
        } else {
            Color32::WHITE
        };
        visuals.override_text_color = Some(self.text);
        visuals.window_stroke = Stroke::new(self.border_width, self.border);
        visuals.window_corner_radius = self.radius();
        visuals.widgets.noninteractive.bg_fill = self.surface;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, self.text);
        visuals.widgets.inactive.bg_fill = self.surface_alt;
        visuals.widgets.inactive.weak_bg_fill = self.surface_alt;
        visuals.widgets.inactive.corner_radius = self.radius();
        let hover_bg = if self.dark_mode {
            brighten(self.surface_alt, 18)
        } else {
            darken(self.surface_alt, 0.91)
        };
        visuals.widgets.hovered.bg_fill = hover_bg;
        visuals.widgets.hovered.weak_bg_fill = hover_bg;
        visuals.widgets.hovered.corner_radius = self.radius();
        visuals.widgets.active.bg_fill = self.orange.linear_multiply(0.28);
        visuals.widgets.active.weak_bg_fill = self.orange.linear_multiply(0.28);
        visuals.widgets.active.corner_radius = self.radius();
        visuals.selection.bg_fill = self.orange.linear_multiply(0.32);
        ctx.set_visuals(visuals);
    }
}

pub fn rgb(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// Renders a frame whose **outer** width mathematically equals `ui.available_width()`,
/// preventing frames from ever extending past the right edge of their parent container.
pub fn bounded_frame<R>(
    ui: &mut Ui,
    frame: egui::Frame,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let outer_w = ui.available_width().max(40.0);
    let pad_x = frame.inner_margin.left as f32 + frame.inner_margin.right as f32;
    let stroke_x = frame.stroke.width * 2.0;
    let inner_w = (outer_w - pad_x - stroke_x).max(20.0);

    frame.show(ui, |ui| {
        ui.set_min_width(inner_w);
        ui.set_max_width(inner_w);
        add_contents(ui)
    })
}

/// Standard architectural rectangular card container.
pub fn card_frame(pal: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(pal.surface)
        .stroke(Stroke::new(pal.border_width, pal.border))
        .corner_radius(pal.radius())
        .inner_margin(Margin::same(pal.card_padding.clamp(4.0, 40.0) as i8))
}

/// Crisp rectangular action button with clean border & subtle hover lift.
pub fn chunky_button(
    ui: &mut Ui,
    label: impl Into<String>,
    fill: Color32,
    border: Color32,
    text_color: Color32,
    size: Vec2,
    enabled: bool,
) -> Response {
    let text = label.into();
    let clamped_w = size.x.min(ui.available_width().max(size.x.min(60.0)));
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(clamped_w, size.y),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );

    let painter = ui.painter().with_clip_rect(rect);
    let radius = CornerRadius::same(4);
    let pressed = enabled && resp.is_pointer_button_down_on();
    let hovered = enabled && resp.hovered();

    let dark = ui.ctx().global_style().visuals.dark_mode;
    let (bg, edge, fg) = if !enabled {
        if dark {
            (
                Color32::from_rgb(48, 62, 78),
                Color32::from_rgb(64, 80, 98),
                Color32::from_rgb(138, 154, 170),
            )
        } else {
            (
                Color32::from_rgb(218, 226, 236),
                Color32::from_rgb(192, 204, 218),
                Color32::from_rgb(112, 128, 146),
            )
        }
    } else if pressed {
        (border, border, text_color)
    } else if hovered {
        (brighten(fill, 18), brighten(border, 22), text_color)
    } else {
        (fill, border, text_color)
    };

    painter.rect_filled(rect, radius, bg);
    painter.rect_stroke(rect, radius, Stroke::new(1.5, edge), StrokeKind::Inside);

    if enabled && !pressed {
        let strip = Rect::from_min_max(
            Pos2::new(rect.min.x + 1.0, rect.max.y - 3.0),
            Pos2::new(rect.max.x - 1.0, rect.max.y - 1.0),
        );
        painter.rect_filled(strip, CornerRadius::ZERO, Color32::from_black_alpha(55));
    }

    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        text,
        FontId::proportional(13.5),
        fg,
    );

    if enabled && hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    resp
}

pub fn brighten(c: Color32, delta: u8) -> Color32 {
    Color32::from_rgb(
        c.r().saturating_add(delta),
        c.g().saturating_add(delta),
        c.b().saturating_add(delta),
    )
}

/// Sleek sharp-edged rectangular progress bar.
pub fn glossy_progress_bar(ui: &mut Ui, frac: f32, height: f32, fill: Color32, track: Color32) {
    let frac = frac.clamp(0.0, 1.0);
    let desired = Vec2::new(ui.available_width().max(40.0), height);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let radius = CornerRadius::same(2);
    let p = ui.painter();
    p.rect_filled(rect, radius, track);
    if frac > 0.005 {
        let w = (rect.width() * frac).max(3.0);
        let fill_rect = Rect::from_min_size(rect.min, Vec2::new(w, height));
        p.rect_filled(fill_rect, radius, fill);
    }
}

/// Builds a syntax-highlighted `LayoutJob` for Rust source code with configurable tracking.
pub fn highlight_rust_job_tracked(code: &str, font_size: f32, extra_letter_spacing: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let font_id = FontId::new(font_size, FontFamily::Monospace);

    for tok in tokenize(code) {
        let (color, bg) = match tok.kind {
            TokenKind::Keyword => (Color32::from_rgb(255, 146, 76), Color32::TRANSPARENT),
            TokenKind::Type => (Color32::from_rgb(104, 186, 255), Color32::TRANSPARENT),
            TokenKind::Macro => (Color32::from_rgb(248, 198, 92), Color32::TRANSPARENT),
            TokenKind::String => (Color32::from_rgb(148, 212, 255), Color32::TRANSPARENT),
            TokenKind::Comment => (Color32::from_rgb(122, 144, 168), Color32::TRANSPARENT),
            TokenKind::Number => (Color32::from_rgb(255, 192, 102), Color32::TRANSPARENT),
            TokenKind::Lifetime => (Color32::from_rgb(255, 152, 86), Color32::TRANSPARENT),
            TokenKind::Attribute => (Color32::from_rgb(112, 214, 182), Color32::TRANSPARENT),
            TokenKind::Punctuation => (Color32::from_rgb(196, 212, 228), Color32::TRANSPARENT),
            TokenKind::Blank => (
                Color32::from_rgb(255, 200, 72),
                Color32::from_rgba_unmultiplied(240, 128, 32, 60),
            ),
            TokenKind::Plain => (Color32::from_rgb(230, 238, 246), Color32::TRANSPARENT),
        };
        let mut fmt = TextFormat {
            font_id: font_id.clone(),
            color,
            background: bg,
            extra_letter_spacing,
            ..Default::default()
        };
        if tok.kind == TokenKind::Comment {
            fmt.italics = true;
        }
        job.append(tok.text, 0.0, fmt);
    }

    job
}

/// Renders a crisp rectangular code panel with Rust syntax highlighting — strictly bounded.
pub fn code_block(ui: &mut Ui, pal: &Palette, code: &str, font_size: f32) {
    let frame = egui::Frame::new()
        .fill(pal.code_bg)
        .stroke(Stroke::new(pal.border_width, pal.border))
        .corner_radius(pal.radius())
        .inner_margin(Margin::symmetric(14, 10));
    bounded_frame(ui, frame, |ui| {
        let mut job = highlight_rust_job_tracked(code, font_size, pal.letter_spacing);
        job.wrap.max_width = ui.available_width();
        ui.label(job);
    });
}

/// Mascot expression state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FerrisMood {
    Happy,
    Excited,
    Thinking,
    Oops,
}

/// Vector-drawn orange crab mascot inspired by Ferris (CC0) using `egui::Painter`.
pub fn draw_ferris(ui: &mut Ui, size: f32, mood: FerrisMood) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(size, size * 0.78), Sense::hover());
    let p = ui.painter();
    let cx = rect.center().x;
    let cy = rect.center().y + size * 0.05;
    let s = size / 100.0;

    let shell = Color32::from_rgb(240, 108, 28);
    let shell_dark = Color32::from_rgb(186, 74, 10);
    let shell_hi = Color32::from_rgb(255, 166, 98);
    let leg_col = Color32::from_rgb(212, 86, 18);

    let t = ui.input(|i| i.time) as f32;
    let bob = if mood == FerrisMood::Excited {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(32));
        (t * 7.0).sin().abs() * -4.0 * s
    } else {
        0.0
    };
    let cy = cy + bob;

    for side in [-1.0_f32, 1.0_f32] {
        for i in 0..3 {
            let y_base = cy + (i as f32 * 6.5 - 2.0) * s;
            let x_base = cx + side * 27.0 * s;
            let x_tip = cx + side * (41.0 - i as f32 * 2.5) * s;
            let y_tip = y_base + (6.0 + i as f32 * 3.0) * s;
            p.line_segment(
                [Pos2::new(x_base, y_base), Pos2::new(x_tip, y_tip)],
                Stroke::new(4.2 * s, leg_col),
            );
        }
        let arm_end = Pos2::new(cx + side * 34.0 * s, cy - 16.0 * s);
        p.line_segment(
            [Pos2::new(cx + side * 22.0 * s, cy - 4.0 * s), arm_end],
            Stroke::new(5.0 * s, shell_dark),
        );
        p.circle_filled(arm_end, 10.5 * s, shell);
        p.circle_stroke(arm_end, 10.5 * s, Stroke::new(1.5 * s, shell_dark));
        p.circle_filled(
            Pos2::new(arm_end.x + side * 3.5 * s, arm_end.y - 7.5 * s),
            3.8 * s,
            shell_dark,
        );
    }

    p.circle_filled(Pos2::new(cx, cy + 2.0 * s), 28.0 * s, shell_dark);
    p.rect_filled(
        Rect::from_center_size(Pos2::new(cx, cy), Vec2::new(62.0 * s, 40.0 * s)),
        CornerRadius::same((16.0 * s) as u8),
        shell,
    );
    for off in [-16.0_f32, 0.0, 16.0] {
        p.circle_filled(Pos2::new(cx + off * s, cy - 16.0 * s), 8.5 * s, shell);
    }
    p.circle_filled(Pos2::new(cx - 11.0 * s, cy - 10.0 * s), 5.0 * s, shell_hi);

    let eye_y = cy - 4.0 * s;
    for side in [-1.0_f32, 1.0_f32] {
        let ex = cx + side * 12.0 * s;
        p.circle_filled(Pos2::new(ex, eye_y), 6.2 * s, Color32::WHITE);
        p.circle_filled(
            Pos2::new(ex + side * 0.8 * s, eye_y + 0.5 * s),
            3.3 * s,
            Color32::from_rgb(20, 26, 36),
        );
        p.circle_filled(
            Pos2::new(ex - 1.2 * s, eye_y - 1.6 * s),
            1.4 * s,
            Color32::WHITE,
        );
    }

    let mouth_col = Color32::from_rgb(76, 22, 6);
    match mood {
        FerrisMood::Happy => {
            p.line_segment(
                [Pos2::new(cx - 6.0 * s, cy + 7.0 * s), Pos2::new(cx, cy + 11.0 * s)],
                Stroke::new(2.2 * s, mouth_col),
            );
            p.line_segment(
                [Pos2::new(cx, cy + 11.0 * s), Pos2::new(cx + 6.0 * s, cy + 7.0 * s)],
                Stroke::new(2.2 * s, mouth_col),
            );
        }
        FerrisMood::Excited => {
            p.circle_filled(Pos2::new(cx, cy + 9.0 * s), 5.5 * s, mouth_col);
            p.circle_filled(
                Pos2::new(cx, cy + 11.0 * s),
                3.0 * s,
                Color32::from_rgb(255, 130, 120),
            );
        }
        FerrisMood::Thinking => {
            p.line_segment(
                [Pos2::new(cx - 5.0 * s, cy + 9.0 * s), Pos2::new(cx + 5.0 * s, cy + 8.0 * s)],
                Stroke::new(2.2 * s, mouth_col),
            );
        }
        FerrisMood::Oops => {
            p.line_segment(
                [Pos2::new(cx - 6.0 * s, cy + 11.0 * s), Pos2::new(cx, cy + 7.5 * s)],
                Stroke::new(2.2 * s, mouth_col),
            );
            p.line_segment(
                [Pos2::new(cx, cy + 7.5 * s), Pos2::new(cx + 6.0 * s, cy + 11.0 * s)],
                Stroke::new(2.2 * s, mouth_col),
            );
        }
    }
}

/// Tightly fitted rectangular tag badge — never stretches across `vertical_centered`.
pub fn pill_badge(ui: &mut Ui, text: impl Into<String>, bg: Color32, fg: Color32) {
    let text = text.into();
    let wrap_w = (ui.available_width() - 16.0).max(40.0);
    let galley = ui
        .painter()
        .layout(text, FontId::proportional(11.5), fg, wrap_w);
    let pad = Vec2::new(8.0, 3.0);
    let (rect, _) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(3), bg);
    ui.painter().galley(rect.min + pad, galley, fg);
}

/// Rectangular selectable option row for multiple choice & diagnostics.
pub fn option_card(
    ui: &mut Ui,
    pal: &Palette,
    shortcut: &str,
    label: &str,
    selected: bool,
    state: Option<bool>,
) -> Response {
    let width = ui.available_width().max(80.0);
    let wrap_w = (width - 64.0).max(60.0);
    let mut job = LayoutJob::default();
    job.append(
        label,
        0.0,
        TextFormat {
            font_id: FontId::proportional(pal.body_font_size),
            color: pal.text,
            extra_letter_spacing: pal.letter_spacing,
            ..Default::default()
        },
    );
    job.wrap.max_width = wrap_w;
    let galley = ui.painter().layout_job(job);
    let height = (galley.size().y + 24.0).max(46.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());

    let (fill, border, badge_bg) = match state {
        Some(true) => (pal.green.linear_multiply(0.16), pal.green, pal.green),
        Some(false) => (pal.red.linear_multiply(0.16), pal.red, pal.red),
        None if selected => (pal.blue.linear_multiply(0.18), pal.blue, pal.blue),
        None if resp.hovered() => (pal.surface_alt, pal.orange, pal.orange),
        None => (pal.surface, pal.border, pal.surface_alt),
    };

    let p = ui.painter();
    let r = pal.radius();
    p.rect_filled(rect, r, fill);
    p.rect_stroke(
        rect,
        r,
        Stroke::new(
            if selected || state.is_some() { 2.0 } else { pal.border_width },
            border,
        ),
        StrokeKind::Inside,
    );

    if selected || state.is_some() {
        let bar = Rect::from_min_max(rect.min, Pos2::new(rect.min.x + 4.0, rect.max.y));
        p.rect_filled(bar, CornerRadius::ZERO, border);
    }

    let key_rect = Rect::from_center_size(
        Pos2::new(rect.min.x + 26.0, rect.center().y),
        Vec2::new(24.0, 24.0),
    );
    p.rect_filled(key_rect, CornerRadius::same(3), badge_bg);
    p.text(
        key_rect.center(),
        Align2::CENTER_CENTER,
        shortcut,
        FontId::monospace(12.5),
        if selected || state.is_some() || resp.hovered() {
            Color32::WHITE
        } else {
            pal.text_muted
        },
    );

    let text_pos = Pos2::new(rect.min.x + 48.0, rect.center().y - galley.size().y / 2.0);
    p.galley(text_pos, galley, pal.text);

    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    resp
}
