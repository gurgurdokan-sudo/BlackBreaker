use macroquad::prelude::*;
use std::collections::VecDeque;

struct Particle {
    pos: Vec2,
    vel: Vec2,
    size: f32,
    life: f32,
    max_life: f32,
    color: Color,
}

struct Ring {
    pos: Vec2,
    radius: f32,
    max_radius: f32,
    life: f32,
    max_life: f32,
    color: Color,
}

struct ScorePop {
    pos: Vec2,
    text: String,
    life: f32,
    max_life: f32,
}

pub struct Effects {
    trail: VecDeque<Vec2>,
    particles: Vec<Particle>,
    rings: Vec<Ring>,
    pops: Vec<ScorePop>,
    shake_time: f32,
    shake_power: f32,
    pub hitstop: f32,
}

impl Effects {
    pub fn new() -> Self {
        Self {
            trail: VecDeque::with_capacity(12),
            particles: Vec::new(),
            rings: Vec::new(),
            pops: Vec::new(),
            shake_time: 0.0,
            shake_power: 0.0,
            hitstop: 0.0,
        }
    }

    /// 毎フレームのボール座標を残像として記録
    pub fn push_trail(&mut self, ball_pos: Vec2) {
        self.trail.push_back(ball_pos);
        if self.trail.len() > 10 {
            self.trail.pop_front();
        }
    }

    /// ブロック被弾・破壊時の演出（broke = true なら派手め）
    pub fn on_block_hit(&mut self, center: Vec2, color: Color, broke: bool) {
        let count = if broke { 12 } else { 5 };
        for i in 0..count {
            let angle = (i as f32 / count as f32) * std::f32::consts::TAU
                + rand::gen_range(-0.25, 0.25);
            let speed = if broke {
                rand::gen_range(90.0, 220.0)
            } else {
                rand::gen_range(50.0, 120.0)
            };
            self.particles.push(Particle {
                pos: center,
                vel: vec2(angle.cos() * speed, angle.sin() * speed),
                size: if broke { rand::gen_range(3.0, 6.0) } else { 3.0 },
                life: if broke { 0.45 } else { 0.25 },
                max_life: if broke { 0.45 } else { 0.25 },
                color,
            });
        }

        // 衝撃波リング
        self.rings.push(Ring {
            pos: center,
            radius: 6.0,
            max_radius: if broke { 38.0 } else { 22.0 },
            life: if broke { 0.24 } else { 0.16 },
            max_life: if broke { 0.24 } else { 0.16 },
            color,
        });

        // 画面シェイク & 破壊時のみ一瞬ヒットストップ（約0.03秒）
        if broke {
            self.shake_time = 0.12;
            self.shake_power = 4.5;
            self.hitstop = 0.03;
            self.pops.push(ScorePop {
                pos: center,
                text: "+100".to_string(),
                life: 0.55,
                max_life: 0.55,
            });
        } else {
            self.shake_time = 0.06;
            self.shake_power = 2.0;
        }
    }

    pub fn update(&mut self, dt: f32) {
        if self.hitstop > 0.0 {
            self.hitstop = (self.hitstop - dt).max(0.0);
        }
        if self.shake_time > 0.0 {
            self.shake_time = (self.shake_time - dt).max(0.0);
        }

        for p in &mut self.particles {
            p.life -= dt;
            p.pos += p.vel * dt;
            p.vel.y += 220.0 * dt; // 軽い重力
        }
        self.particles.retain(|p| p.life > 0.0);

        for r in &mut self.rings {
            r.life -= dt;
            let t = 1.0 - (r.life / r.max_life).clamp(0.0, 1.0);
            let ease = 1.0 - (1.0 - t).powi(3);
            r.radius = 6.0 + (r.max_radius - 6.0) * ease;
        }
        self.rings.retain(|r| r.life > 0.0);

        for pop in &mut self.pops {
            pop.life -= dt;
            pop.pos.y -= 38.0 * dt;
        }
        self.pops.retain(|pop| pop.life > 0.0);
    }

    /// main.rs の cam.target に足すシェイク量
    pub fn shake_offset(&self) -> Vec2 {
        if self.shake_time <= 0.0 {
            return Vec2::ZERO;
        }
        vec2(
            rand::gen_range(-self.shake_power, self.shake_power),
            rand::gen_range(-self.shake_power, self.shake_power),
        )
    }

    /// ボール本体より前に描画する残像トレイル
    pub fn draw_trail(&self, ball_radius: f32) {
        let len = self.trail.len().max(1) as f32;
        for (i, pos) in self.trail.iter().enumerate() {
            let frac = (i + 1) as f32 / len;
            let r = ball_radius * (0.35 + frac * 0.55);
            let color = Color::new(1.0, 0.72, 0.25, frac * 0.35);
            draw_circle(pos.x, pos.y, r, color);
        }
    }

    /// ブロックやボールの後に描画する火花・衝撃波・+100
    pub fn draw_foreground(&self) {
        for r in &self.rings {
            let alpha = (r.life / r.max_life).clamp(0.0, 1.0);
            let c = Color::new(r.color.r, r.color.g, r.color.b, alpha * 0.9);
            draw_circle_lines(r.pos.x, r.pos.y, r.radius, 1.5 + alpha * 1.5, c);
        }

        for p in &self.particles {
            let alpha = (p.life / p.max_life).clamp(0.0, 1.0);
            let c = Color::new(p.color.r, p.color.g, p.color.b, alpha);
            draw_rectangle(p.pos.x - p.size * 0.5, p.pos.y - p.size * 0.5, p.size, p.size, c);
        }

        for pop in &self.pops {
            let alpha = (pop.life / pop.max_life).clamp(0.0, 1.0);
            let c = Color::new(1.0, 0.85, 0.35, alpha);
            draw_text(&pop.text, pop.pos.x - 18.0, pop.pos.y, 18.0, c);
        }
    }
}
