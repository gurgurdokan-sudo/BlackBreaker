use macroquad::prelude::*;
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
struct Ball {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
}
impl Ball {
    fn new(x: f32, y: f32) -> Self {
        Self {
            x: x,
            y: y,
            vx: 0.0,
            vy: 1.0,
        }
    }
    fn update(&mut self) {
        self.x += self.vx;
        self.y += self.vy;
    }
    fn draw(&self) {
        // println!("x={} y={}",self.x,self.y);
        draw_circle(self.x, self.y, 15.0, RED);
    }
    fn check_hit(&mut self,paddlebar:&PaddleBar){
        let radius = 15.0;
        let ball_bottom = self.y + radius;
        let paddle_top = paddlebar.y;
        let is_vertiocal = ball_bottom >=paddle_top && self.y<=paddle_top;

        let paddle_rigth = paddlebar.x + paddlebar.width;
        let is_horizontal = ball_bottom >= paddlebar.x && self.x <= paddle_rigth;
        // println!("パドル{}の時ボール{}",paddle_top,ball_bottom);
        if is_vertiocal && is_horizontal{
            self.vy= -self.vy; //跳ね返す
        }
    }
}
struct PaddleBar {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}
impl PaddleBar {
    fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height, }
    }
    fn update(&mut self, push_key_x:f32) {
        self.x += push_key_x ;
    }
    fn draw(&self) {
        draw_rectangle(self.x, self.y, self.width, self.height, BLUE);
    }
}
#[macroquad::main("Block Breaker")]
async fn main() {
    //初期値
    let screen: Screen = Screen::new();
    let mut ball: Ball = Ball::new(screen.width / 2.0, screen.height / 2.0);
    let mut paddle_bar:PaddleBar = PaddleBar::new(300.0,450.0,120.0,20.0);

    loop {
        clear_background(LIGHTGRAY);

        ball.update();
        ball.draw();

        let mut push_key_x: f32 = 0.0;
        if is_key_down(KeyCode::Left) {
            push_key_x = -3.0;
        } else if is_key_down(KeyCode::Right) {
            push_key_x = 3.0;
        }
        paddle_bar.update(push_key_x);
        paddle_bar.draw();
        let pb =&paddle_bar;
        ball.check_hit(pb);
        next_frame().await;
    }
}