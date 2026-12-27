use macroquad::prelude::*;
use crate::collider::{HasCollider, HasVelocity, Hit};
use crate::game_area::GameArea;

pub struct Ball {
    pos: Vec2,
    velocity: Vec2,
    radius: f32,
}

impl Ball {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            pos: vec2(x, y),
            velocity: vec2(0.1, 3.0),
            radius: 10.0,
        }
    }

    pub fn update(&mut self) {
        self.pos += self.velocity;
    }

    pub fn draw(&self) {
        draw_circle(self.pos.x, self.pos.y, self.radius, RED);
    }

    /// ボールがGameArea下端より下へ落ちたら true（1回落としたら終了）
    pub fn is_dropped(&self, gamearea: &GameArea) -> bool {
        self.pos.y - self.radius > gamearea.rect.y + gamearea.rect.h
    }

    pub fn pos(&self) -> Vec2 {
        self.pos
    }

    pub fn radius(&self) -> f32 {
        self.radius
    }
    
    pub fn boost_speed(&mut self, factor: f32, max_speed: f32) {
        self.velocity *= factor;
        let speed = self.velocity.length();
        if speed > max_speed {
            self.velocity = self.velocity.normalize() * max_speed;
        }
    }

    pub fn check_hit_wall(&mut self, gamearea: &GameArea) {
        let ball = self.collider();

        if ball.left() <= gamearea.rect.left() {
            self.pos.x = gamearea.rect.left() + self.radius;
            self.velocity.x = self.velocity.x.abs();
        }
        if ball.right() >= gamearea.rect.right() {
            self.pos.x = gamearea.rect.right() - self.radius;
            self.velocity.x = -self.velocity.x.abs();
        }
        if ball.top() <= gamearea.rect.top() {
            self.pos.y = gamearea.rect.top() + self.radius;
            self.velocity.y = self.velocity.y.abs();
        }
        if ball.bottom() >= gamearea.rect.bottom() {
            // GameOver処理へ
        }
    }

    /// ブロックとの衝突判定・反射
    pub fn check_hit_block<T: HasCollider + Hit>(&mut self, block: &mut T) {
        let rect = block.collider();
        let Some(normal) = self.resolve_collision(rect) else {
            return;
        };

        block.hit();

        // ブロックに向かって進んでいる成分があるときだけ反対方向に反射
        let dot = self.velocity.dot(normal);
        if dot < 0.0 {
            self.velocity -= 2.0 * dot * normal;
        }
    }

    /// パドルとの衝突判定・反射
    pub fn check_hit_paddle<T: HasCollider + HasVelocity>(&mut self, paddle: &T) {
        let rect = paddle.collider();
        let Some(normal) = self.resolve_collision(rect) else {
            return;
        };

        // パドルの上面に当たったら、当たった位置＋パドル速度で反射角を決める
        if normal.y < -0.5 {
            let center_x = rect.x + rect.w * 0.5;
            let half_w = (rect.w * 0.5).max(1.0);
            let hit_offset = ((self.pos.x - center_x) / half_w).clamp(-1.0, 1.0);

            let speed = self.velocity.length();
            let max_angle = std::f32::consts::FRAC_PI_3; // 最大60度
            let angle = hit_offset * max_angle;

            self.velocity = vec2(
                speed * angle.sin() + paddle.velocity() * 0.2,
                -(speed * angle.cos()),
            )
            .normalize_or_zero()
                * speed;
        } else {
            // パドルの側面などに当たった場合は通常の法線反射
            let dot = self.velocity.dot(normal);
            if dot < 0.0 {
                self.velocity -= 2.0 * dot * normal;
            }
        }
    }

    /// 円(Ball)と矩形(Rect)の当たり判定を行い、当たっていれば位置を押し戻して法線を返す
    fn resolve_collision(&mut self, rect: Rect) -> Option<Vec2> {
        let closest = vec2(
            self.pos.x.clamp(rect.left(), rect.right()),
            self.pos.y.clamp(rect.top(), rect.bottom()),
        );
        let diff = self.pos - closest;
        let dist_sq = diff.length_squared();

        if dist_sq >= self.radius * self.radius {
            return None;
        }

        // 円の中心が矩形の外側にある
        if dist_sq > 0.0 {
            let dist = dist_sq.sqrt();
            let normal = diff / dist;
            self.pos = closest + normal * self.radius;
            return Some(normal);
        }

        // パドルが高速で動くなどして円の中心まで矩形内に入った場合
        let left = self.pos.x - rect.left();
        let right = rect.right() - self.pos.x;
        let top = self.pos.y - rect.top();
        let bottom = rect.bottom() - self.pos.y;

        let normal = if left.min(right) < top.min(bottom) {
            if left < right {
                self.pos.x = rect.left() - self.radius;
                vec2(-1.0, 0.0)
            } else {
                self.pos.x = rect.right() + self.radius;
                vec2(1.0, 0.0)
            }
        } else if top < bottom {
            self.pos.y = rect.top() - self.radius;
            vec2(0.0, -1.0)
        } else {
            self.pos.y = rect.bottom() + self.radius;
            vec2(0.0, 1.0)
        };

        Some(normal)
    }
}

impl HasCollider for Ball {
    fn collider(&self) -> Rect {
        Rect::new(
            self.pos.x - self.radius,
            self.pos.y - self.radius,
            self.radius * 2.0,
            self.radius * 2.0,
        )
    }
}

impl HasVelocity for Ball {
    fn velocity(&self) -> f32 {
        self.velocity.x
    }
}