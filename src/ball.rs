use macroquad::prelude::*;
use crate::collider::{HasCollider, HasVelocity};
use crate::game_area::GameArea;
use crate::paddle_bar::PaddleBar;

pub struct Ball {
    x: f32,
    y: f32,
    radius:f32,
    vx: f32,
    vy: f32,
}
impl Ball {
     pub fn new(x: f32, y: f32) -> Self {
        Self {
            x: x,
            y: y,
            radius:30.0,
            vx: 0.3,
            vy: 3.0,
        }
    }
    pub fn update(&mut self) {
        self.x += self.vx;
        self.y += self.vy;
    }
    pub fn draw(&self) {
        // println!("x={} y={}",self.x,self.y);
        draw_circle(self.x, self.y, self.radius, RED);
    }
    pub fn check_hit<T:HasCollider + HasVelocity>(&mut self, other :&T){
        let ball_rect = self.collider();
        let other_rect = other.collider();

        if ball_rect.overlaps(&other_rect){
            self.vy= -self.vy; //跳ね返す
            self.vx += other.velocity() * 0.5;
        }
    }
    pub fn check_hit_wall(&mut self,gamearea:&GameArea){
        let ball = self.collider();

        if ball.left() <=gamearea.rect.left(){
            self.x = gamearea.rect.left() + self.radius;
            self.vx = self.vx.abs();
        }
        if ball.right() >=gamearea.rect.right(){
            self.x = gamearea.rect.right() - self.radius;
            self.vx = -self.vx.abs();
        }
        if ball.top() <=gamearea.rect.top(){
            self.y = gamearea.rect.top() + self.radius;
            self.vy = self.vy.abs();
        }
        if ball.bottom() >=gamearea.rect.bottom(){
            //GameOver処理へ
        }
    }
}
impl HasCollider for Ball {
    fn collider(&self)->Rect {
        Rect::new(self.x - self.radius , self.y - self.radius , self.radius * 2.0 , self.radius * 2.0)
    }
}