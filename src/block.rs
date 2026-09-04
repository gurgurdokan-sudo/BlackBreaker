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
            hp : 3 ,
       }
    }
pub fn from_stage1(game_width: f32) -> Vec<Self> {
    let mut blocks = Vec::new();

    let block_count = 20;
    let margin = 10.0;
    let gap = 5.0;

    let block_width =
        (game_width - margin * 2.0 - gap * (block_count - 1) as f32) / block_count as f32;

    for i in 0..block_count {
        if i== 0 {continue;}
        let x = margin + i as f32 * (block_width + gap);
        let y = 100.0;

        blocks.push(Self::new(
            x,
            y,
            block_width,
            20.0,
        ));
    }
    blocks
}
    pub fn draw(&self){
        let mut color = YELLOW;
        if self.hp == 0{return;
        }else if self.hp == 2{
            color = ORANGE;
        }else if self.hp == 1{
            color = RED;
        }
        draw_rectangle(self.posion.x, self.posion.y, self.posion.w, self.posion.h, color);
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
impl HasVelocity for Block {}
impl Hit for Block {
    fn hit(&mut self) {
        self.hp = self.hp.saturating_sub(1);
    }
}