use macroquad::prelude::*;

use crate::collider::{HasCollider, HasVelocity, Hit};

pub struct Block{
    posion:Rect,
    hp:u8,
}

impl Block {
    fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            posion: Rect::new(x, y, w, h),
            hp: 3,
        }
    }

    pub fn is_broken(&self) -> bool {
        self.hp == 0
    }

    pub fn hp(&self) -> u8 {
        self.hp
    }

    pub fn center(&self) -> Vec2 {
        self.posion.center()
    }

    pub fn from_stage1(area_x: f32, game_width: f32) -> Vec<Self> {
        let mut blocks = Vec::new();
        let rows = 3;
        let cols = 6;
        let side_margin = 16.0;
        let start_y = 92.0;
        let gap_x = 8.0;
        let gap_y = 10.0;
        let block_h = 26.0;

        let block_w =
            (game_width - side_margin * 2.0 - gap_x * (cols - 1) as f32) / cols as f32;
        let start_x = area_x + side_margin;

        for row in 0..rows {
            let y = start_y + row as f32 * (block_h + gap_y);
            for col in 0..cols {
                let x = start_x + col as f32 * (block_w + gap_x);
                blocks.push(Self::new(x, y, block_w, block_h));
            }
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