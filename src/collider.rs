use macroquad::prelude::*;

#[warn(non_camel_case_types)]
pub trait HasCollider {
    fn collider(&self)->Rect;
}

pub trait HasVelocity {
    fn velocity(&self) ->f32 {
        0.0 //デフォルトの挙動
    }
    fn velocity_reflection(&self) -> Vec2;
}

pub trait Hit {
    fn hit(&mut self){}
}