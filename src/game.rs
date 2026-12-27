use macroquad::prelude::{ORANGE, RED, YELLOW};
use crate::ball::Ball;
use crate::block::Block;
use crate::effects::Effects;
use crate::game_area::GameArea;
use crate::paddle_bar::PaddleBar;

// 1ブロック = 100点（10個で1,000点）
pub const POINTS_PER_BLOCK: u32 = 100;
const SUBSTEPS: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EndReason {
    Clear,
    Drop,
    Timeout,
}

pub struct Game {
    gamearea: GameArea,
    ball: Ball,
    paddlebar: PaddleBar,
    blocks: Vec<Block>,
    pub effects: Effects,
    pub score: u32,
    pub broken_blocks: usize,
    pub elapsed_secs: f32,
}

impl Game {
    pub fn new(gamearea: GameArea, ball: Ball, paddlebar: PaddleBar) -> Self {
        let area_x = gamearea.rect.x;
        let game_width = gamearea.rect.w;
        Self {
            gamearea,
            ball,
            paddlebar,
            blocks: Block::from_stage1(area_x, game_width),
            effects: Effects::new(),
            score: 0,
            broken_blocks: 0,
            elapsed_secs: 0.0,
        }
    }

    pub fn total_blocks(&self) -> usize {
        self.blocks.len()
    }

    pub fn update(
        &mut self,
        dt: f32,
        push_key: f32,
        pointer_target_x: Option<f32>,
        time_limit_secs: f32,
    ) -> Option<EndReason> {
        self.effects.update(dt);
        if self.effects.hitstop > 0.0 {
            return None;
        }

        self.elapsed_secs += dt;

        // 制限時間（300秒）到達でゲームオーバー
        if self.elapsed_secs >= time_limit_secs {
            self.elapsed_secs = time_limit_secs;
            return Some(EndReason::Timeout);
        }

        // パドル移動：タッチ/マウス位置があれば優先、なければキー操作
        if let Some(target_x) = pointer_target_x {
            self.paddlebar.set_center_x(&self.gamearea, target_x);
        } else {
            self.paddlebar.update(&self.gamearea, push_key);
        }

        // サブステップ分割（ball.update() が dt なしのフレーム単位実装の場合は、
        // 速度を 1/SUBSTEPS にするか ball.rs 側に step(ratio) を用意してから有効化する）
        let mut dropped = false;
        for _ in 0..SUBSTEPS {
            self.ball.update();
            self.ball.check_hit_wall(&self.gamearea);
            self.ball.check_hit_paddle(&self.paddlebar);

            for block in &mut self.blocks {
                let before_hp = block.hp();
                self.ball.check_hit_block(&mut *block);
                if block.hp() < before_hp {
                    let color = match before_hp {
                        3 => YELLOW,
                        2 => ORANGE,
                        _ => RED,
                    };
                    self.effects.on_block_hit(block.center(), color, block.is_broken());
                    self.ball.boost_speed(1.04, 20.0); // 当たるたび4%加速、上限20.0
                }
            }

            if self.ball.is_dropped(&self.gamearea) {
                dropped = true;
                break;
            }
        }

        self.effects.push_trail(self.ball.pos());

        let broken_now = self.blocks.iter().filter(|b| b.is_broken()).count();
        if broken_now > self.broken_blocks {
            self.score += (broken_now - self.broken_blocks) as u32 * POINTS_PER_BLOCK;
            self.broken_blocks = broken_now;
        }

        // クリア判定（全ブロック破壊）
        if self.broken_blocks >= self.blocks.len() {
            return Some(EndReason::Clear);
        }

        // 1回落としたら終了
        if dropped {
            return Some(EndReason::Drop);
        }

        None
    }

    pub fn draw(&self) {
        self.gamearea.draw();
        self.effects.draw_trail(self.ball.radius()); // ボールの前（残像）
        self.ball.draw();
        self.paddlebar.draw();
        for block in self.blocks.iter() {
            block.draw();
        }
        self.effects.draw_foreground(); // 一番手前（火花・衝撃波・+100）
    }
}
