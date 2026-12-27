use macroquad::prelude::*;
use crate::block::{Block};
use crate::game_area::GameArea;
use crate::paddle_bar::PaddleBar;
use crate::ball::Ball;

pub struct Game{
    gamearea:GameArea,
    ball:Ball,
    paddlebar:PaddleBar,
    blocks:Vec<Block>
}
impl Game {
    pub fn new(gamearea:GameArea,ball:Ball,paddlebar:PaddleBar) -> Self{
        let game_width = gamearea.rect.w;
        Self { gamearea:gamearea, ball:ball, paddlebar:paddlebar,blocks: Block::from_stage1(game_width) }
    }
    pub fn update(&mut self,push_key:f32){
        self.ball.update();

        self.ball.check_hit_wall(&self.gamearea);
        self.ball.check_hit_paddle(&self.paddlebar);
        for block in &mut self.blocks{
            self.ball.check_hit_block(&mut *block);
        }

        self.paddlebar.update(&self.gamearea,push_key);
    }
    pub fn draw(&self){
        self.gamearea.draw();
        self.ball.draw();
        self.paddlebar.draw();
        for block in self.blocks.iter(){
            block.draw();
        }
    }
}