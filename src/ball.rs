use macroquad::prelude::*;
use crate::collider::{HasCollider, HasVelocity, Hit};
use crate::game_area::GameArea;

pub struct Ball {
    pos:Vec2,
    velocity:Vec2,
    radius:f32
}
impl Ball {
     pub fn new(x: f32, y: f32) -> Self {
        Self {
            pos:vec2(x, y),
            velocity:vec2(0.1, 3.0),
            radius:30.0,
        }
    }
    pub fn update(&mut self) {
        self.pos += self.velocity;
    }
    pub fn draw(&self) {
        // println!("x={} y={}",self.x,self.y);
        draw_circle(self.pos.x, self.pos.y, self.radius, RED);
    }
    pub fn check_hit<T:HasCollider + HasVelocity + Hit>(&mut self, other :&mut T){
        let ball_rect = self.collider();
        let other_rect = other.collider();

        if ball_rect.overlaps(&other_rect){
            other.hit();
            let next_other_rect = other.collider();
            if !ball_rect.overlaps(&next_other_rect){return;} //次のフレームも当たり判定があるなら
            self.velocity.y = -self.velocity.y;
            self.velocity.x = other.velocity()*0.5;
        }
    }
    pub fn check_hit_wall(&mut self,gamearea:&GameArea){
        let ball = self.collider();

        if ball.left() <=gamearea.rect.left(){
            self.pos.x = gamearea.rect.left() + self.radius;
            self.velocity.x = self.velocity.x.abs();
        }
        if ball.right() >=gamearea.rect.right(){
            self.pos.x = gamearea.rect.right() - self.radius;
            self.velocity.x = -self.velocity.x.abs();
        }
        if ball.top() <=gamearea.rect.top(){
            self.pos.y = gamearea.rect.top() + self.radius;
            self.velocity.y = self.velocity.y.abs();
        }
        if ball.bottom() >=gamearea.rect.bottom(){
            //GameOver処理へ
        }
    }
}
impl HasCollider for Ball {
    fn collider(&self)->Rect {
        Rect::new(self.pos.x - self.radius , self.pos.y - self.radius , self.radius * 2.0 , self.radius * 2.0)
    }
}
impl HasVelocity for Ball {
    fn velocity(&self) ->f32 {
        self.velocity.x
    }
}