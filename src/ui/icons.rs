use std::f32::consts::{FRAC_PI_2, PI};

use egui::{
    self, Color32, CornerRadius, CursorIcon, Mesh, Pos2, Rect, Response, Sense, Shape, Stroke,
    Vec2,
    epaint::{Vertex, WHITE_UV},
};

pub const SETTINGS_WINDOW_TITLE: &str = "Liebert Dynamic Island — Settings";

/// Strict 4px spatial rhythm tokens shared across overlay tabs, popups, and Settings.
#[allow(dead_code)]
pub const SP_1: f32 = 4.0;
#[allow(dead_code)]
pub const SP_2: f32 = 8.0;
#[allow(dead_code)]
pub const SP_3: f32 = 12.0;
#[allow(dead_code)]
pub const SP_4: f32 = 16.0;
#[allow(dead_code)]
pub const SP_5: f32 = 20.0;
#[allow(dead_code)]
pub const SP_6: f32 = 24.0;

#[derive(Debug, Clone, Copy)]
pub struct NeutralRamp {
    pub base: Color32,
    pub rail_rgb: [u8; 3],
    pub surface: Color32,
    pub surface_2: Color32,
    pub surface_hover: Color32,
    pub window: Color32,
    pub text_strong: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub text_subtle: Color32,
    pub tint_rgb: [u8; 3],
}

impl NeutralRamp {
    pub const fn of(is_light: bool) -> Self {
        if is_light {
            Self {
                base: Color32::from_rgb(245, 246, 248),
                rail_rgb: [237, 239, 243],
                surface: Color32::WHITE,
                surface_2: Color32::from_rgb(236, 239, 244),
                surface_hover: Color32::from_rgb(224, 228, 236),
                window: Color32::from_rgb(252, 253, 255),
                text_strong: Color32::from_rgb(17, 19, 24),
                text: Color32::from_rgb(34, 38, 46),
                text_muted: Color32::from_rgb(100, 107, 120),
                text_subtle: Color32::from_rgb(138, 145, 158),
                tint_rgb: [17, 19, 24],
            }
        } else {
            Self {
                base: Color32::from_rgb(13, 14, 16),
                rail_rgb: [19, 20, 24],
                surface: Color32::from_rgb(20, 21, 26),
                surface_2: Color32::from_rgb(28, 30, 36),
                surface_hover: Color32::from_rgb(38, 41, 49),
                window: Color32::from_rgb(24, 26, 32),
                text_strong: Color32::from_rgb(244, 245, 247),
                text: Color32::from_rgb(218, 222, 230),
                text_muted: Color32::from_rgb(142, 148, 160),
                text_subtle: Color32::from_rgb(104, 110, 122),
                tint_rgb: [255, 255, 255],
            }
        }
    }
}

#[allow(dead_code)] // Subset used by overlay; full enum used by Settings UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Appearance,
    Features,
    System,
    Battery,
    About,
}

#[allow(dead_code)] // Navigation metadata used by Settings sidebar & shortcuts.
impl SettingsTab {
    pub fn label(self) -> &'static str {
        match self {
            Self::Appearance => "Display",
            Self::Features => "Features",
            Self::System => "System",
            Self::Battery => "Battery",
            Self::About => "About",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Appearance => "Layout, theme presets, clock",
            Self::Features => "Notifications, fullscreen hiding, timer",
            Self::System => "OS startup and taskbar resource monitors",
            Self::Battery => "Power status and low-battery alerts",
            Self::About => "Version info, release notes, runtime profile",
        }
    }

    pub fn icon(self) -> IconKind {
        match self {
            Self::Appearance => IconKind::Monitor,
            Self::Features => IconKind::Sliders,
            Self::System => IconKind::Cpu,
            Self::Battery => IconKind::Battery,
            Self::About => IconKind::Info,
        }
    }

    pub fn all() -> [Self; 5] {
        [
            Self::Appearance,
            Self::Features,
            Self::System,
            Self::Battery,
            Self::About,
        ]
    }
}

#[allow(dead_code)] // Shared vector icon variants across views.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Home,
    Settings,
    MusicNote,
    TodoCheck,
    Calendar,
    Timer,
    Clock,
    Sliders,
    Battery,
    Bell,
    Controls,
    Screenshot,
    Cpu,
    Gpu,
    Thermometer,
    Memory,
    Disk,
    ArrowUp,
    ArrowDown,
    Info,
    Shuffle,
    Previous,
    Play,
    Pause,
    Next,
    Repeat,
    RepeatOne,
    Close,
    Minimize,
    Maximize,
    Restore,
    Dot,
    ChevronLeft,
    ChevronRight,
    Volume,
    Muted,
    Sun,
    Wifi,
    Bluetooth,
    Moon,
    Microphone,
    Crop,
    Monitor,
    Record,
    Stop,
    Headphones,
    Refresh,
    Gamepad,
    Camera,
    Spark,
    Heart,
    Star,
    Bolt,
    Flame,
    Leaf,
    Crown,
}

