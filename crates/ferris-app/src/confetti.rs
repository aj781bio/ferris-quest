//! Celebratory particle confetti overlay for lesson completions & level ups.

use egui::{Color32, Pos2, Rect, Vec2};

#[derive(Debug, Clone)]
struct Particle {
    pos: Pos2,
    vel: Vec2,
    size: Vec2,
    color: Color32,
    life: f32,
    max_life: f32,
    rot_phase: f32,
}

#[derive(Default)]
pub struct ConfettiSystem {
    particles: Vec<Particle>,
    seed: u64,
}

impl ConfettiSystem {
    fn next_f32(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.seed >> 33) as f32) / (u32::MAX as f32 / 2.0)
    }

    pub fn burst(&mut self, rect: Rect, count: usize) {
        let colors = [
            Color32::from_rgb(240, 108, 28),
            Color32::from_rgb(52, 148, 235),
            Color32::from_rgb(245, 166, 42),
            Color32::from_rgb(96, 184, 255),
            Color32::from_rgb(46, 174, 134),
            Color32::from_rgb(138, 92, 232),
        ];
        let origin = Pos2::new(rect.center().x, rect.top() + rect.height() * 0.28);
        for _ in 0..count {
            let angle = (self.next_f32() - 0.5) * 2.6 - std::f32::consts::FRAC_PI_2;
            let speed = 180.0 + self.next_f32() * 340.0;
            let color = colors[(self.next_f32() * colors.len() as f32) as usize % colors.len()];
            let w = 6.0 + self.next_f32() * 7.0;
            let h = 4.0 + self.next_f32() * 5.0;
            let x_jitter = (self.next_f32() - 0.5) * 160.0;
            let max_life = 1.4 + self.next_f32() * 1.4;
            let rot_phase = self.next_f32() * 6.28;
            self.particles.push(Particle {
                pos: Pos2::new(origin.x + x_jitter, origin.y),
                vel: Vec2::new(angle.cos() * speed, angle.sin() * speed - 60.0),
                size: Vec2::new(w, h),
                color,
                life: 0.0,
                max_life,
                rot_phase,
            });
        }
    }

    pub fn update_and_paint(&mut self, ctx: &egui::Context, dt: f32) {
        if self.particles.is_empty() {
            return;
        }
        let dt = dt.min(0.05);
        let painter = ctx.layer_painter(egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::unique("confetti_layer"),
        ));
        self.particles.retain_mut(|pt| {
            pt.life += dt;
            if pt.life >= pt.max_life {
                return false;
            }
            pt.vel.y += 480.0 * dt;
            pt.vel.x *= 0.985;
            pt.pos += pt.vel * dt;
            let alpha = ((1.0 - pt.life / pt.max_life) * 255.0).clamp(0.0, 255.0) as u8;
            let c = Color32::from_rgba_unmultiplied(pt.color.r(), pt.color.g(), pt.color.b(), alpha);
            let spin = ((pt.life * 8.0 + pt.rot_phase).sin()).abs().max(0.2);
            let r = Rect::from_center_size(pt.pos, Vec2::new(pt.size.x, pt.size.y * spin));
            painter.rect_filled(r, egui::CornerRadius::same(2), c);
            true
        });
        if !self.particles.is_empty() {
            ctx.request_repaint();
        }
    }
}
