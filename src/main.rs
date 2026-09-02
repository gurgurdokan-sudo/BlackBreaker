use macroquad::prelude::*;

mod game;
use game::Game;
mod game_area;
use game_area::GameArea;
mod paddle_bar;
use paddle_bar::PaddleBar;
mod ball;
use ball::Ball;
mod block;


mod collider;

struct Screen {
    width: f32,
    height: f32,
}
impl Screen {
    fn new() -> Self {
        Self {
            width: screen_width(),
            height: screen_height(),
        }
    }
}

#[macroquad::main("Block Breaker")]
async fn main() {
    //初期値
    let screen: Screen = Screen::new();
    let ball: Ball = Ball::new(screen.width / 2.0, screen.height / 2.0);
    
    let paddle_width = 120.0;
    let paddle_height = 20.0;
    let paddle_x = (screen.width - paddle_width) / 2.0;
    let paddle_y = screen.height - 50.0;

    let paddle_bar =PaddleBar::new(paddle_x, paddle_y, paddle_width, paddle_height);
    let gaemarea = GameArea::new( 20.0, 20.0, screen_width() - 40.0, screen_height() - 40.0);
    
    let mut game = Game::new(gaemarea,ball,paddle_bar);

    loop {
        clear_background(LIGHTGRAY);
        let mut push_key: f32 = 0.0;

        if is_key_down(KeyCode::Left) {
            push_key = -3.0;
        } else if is_key_down(KeyCode::Right) {
            push_key = 3.0;
        }

        game.update(push_key);
        game.draw();
        next_frame().await;
    }
}