pub fn icon_button(
    ui: &mut egui::Ui,
    kind: IconKind,
    hit_size: Vec2,
    icon_size: f32,
    color: Color32,
    fill: Color32,
    corner_radius: CornerRadius,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(hit_size, Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    if ui.is_rect_visible(rect) {
        let dark_fg = color.r() < 120 && color.g() < 120 && color.b() < 120;
        let tint_base = if dark_fg {
            Color32::from_rgb(17, 19, 24)
        } else {
            Color32::WHITE
        };
        let bg = if resp.is_pointer_button_down_on() {
            Color32::from_rgba_unmultiplied(
                tint_base.r(),
                tint_base.g(),
                tint_base.b(),
                fill.a().saturating_add(28),
            )
        } else if resp.hovered() {
            Color32::from_rgba_unmultiplied(
                tint_base.r(),
                tint_base.g(),
                tint_base.b(),
                fill.a().saturating_add(16),
            )
        } else {
            fill
        };
        if bg.a() > 0 {
            ui.painter().rect_filled(rect, corner_radius, bg);
        }
        let icon_rect = Rect::from_center_size(rect.center(), Vec2::splat(icon_size));
        paint_icon(ui.painter(), icon_rect, kind, color);
    }
    resp
}

pub fn paint_icon(painter: &egui::Painter, rect: Rect, kind: IconKind, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    // Unified single-weight optical stroke across overlay controls, Settings nav, and window chrome.
    let stroke_w = (s * 0.095).clamp(1.35, 1.75);
    let stroke = Stroke::new(stroke_w, color);

    match kind {
        IconKind::Home => {
            let peak = Pos2::new(c.x, c.y - s * 0.34);
            let eaves_l = Pos2::new(c.x - s * 0.36, c.y - s * 0.02);
            let eaves_r = Pos2::new(c.x + s * 0.36, c.y - s * 0.02);
            painter.line_segment([eaves_l, peak], stroke);
            painter.line_segment([peak, eaves_r], stroke);
            let body = Rect::from_min_max(
                Pos2::new(c.x - s * 0.25, c.y - s * 0.04),
                Pos2::new(c.x + s * 0.25, c.y + s * 0.34),
            );
            painter.rect_stroke(
                body,
                CornerRadius::same((s * 0.08).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        IconKind::Battery => {
            let body = Rect::from_center_size(
                Pos2::new(c.x - s * 0.04, c.y),
                Vec2::new(s * 0.68, s * 0.44),
            );
            painter.rect_stroke(
                body,
                CornerRadius::same((s * 0.10).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            let fill_w = (body.width() - stroke_w * 3.0).max(2.0) * 0.65;
            painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(body.left() + stroke_w * 1.4, body.top() + stroke_w * 1.4),
                    Vec2::new(fill_w, (body.height() - stroke_w * 2.8).max(1.5)),
                ),
                CornerRadius::same(1),
                color,
            );
            let tip = Rect::from_center_size(
                Pos2::new(body.right() + s * 0.07, c.y),
                Vec2::new(s * 0.09, s * 0.20),
            );
            painter.rect_filled(tip, CornerRadius::same(1), color);
        }
        IconKind::Controls => {
            for (dy, knob_x) in [(-0.22_f32, -0.12_f32), (0.0, 0.16), (0.22, -0.05)] {
                let y = c.y + dy * s;
                painter.line_segment(
                    [Pos2::new(c.x - s * 0.34, y), Pos2::new(c.x + s * 0.34, y)],
                    stroke,
                );
                painter.circle_filled(Pos2::new(c.x + knob_x * s, y), s * 0.10, color);
            }
        }
        IconKind::Screenshot => {
            let frame = Rect::from_center_size(c, Vec2::new(s * 0.68, s * 0.52));
            painter.rect_stroke(
                frame,
                CornerRadius::same((s * 0.12) as u8),
                stroke,
                egui::StrokeKind::Outside,
            );
            painter.circle_stroke(
                Pos2::new(frame.center().x, frame.center().y),
                s * 0.13,
                stroke,
            );
            painter.rect_filled(
                Rect::from_center_size(
                    Pos2::new(frame.left() + s * 0.16, frame.top() + s * 0.03),
                    Vec2::new(s * 0.14, s * 0.06),
                ),
                CornerRadius::same(1),
                color,
            );
        }
        IconKind::Volume | IconKind::Muted => {
            let back = Rect::from_min_max(
                Pos2::new(c.x - s * 0.34, c.y - s * 0.13),
                Pos2::new(c.x - s * 0.16, c.y + s * 0.13),
            );
            painter.rect_filled(back, CornerRadius::same(1), color);
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(c.x - s * 0.18, c.y - s * 0.13),
                    Pos2::new(c.x + s * 0.04, c.y - s * 0.32),
                    Pos2::new(c.x + s * 0.04, c.y + s * 0.32),
                    Pos2::new(c.x - s * 0.18, c.y + s * 0.13),
                ],
                color,
                Stroke::NONE,
            ));
            if kind == IconKind::Muted {
                let x0 = c.x + s * 0.15;
                let x1 = c.x + s * 0.39;
                let r = s * 0.13;
                painter.line_segment([Pos2::new(x0, c.y - r), Pos2::new(x1, c.y + r)], stroke);
                painter.line_segment([Pos2::new(x1, c.y - r), Pos2::new(x0, c.y + r)], stroke);
            } else {
                let origin = Pos2::new(c.x + s * 0.02, c.y);
                for (i, rad) in [s * 0.21, s * 0.34].iter().enumerate() {
                    let spread = if i == 0 { 0.56f32 } else { 0.64f32 };
                    let pts: Vec<Pos2> = (0..=6)
                        .map(|step| {
                            let a = -spread + (step as f32 / 6.0) * (spread * 2.0);
                            origin + Vec2::new(a.cos() * *rad, a.sin() * *rad)
                        })
                        .collect();
                    painter.add(egui::Shape::line(pts, stroke));
                }
            }
        }
        IconKind::Sun => {
            painter.circle_stroke(c, s * 0.20, stroke);
            for i in 0..8 {
                let a = i as f32 * PI * 0.25;
                let (sin_a, cos_a) = a.sin_cos();
                painter.line_segment(
                    [
                        Pos2::new(c.x + cos_a * s * 0.30, c.y + sin_a * s * 0.30),
                        Pos2::new(c.x + cos_a * s * 0.42, c.y + sin_a * s * 0.42),
                    ],
                    stroke,
                );
            }
        }
        IconKind::Wifi => {
            let dot = Pos2::new(c.x, c.y + s * 0.28);
            painter.circle_filled(dot, (s * 0.08).max(1.2), color);
            for rad in [s * 0.28, s * 0.50] {
                let pts: Vec<Pos2> = (-4..=4)
                    .map(|i| {
                        let a =
                            -FRAC_PI_2 + (i as f32 / 4.0) * (std::f32::consts::FRAC_PI_4 * 1.15);
                        dot + Vec2::new(a.cos() * rad, a.sin() * rad)
                    })
                    .collect();
                painter.add(egui::Shape::line(pts, stroke));
            }
        }
        IconKind::Bluetooth => {
            let top = Pos2::new(c.x, c.y - s * 0.38);
            let bot = Pos2::new(c.x, c.y + s * 0.38);
            painter.line_segment([top, bot], stroke);
            painter.line_segment([top, Pos2::new(c.x + s * 0.24, c.y - s * 0.16)], stroke);
            painter.line_segment(
                [
                    Pos2::new(c.x + s * 0.24, c.y - s * 0.16),
                    Pos2::new(c.x - s * 0.24, c.y + s * 0.14),
                ],
                stroke,
            );
            painter.line_segment([Pos2::new(c.x - s * 0.24, c.y + s * 0.14), bot], stroke);
        }
        IconKind::Moon => {
            let r_out = s * 0.37;
            let bite = Vec2::new(s * 0.14, -s * 0.10);
            let r_in = s * 0.30;
            let d = bite.length();
            let alpha = bite.y.atan2(bite.x);
            let cos_phi =
                ((r_out * r_out + d * d - r_in * r_in) / (2.0 * r_out * d)).clamp(-0.98, 0.98);
            let phi = cos_phi.acos();
            let a_start = alpha + phi;
            let a_end = alpha + std::f32::consts::TAU - phi;
            let steps = 18usize;
            let mut mesh = Mesh::default();
            let d2_r2 = d * d - r_in * r_in;
            for i in 0..=steps {
                let t = i as f32 / steps as f32;
                let a = a_start + (a_end - a_start) * t;
                let dir = Vec2::new(a.cos(), a.sin());
                let p_out = c + dir * r_out;
                let dot = dir.dot(bite);
                let disc = (dot * dot - d2_r2).max(0.0);
                let t_in = (dot + disc.sqrt()).clamp(0.0, r_out);
                let p_in = c + dir * t_in;
                mesh.vertices.push(Vertex {
                    pos: p_out,
                    uv: WHITE_UV,
                    color,
                });
                mesh.vertices.push(Vertex {
                    pos: p_in,
                    uv: WHITE_UV,
                    color,
                });
            }
            for i in 0..steps {
                let b = (i * 2) as u32;
                mesh.add_triangle(b, b + 1, b + 2);
                mesh.add_triangle(b + 1, b + 3, b + 2);
            }
            painter.add(Shape::mesh(mesh));
        }
        IconKind::Microphone => {
            let capsule = Rect::from_center_size(
                Pos2::new(c.x, c.y - s * 0.12),
                Vec2::new(s * 0.23, s * 0.40),
            );
            painter.rect_filled(
                capsule,
                CornerRadius::same((s * 0.12).ceil().max(2.0) as u8),
                color,
            );
            let cradle_c = Pos2::new(c.x, c.y - s * 0.04);
            let cradle_r = s * 0.23;
            let arc: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let a = 0.08 + (i as f32 / 10.0) * (PI - 0.16);
                    cradle_c + Vec2::new(a.cos() * cradle_r, a.sin() * cradle_r)
                })
                .collect();
            painter.add(Shape::line(arc, stroke));
            painter.line_segment(
                [
                    Pos2::new(c.x, cradle_c.y + cradle_r),
                    Pos2::new(c.x, c.y + s * 0.34),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.14, c.y + s * 0.34),
                    Pos2::new(c.x + s * 0.14, c.y + s * 0.34),
                ],
                stroke,
            );
        }
        IconKind::Crop => {
            let tl = Pos2::new(c.x - s * 0.26, c.y - s * 0.26);
            let tr = Pos2::new(c.x + s * 0.08, c.y - s * 0.26);
            let bl = Pos2::new(c.x - s * 0.26, c.y + s * 0.08);
            let br = Pos2::new(c.x + s * 0.26, c.y + s * 0.26);
            let ir = Pos2::new(c.x + s * 0.26, c.y - s * 0.08);
            let ib = Pos2::new(c.x - s * 0.08, c.y + s * 0.26);
            painter.line_segment([bl, tl], stroke);
            painter.line_segment([tl, tr], stroke);
            painter.line_segment([ir, br], stroke);
            painter.line_segment([br, ib], stroke);
        }
        IconKind::Monitor => {
            painter.rect_stroke(
                Rect::from_center_size(
                    Pos2::new(c.x, c.y - s * 0.06),
                    Vec2::new(s * 0.74, s * 0.50),
                ),
                CornerRadius::same((s * 0.08).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y + s * 0.19),
                    Pos2::new(c.x, c.y + s * 0.34),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.20, c.y + s * 0.34),
                    Pos2::new(c.x + s * 0.20, c.y + s * 0.34),
                ],
                stroke,
            );
        }
        IconKind::Record => {
            painter.circle_filled(c, s * 0.28, color);
        }
        IconKind::Stop => {
            painter.rect_filled(
                Rect::from_center_size(c, Vec2::splat(s * 0.48)),
                CornerRadius::same(2),
                color,
            );
        }
        IconKind::Dot => {
            painter.circle_filled(c, s * 0.36, color);
        }
        IconKind::ChevronLeft => {
            let tip = Pos2::new(c.x - s * 0.17, c.y);
            let top = Pos2::new(c.x + s * 0.15, c.y - s * 0.26);
            let bot = Pos2::new(c.x + s * 0.15, c.y + s * 0.26);
            painter.line_segment([top, tip], stroke);
            painter.line_segment([tip, bot], stroke);
        }
        IconKind::ChevronRight => {
            let tip = Pos2::new(c.x + s * 0.17, c.y);
            let top = Pos2::new(c.x - s * 0.15, c.y - s * 0.26);
            let bot = Pos2::new(c.x - s * 0.15, c.y + s * 0.26);
            painter.line_segment([top, tip], stroke);
            painter.line_segment([tip, bot], stroke);
        }
        IconKind::Close => {
            let r = s * 0.28;
            painter.line_segment(
                [Pos2::new(c.x - r, c.y - r), Pos2::new(c.x + r, c.y + r)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x + r, c.y - r), Pos2::new(c.x - r, c.y + r)],
                stroke,
            );
        }
        IconKind::Minimize => {
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.28, c.y + s * 0.08),
                    Pos2::new(c.x + s * 0.28, c.y + s * 0.08),
                ],
                stroke,
            );
        }
        IconKind::Maximize => {
            let box_rect = Rect::from_center_size(c, Vec2::splat(s * 0.54));
            painter.rect_stroke(
                box_rect,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        IconKind::Restore => {
            let front = Rect::from_center_size(
                Pos2::new(c.x - s * 0.07, c.y + s * 0.07),
                Vec2::splat(s * 0.44),
            );
            let back_r = front.translate(Vec2::new(s * 0.14, -s * 0.14));
            painter.line_segment([back_r.left_top(), back_r.right_top()], stroke);
            painter.line_segment([back_r.right_top(), back_r.right_bottom()], stroke);
            painter.rect_stroke(
                front,
                CornerRadius::same(1),
                stroke,
                egui::StrokeKind::Inside,
            );
        }
        IconKind::Settings => {
            let outer_r = s * 0.38;
            let inner_r = s * 0.17;
            let tooth_r = s * 0.46;
            painter.circle_stroke(c, outer_r * 0.78, stroke);
            painter.circle_filled(c, inner_r * 0.55, color);
            for i in 0..8 {
                let ang = (i as f32) * (PI * 0.25);
                let (sin_a, cos_a) = ang.sin_cos();
                let p0 = Pos2::new(c.x + outer_r * 0.78 * cos_a, c.y + outer_r * 0.78 * sin_a);
                let p1 = Pos2::new(c.x + tooth_r * cos_a, c.y + tooth_r * sin_a);
                painter.line_segment([p0, p1], Stroke::new(stroke_w * 1.15, color));
            }
        }
        IconKind::MusicNote => {
            let head = Pos2::new(c.x - s * 0.12, c.y + s * 0.22);
            let stem_top = Pos2::new(head.x + s * 0.14, c.y - s * 0.30);
            let stem_bot = Pos2::new(stem_top.x, head.y);
            painter.circle_filled(head, s * 0.16, color);
            painter.line_segment([stem_bot, stem_top], stroke);
            let flag_end = Pos2::new(stem_top.x + s * 0.22, stem_top.y + s * 0.14);
            painter.line_segment([stem_top, flag_end], Stroke::new(stroke_w * 1.15, color));
        }
        IconKind::TodoCheck => {
            let box_rect = Rect::from_center_size(c, Vec2::splat(s * 0.76));
            painter.rect_stroke(
                box_rect,
                CornerRadius::same((s * 0.18).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            let p1 = Pos2::new(c.x - s * 0.20, c.y + s * 0.02);
            let p2 = Pos2::new(c.x - s * 0.04, c.y + s * 0.18);
            let p3 = Pos2::new(c.x + s * 0.22, c.y - s * 0.16);
            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p2, p3], stroke);
        }
        IconKind::Calendar => {
            let box_rect = Rect::from_center_size(
                Pos2::new(c.x, c.y + s * 0.05),
                Vec2::new(s * 0.76, s * 0.68),
            );
            painter.rect_stroke(
                box_rect,
                CornerRadius::same((s * 0.14).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            let bar_y = box_rect.top() + s * 0.20;
            painter.line_segment(
                [
                    Pos2::new(box_rect.left(), bar_y),
                    Pos2::new(box_rect.right(), bar_y),
                ],
                stroke,
            );
            let pin_top = box_rect.top() - s * 0.10;
            let pin_bot = box_rect.top() + s * 0.05;
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.18, pin_top),
                    Pos2::new(c.x - s * 0.18, pin_bot),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(c.x + s * 0.18, pin_top),
                    Pos2::new(c.x + s * 0.18, pin_bot),
                ],
                stroke,
            );
        }
        IconKind::Timer => {
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.12, c.y - s * 0.42),
                    Pos2::new(c.x + s * 0.12, c.y - s * 0.42),
                ],
                stroke,
            );
            painter.circle_stroke(Pos2::new(c.x, c.y + s * 0.04), s * 0.33, stroke);
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y + s * 0.04),
                    Pos2::new(c.x + s * 0.16, c.y - s * 0.10),
                ],
                stroke,
            );
        }
        IconKind::Clock => {
            painter.circle_stroke(c, s * 0.36, stroke);
            painter.line_segment([c, Pos2::new(c.x, c.y - s * 0.20)], stroke);
            painter.line_segment([c, Pos2::new(c.x + s * 0.16, c.y + s * 0.04)], stroke);
        }
        IconKind::Sliders => {
            let lx = c.x - s * 0.34;
            let rx = c.x + s * 0.34;
            for (dy, knob_t) in [(-0.24_f32, 0.32_f32), (0.0, 0.70), (0.24, 0.44)] {
                let y = c.y + s * dy;
                painter.line_segment([Pos2::new(lx, y), Pos2::new(rx, y)], stroke);
                let kx = lx + (rx - lx) * knob_t;
                painter.circle_filled(Pos2::new(kx, y), (s * 0.10).max(1.8), color);
            }
        }
        IconKind::Bell => {
            let dome = Rect::from_center_size(
                Pos2::new(c.x, c.y - s * 0.04),
                Vec2::new(s * 0.56, s * 0.58),
            );
            painter.rect_stroke(
                dome,
                CornerRadius {
                    nw: (s * 0.26).round() as u8,
                    ne: (s * 0.26).round() as u8,
                    sw: 2,
                    se: 2,
                },
                stroke,
                egui::StrokeKind::Inside,
            );
            let brim_y = dome.bottom() + s * 0.03;
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.36, brim_y),
                    Pos2::new(c.x + s * 0.36, brim_y),
                ],
                stroke,
            );
            painter.circle_filled(
                Pos2::new(c.x, brim_y + s * 0.13),
                (s * 0.09).max(1.3),
                color,
            );
        }
        IconKind::Cpu => {
            let body = Rect::from_center_size(c, Vec2::splat(s * 0.52));
            painter.rect_stroke(
                body,
                CornerRadius::same((s * 0.10).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_filled(
                Rect::from_center_size(c, Vec2::splat(s * 0.20)),
                CornerRadius::same(1),
                color,
            );
            let p_len = s * 0.13;
            for delta in [-s * 0.12, s * 0.12] {
                painter.line_segment(
                    [
                        Pos2::new(c.x + delta, body.top()),
                        Pos2::new(c.x + delta, body.top() - p_len),
                    ],
                    stroke,
                );
                painter.line_segment(
                    [
                        Pos2::new(c.x + delta, body.bottom()),
                        Pos2::new(c.x + delta, body.bottom() + p_len),
                    ],
                    stroke,
                );
                painter.line_segment(
                    [
                        Pos2::new(body.left(), c.y + delta),
                        Pos2::new(body.left() - p_len, c.y + delta),
                    ],
                    stroke,
                );
                painter.line_segment(
                    [
                        Pos2::new(body.right(), c.y + delta),
                        Pos2::new(body.right() + p_len, c.y + delta),
                    ],
                    stroke,
                );
            }
        }
        IconKind::Gpu => {
            let board = Rect::from_center_size(c, Vec2::new(s * 0.78, s * 0.52));
            painter.rect_stroke(
                board,
                CornerRadius::same((s * 0.10).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.circle_stroke(
                Pos2::new(c.x - s * 0.16, c.y),
                s * 0.14,
                Stroke::new((stroke_w * 0.9).max(1.0), color),
            );
            painter.circle_stroke(
                Pos2::new(c.x + s * 0.16, c.y),
                s * 0.14,
                Stroke::new((stroke_w * 0.9).max(1.0), color),
            );
            painter.line_segment(
                [
                    Pos2::new(board.left() - s * 0.08, board.top()),
                    Pos2::new(board.left() - s * 0.08, board.bottom() + s * 0.12),
                ],
                stroke,
            );
        }
        IconKind::Thermometer => {
            let bulb = Pos2::new(c.x, c.y + s * 0.24);
            painter.circle_filled(bulb, s * 0.15, color);
            let stem = Rect::from_min_max(
                Pos2::new(c.x - s * 0.09, c.y - s * 0.36),
                Pos2::new(c.x + s * 0.09, bulb.y),
            );
            painter.rect_stroke(
                stem,
                CornerRadius::same((s * 0.09).round().max(1.0) as u8),
                Stroke::new((stroke_w * 0.9).max(1.0), color),
                egui::StrokeKind::Outside,
            );
            painter.line_segment(
                [Pos2::new(c.x, c.y - s * 0.14), bulb],
                Stroke::new((stroke_w * 0.9).max(1.0), color),
            );
        }
        IconKind::Memory => {
            let stick = Rect::from_center_size(c, Vec2::new(s * 0.78, s * 0.44));
            painter.rect_stroke(
                stick,
                CornerRadius::same((s * 0.08).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            for dx in [-s * 0.20, 0.0, s * 0.20] {
                painter.rect_filled(
                    Rect::from_center_size(
                        Pos2::new(c.x + dx, c.y - s * 0.02),
                        Vec2::new(s * 0.11, s * 0.20),
                    ),
                    CornerRadius::same(1),
                    color,
                );
                painter.line_segment(
                    [
                        Pos2::new(c.x + dx, stick.bottom()),
                        Pos2::new(c.x + dx, stick.bottom() + s * 0.12),
                    ],
                    stroke,
                );
            }
        }
        IconKind::Disk => {
            let drive = Rect::from_center_size(c, Vec2::new(s * 0.68, s * 0.72));
            painter.rect_stroke(
                drive,
                CornerRadius::same((s * 0.14).round() as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.circle_stroke(
                Pos2::new(c.x, c.y - s * 0.08),
                s * 0.16,
                Stroke::new((stroke_w * 0.85).max(1.0), color),
            );
            painter.circle_filled(
                Pos2::new(c.x + s * 0.16, drive.bottom() - s * 0.13),
                (s * 0.06).max(1.1),
                color,
            );
        }
        IconKind::ArrowUp => {
            let top = Pos2::new(c.x, c.y - s * 0.30);
            let bot = Pos2::new(c.x, c.y + s * 0.30);
            painter.line_segment([bot, top], stroke);
            painter.line_segment([top, Pos2::new(c.x - s * 0.20, c.y - s * 0.08)], stroke);
            painter.line_segment([top, Pos2::new(c.x + s * 0.20, c.y - s * 0.08)], stroke);
        }
        IconKind::ArrowDown => {
            let top = Pos2::new(c.x, c.y - s * 0.30);
            let bot = Pos2::new(c.x, c.y + s * 0.30);
            painter.line_segment([top, bot], stroke);
            painter.line_segment([bot, Pos2::new(c.x - s * 0.20, c.y + s * 0.08)], stroke);
            painter.line_segment([bot, Pos2::new(c.x + s * 0.20, c.y + s * 0.08)], stroke);
        }
        IconKind::Info => {
            painter.circle_stroke(c, s * 0.38, stroke);
            painter.circle_filled(Pos2::new(c.x, c.y - s * 0.16), (s * 0.06).max(1.1), color);
            painter.line_segment(
                [
                    Pos2::new(c.x, c.y - s * 0.02),
                    Pos2::new(c.x, c.y + s * 0.20),
                ],
                stroke,
            );
        }
        IconKind::Play => {
            let half_h = s * 0.34;
            let left = c.x - s * 0.22;
            let right = c.x + s * 0.30;
            let pts = vec![
                Pos2::new(left, c.y - half_h),
                Pos2::new(right, c.y),
                Pos2::new(left, c.y + half_h),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        IconKind::Pause => {
            let bar_w = (s * 0.18).max(2.0);
            let bar_h = s * 0.66;
            let gap = s * 0.13;
            let r = CornerRadius::same(1);
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(c.x - gap, c.y), Vec2::new(bar_w, bar_h)),
                r,
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(c.x + gap, c.y), Vec2::new(bar_w, bar_h)),
                r,
                color,
            );
        }
        IconKind::Previous => {
            let bar_w = (s * 0.13).max(1.8);
            let bar_h = s * 0.56;
            let bar_x = c.x - s * 0.26;
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(bar_x, c.y), Vec2::new(bar_w, bar_h)),
                CornerRadius::same(1),
                color,
            );
            let half_h = s * 0.28;
            let tip_x = bar_x + bar_w * 0.4;
            let base_x = c.x + s * 0.28;
            let pts = vec![
                Pos2::new(base_x, c.y - half_h),
                Pos2::new(tip_x, c.y),
                Pos2::new(base_x, c.y + half_h),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        IconKind::Next => {
            let bar_w = (s * 0.13).max(1.8);
            let bar_h = s * 0.56;
            let bar_x = c.x + s * 0.26;
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(bar_x, c.y), Vec2::new(bar_w, bar_h)),
                CornerRadius::same(1),
                color,
            );
            let half_h = s * 0.28;
            let base_x = c.x - s * 0.28;
            let tip_x = bar_x - bar_w * 0.4;
            let pts = vec![
                Pos2::new(base_x, c.y - half_h),
                Pos2::new(tip_x, c.y),
                Pos2::new(base_x, c.y + half_h),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        IconKind::Shuffle => {
            let lx = c.x - s * 0.32;
            let rx = c.x + s * 0.32;
            let ty = c.y - s * 0.20;
            let by = c.y + s * 0.20;
            painter.line_segment([Pos2::new(lx, by), Pos2::new(rx, ty)], stroke);
            painter.line_segment([Pos2::new(lx, ty), Pos2::new(rx, by)], stroke);
            let ah = s * 0.13;
            painter.line_segment(
                [Pos2::new(rx - ah, ty - ah * 0.2), Pos2::new(rx, ty)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(rx - ah * 0.2, ty + ah), Pos2::new(rx, ty)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(rx - ah * 0.2, by - ah), Pos2::new(rx, by)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(rx - ah, by + ah * 0.2), Pos2::new(rx, by)],
                stroke,
            );
        }
        IconKind::Repeat | IconKind::RepeatOne => {
            let lx = c.x - s * 0.32;
            let rx = c.x + s * 0.32;
            let ty = c.y - s * 0.20;
            let by = c.y + s * 0.20;
            painter.line_segment([Pos2::new(lx, ty), Pos2::new(rx, ty)], stroke);
            painter.line_segment([Pos2::new(lx, ty), Pos2::new(lx, c.y - s * 0.02)], stroke);
            painter.line_segment([Pos2::new(rx, by), Pos2::new(lx, by)], stroke);
            painter.line_segment([Pos2::new(rx, by), Pos2::new(rx, c.y + s * 0.02)], stroke);
            let ah = s * 0.13;
            painter.line_segment([Pos2::new(rx - ah, ty - ah), Pos2::new(rx, ty)], stroke);
            painter.line_segment([Pos2::new(rx - ah, ty + ah), Pos2::new(rx, ty)], stroke);
            painter.line_segment([Pos2::new(lx + ah, by - ah), Pos2::new(lx, by)], stroke);
            painter.line_segment([Pos2::new(lx + ah, by + ah), Pos2::new(lx, by)], stroke);
            if kind == IconKind::RepeatOne {
                painter.text(
                    c,
                    egui::Align2::CENTER_CENTER,
                    "1",
                    egui::FontId::proportional((s * 0.42).max(8.0)),
                    color,
                );
            }
        }
        IconKind::Headphones => {
            let band_c = Pos2::new(c.x, c.y + s * 0.04);
            let band_r = s * 0.32;
            let band: Vec<Pos2> = (0..=12)
                .map(|i| {
                    let a = PI + (i as f32 / 12.0) * PI;
                    band_c + Vec2::new(a.cos() * band_r, a.sin() * band_r)
                })
                .collect();
            painter.add(Shape::line(band, Stroke::new(stroke_w, color)));
            let cup_r = CornerRadius::same((s * 0.07).ceil().max(2.0) as u8);
            painter.rect_filled(
                Rect::from_center_size(
                    Pos2::new(c.x - s * 0.30, c.y + s * 0.15),
                    Vec2::new(s * 0.15, s * 0.28),
                ),
                cup_r,
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(
                    Pos2::new(c.x + s * 0.30, c.y + s * 0.15),
                    Vec2::new(s * 0.15, s * 0.28),
                ),
                cup_r,
                color,
            );
        }
        IconKind::Refresh => {
            let rad = s * 0.34;
            let pts: Vec<Pos2> = (0..=14)
                .map(|i| {
                    let a = -0.35 + (i as f32 / 14.0) * (std::f32::consts::TAU * 0.78);
                    c + Vec2::new(a.cos() * rad, a.sin() * rad)
                })
                .collect();
            let tip = *pts.last().unwrap_or(&c);
            painter.add(egui::Shape::line(pts, stroke));
            let arrow = vec![
                tip + Vec2::new(-s * 0.04, -s * 0.20),
                tip + Vec2::new(s * 0.18, s * 0.04),
                tip + Vec2::new(-s * 0.12, s * 0.14),
            ];
            painter.add(egui::Shape::convex_polygon(arrow, color, Stroke::NONE));
        }
        IconKind::Camera => {
            painter.rect_stroke(
                Rect::from_center_size(
                    Pos2::new(c.x, c.y + s * 0.04),
                    Vec2::new(s * 0.78, s * 0.52),
                ),
                CornerRadius::same((s * 0.10).round().max(2.0) as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            painter.rect_filled(
                Rect::from_center_size(
                    Pos2::new(c.x - s * 0.18, c.y - s * 0.24),
                    Vec2::new(s * 0.26, s * 0.12),
                ),
                CornerRadius::same(1),
                color,
            );
            painter.circle_stroke(c, s * 0.14, stroke);
        }
        IconKind::Spark => {
            let pts = vec![
                Pos2::new(c.x, c.y - s * 0.38),
                Pos2::new(c.x + s * 0.08, c.y - s * 0.08),
                Pos2::new(c.x + s * 0.38, c.y),
                Pos2::new(c.x + s * 0.08, c.y + s * 0.08),
                Pos2::new(c.x, c.y + s * 0.38),
                Pos2::new(c.x - s * 0.08, c.y + s * 0.08),
                Pos2::new(c.x - s * 0.38, c.y),
                Pos2::new(c.x - s * 0.08, c.y - s * 0.08),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        IconKind::Heart => {
            painter.circle_filled(Pos2::new(c.x - s * 0.14, c.y - s * 0.10), s * 0.18, color);
            painter.circle_filled(Pos2::new(c.x + s * 0.14, c.y - s * 0.10), s * 0.18, color);
            let pts = vec![
                Pos2::new(c.x - s * 0.30, c.y - s * 0.04),
                Pos2::new(c.x + s * 0.30, c.y - s * 0.04),
                Pos2::new(c.x, c.y + s * 0.36),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        IconKind::Star => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let r = if i % 2 == 0 { s * 0.38 } else { s * 0.17 };
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                pts.push(c + Vec2::new(a.cos() * r, a.sin() * r));
            }
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        IconKind::Bolt => {
            let pts = vec![
                Pos2::new(c.x + s * 0.06, c.y - s * 0.38),
                Pos2::new(c.x - s * 0.22, c.y + s * 0.04),
                Pos2::new(c.x - s * 0.02, c.y + s * 0.04),
                Pos2::new(c.x - s * 0.10, c.y + s * 0.38),
                Pos2::new(c.x + s * 0.24, c.y - s * 0.08),
                Pos2::new(c.x + s * 0.02, c.y - s * 0.08),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        IconKind::Flame => {
            let pts = vec![
                Pos2::new(c.x, c.y - s * 0.38),
                Pos2::new(c.x + s * 0.24, c.y - s * 0.02),
                Pos2::new(c.x + s * 0.16, c.y + s * 0.24),
                Pos2::new(c.x, c.y + s * 0.36),
                Pos2::new(c.x - s * 0.18, c.y + s * 0.20),
                Pos2::new(c.x - s * 0.22, c.y - s * 0.06),
                Pos2::new(c.x - s * 0.06, c.y - s * 0.18),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        IconKind::Leaf => {
            let pts = vec![
                Pos2::new(c.x - s * 0.30, c.y + s * 0.24),
                Pos2::new(c.x - s * 0.14, c.y - s * 0.20),
                Pos2::new(c.x + s * 0.20, c.y - s * 0.30),
                Pos2::new(c.x + s * 0.30, c.y + s * 0.08),
                Pos2::new(c.x, c.y + s * 0.30),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
            painter.line_segment(
                [
                    Pos2::new(c.x - s * 0.22, c.y + s * 0.18),
                    Pos2::new(c.x + s * 0.18, c.y - s * 0.22),
                ],
                Stroke::new(stroke_w * 0.8, Color32::WHITE),
            );
        }
        IconKind::Crown => {
            let pts = vec![
                Pos2::new(c.x - s * 0.34, c.y + s * 0.22),
                Pos2::new(c.x - s * 0.28, c.y - s * 0.20),
                Pos2::new(c.x - s * 0.10, c.y + s * 0.02),
                Pos2::new(c.x, c.y - s * 0.30),
                Pos2::new(c.x + s * 0.10, c.y + s * 0.02),
                Pos2::new(c.x + s * 0.28, c.y - s * 0.20),
                Pos2::new(c.x + s * 0.34, c.y + s * 0.22),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        IconKind::Gamepad => {
            let body = Rect::from_center_size(c, Vec2::new(s * 0.82, s * 0.50));
            painter.rect_stroke(
                body,
                CornerRadius::same((s * 0.22).round().max(3.0) as u8),
                stroke,
                egui::StrokeKind::Inside,
            );
            // Left D-pad cross.
            let dcx = c.x - s * 0.19;
            let dcy = c.y;
            let arm = s * 0.11;
            painter.line_segment(
                [Pos2::new(dcx - arm, dcy), Pos2::new(dcx + arm, dcy)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(dcx, dcy - arm), Pos2::new(dcx, dcy + arm)],
                stroke,
            );
            // Right face buttons.
            let dot_r = (s * 0.055).max(1.2);
            painter.circle_filled(Pos2::new(c.x + s * 0.15, c.y - s * 0.06), dot_r, color);
            painter.circle_filled(Pos2::new(c.x + s * 0.25, c.y + s * 0.05), dot_r, color);
        }
    }
}
