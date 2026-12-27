use crate::collider::{HasCollider, HasVelocity, Hit};
use crate::game_area::GameArea;
use macroquad::prelude::*;
pub struct PaddleBar {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    paddle_speed_x: f32,
}
impl PaddleBar {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        let paddle_speed_x = 0.0;
        Self {
            x,
            y,
            width,
            height,
            paddle_speed_x: paddle_speed_x,
        }
    }
    pub fn set_center_x(&mut self, gamearea: &GameArea, target_x: f32) {
        let min_x = gamearea.rect.x;
        let max_x = gamearea.rect.x + gamearea.rect.w - self.width;
        self.x = (target_x - self.width * 0.5).clamp(min_x, max_x);
    }

    pub fn update(&mut self, gamearea: &GameArea, push_key: f32) {
        if gamearea.rect.left() <= self.x && gamearea.rect.right() >= self.collider().right() {
            self.x += push_key;
            self.paddle_speed_x = push_key;
        } else if gamearea.rect.left() >= self.x {
            self.x += 1.0
        } else if gamearea.rect.right() <= self.collider().right() {
            self.x -= 1.0
        }
    }
    pub fn draw(&self) {
        draw_rectangle(self.x, self.y, self.width, self.height, BLUE);
    }
}
impl HasCollider for PaddleBar {
    fn collider(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }
}
impl HasVelocity for PaddleBar {
    fn velocity(&self) -> f32 {
        self.paddle_speed_x
    }
}
impl Hit for PaddleBar {}
