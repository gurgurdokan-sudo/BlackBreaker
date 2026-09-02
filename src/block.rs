use macroquad::prelude::*;

use crate::collider::{HasCollider, HasVelocity, Hit};

pub struct Block{
    posion:Rect,
    hp:u8,
}

impl Block {
    fn new(x:f32,y:f32,w:f32,h:f32) ->Self{
        Self{
            posion:Rect::new(x, y, w, h ),
            hp : 1 ,
       }
    }
    pub fn from_stage1() -> Vec<Self>{
        //まとめてnew
        let mut blocks = Vec::new();

        for i in 0..30 {
            let x = 50.0 + i as f32 * 30.0;
            let y = 100.0;

            blocks.push(Self::new(x, y, 25.0, 20.0));
        }

        blocks
    }
    pub fn draw(&self){
        if self.hp != 0{
            draw_rectangle(self.posion.x, self.posion.y, self.posion.w, self.posion.h, YELLOW);
        }
    }
}

impl HasCollider for Block {
    fn collider(&self)->Rect {
        if self.hp != 0{
            self.posion
        }else{
            Rect::new(-1.0, -1.0, 0.0, 0.0)
        }
    }
}
impl HasVelocity for Block {
    fn velocity_reflection(&self) -> Vec2 {
        vec2(0.0, 3.0)
    }
}
impl Hit for Block {
    fn hit(&mut self) {
        self.hp = self.hp.saturating_sub(1);
    }
}