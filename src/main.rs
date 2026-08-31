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
struct Game{
    gamearea:GameArea,
    ball:Ball,
    paddlebar:PaddleBar
}
impl Game {
    fn new(gamearea:GameArea,ball:Ball,paddlebar:PaddleBar) -> Self{
        Self { gamearea, ball:ball, paddlebar:paddlebar }        
    }
    fn update(&mut self,push_key:f32){
        self.ball.update();

        self.ball.check_hit_wall(&self.gamearea);
        self.ball.check_hit(&self.paddlebar,&self.gamearea);

        self.paddlebar.update(&self.gamearea,push_key);
        
    }
    fn draw(&self){
        self.gamearea.draw();
        self.ball.draw();
        self.paddlebar.draw();
    }
}
struct GameArea{
    rect:Rect,
    color: Color,
}
impl GameArea  {
    fn new(x:f32, y:f32, w:f32, h:f32)->Self{
        Self{
            rect:Rect::new(x, y, w, h),
            color: DARKGRAY,
        }
    }
    fn draw(&self) {
        draw_rectangle( self.rect.x, self.rect.y, self.rect.w, self.rect.h, self.color,);
    }
}
struct Ball {
    x: f32,
    y: f32,
    radius:f32,
    vx: f32,
    vy: f32,
}
impl Ball {
    fn new(x: f32, y: f32) -> Self {
        Self {
            x: x,
            y: y,
            radius:30.0,
            vx: 0.3,
            vy: 3.0,
        }
    }
    fn collider(&self) -> Rect{
        Rect::new(self.x - self.radius , self.y - self.radius , self.radius * 2.0 , self.radius * 2.0)
    }
    fn update(&mut self) {
        self.x += self.vx;
        self.y += self.vy;
    }
    fn draw(&self) {
        // println!("x={} y={}",self.x,self.y);
        draw_circle(self.x, self.y, self.radius, RED);
    }
    fn check_hit(&mut self,paddlebar:&PaddleBar,gamearea:&GameArea){
        self.check_hit_wall(gamearea);
        let ball_rect = self.collider();
        let paddle_rect = paddlebar.collider();

        if ball_rect.overlaps(&paddle_rect){
            self.vy= -self.vy; //跳ね返す
        }
    }
    fn check_hit_wall(&mut self,gamearea:&GameArea){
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
    fn collider(&self) ->Rect{
        Rect::new(self.x, self.y, self.width, self.height)
    }
    fn update(&mut self, gamearea:&GameArea,push_key_x:f32) {
        if gamearea.rect.left()<=self.x && gamearea.rect.right()>=self.collider().right(){
            self.x += push_key_x ;
        }else if gamearea.rect.left() >= self.x {
            self.x += 1.0
        }else if gamearea.rect.right() <= self.collider().right(){
            self.x -= 1.0
        }
    }
    fn draw(&self) {
        draw_rectangle(self.x, self.y, self.width, self.height, BLUE);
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

        // ball.update();
        // ball.draw();

        let mut push_key: f32 = 0.0;
        if is_key_down(KeyCode::Left) {
            push_key = -3.0;
        } else if is_key_down(KeyCode::Right) {
            push_key = 3.0;
        }
        game.update(push_key);
        game.draw();
        // paddle_bar.update(push_key_x);
        // paddle_bar.draw();
        // let pb =&paddle_bar;
        // ball.check_hit(pb);
        next_frame().await;
    }
}