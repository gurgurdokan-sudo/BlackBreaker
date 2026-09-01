use macroquad::prelude::*;

use crate::collider::HasCollider;

pub struct GameArea{
    pub rect:Rect,
    color: Color,
}
impl GameArea {
    pub fn new(x:f32, y:f32, w:f32, h:f32)->Self{
        Self{
            rect:Rect::new(x, y, w, h),
            color: DARKGRAY,
        }
    }
    pub fn draw(&self) {
        draw_rectangle( self.rect.x, self.rect.y, self.rect.w, self.rect.h, self.color,);
    }
}
impl HasCollider for GameArea {
    fn collider(&self)->Rect {
        self.rect
    }
}