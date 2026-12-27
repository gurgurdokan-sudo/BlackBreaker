use macroquad::prelude::*;

mod game;
use game::{EndReason, Game};
mod game_area;
use game_area::GameArea;
mod paddle_bar;
use paddle_bar::PaddleBar;
mod ball;
use ball::Ball;
mod block;
mod collider;
mod effects;

// 論理ゲーム座標（PC・スマホ共通でスケール）
const GAME_WIDTH: f32 = 480.0;
const GAME_HEIGHT: f32 = 640.0;
const TIME_LIMIT_SECS: f32 = 300.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum AppState {
    Title,
    Playing,
    Result,
}

struct Viewport {
    scale: f32,
    offset_x: f32,
    offset_y: f32,
}

impl Viewport {
    fn fit_to_screen() -> Self {
        let sw = screen_width();
        let sh = screen_height();
        let scale = (sw / GAME_WIDTH).min(sh / GAME_HEIGHT);
        let offset_x = (sw - GAME_WIDTH * scale) * 0.5;
        let offset_y = (sh - GAME_HEIGHT * scale) * 0.5;
        Self { scale, offset_x, offset_y }
    }

    /// 画面のタッチ/マウス座標をゲーム座標へ変換する
    fn screen_to_game(&self, pos: Vec2) -> Vec2 {
        vec2(
            (pos.x - self.offset_x) / self.scale,
            (pos.y - self.offset_y) / self.scale,
        )
    }
}

fn create_game() -> Game {
    let ball = Ball::new(GAME_WIDTH / 2.0, GAME_HEIGHT / 2.0);

    let paddle_width = 120.0;
    let paddle_height = 20.0;
    let paddle_x = (GAME_WIDTH - paddle_width) / 2.0;
    let paddle_y = GAME_HEIGHT - 50.0;

    // 4引数シグネチャに合わせる
    let paddle_bar = PaddleBar::new(paddle_x, paddle_y, paddle_width, paddle_height);
    let game_area = GameArea::new(20.0, 20.0, GAME_WIDTH - 40.0, GAME_HEIGHT - 40.0);

    Game::new(game_area, ball, paddle_bar)
}

fn format_time(secs: f32) -> String {
    let s = secs.max(0.0);
    let min = (s / 60.0) as u32;
    let sec = (s % 60.0) as u32;
    let tenths = ((s % 1.0) * 10.0) as u32;
    format!("{:02}:{:02}.{}", min, sec, tenths)
}

/// ボタン描画とタップ/クリック判定を兼ねるヘルパー
fn draw_action_button(label: &str, rect: Rect, primary: bool, vp: &Viewport) -> bool {
    let mouse_game = vp.screen_to_game(Vec2::from(mouse_position()));
    let hovered = rect.contains(mouse_game);

    let bg = if primary {
        if hovered { Color::from_hex(0xfbbf24) } else { Color::from_hex(0xf59e0b) }
    } else if hovered {
        Color::from_hex(0x334155)
    } else {
        Color::from_hex(0x1e293b)
    };
    let fg = if primary { BLACK } else { WHITE };

    draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg);
    draw_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        1.5,
        if primary { Color::from_hex(0xfcd34d) } else { Color::from_hex(0x475569) },
    );

    let font_size = 24.0;
    let dims = measure_text(label, None, font_size as u16, 1.0);
    draw_text(
        label,
        rect.x + (rect.w - dims.width) * 0.5,
        rect.y + (rect.h + dims.height) * 0.5 - 2.0,
        font_size,
        fg,
    );

    let clicked = is_mouse_button_pressed(MouseButton::Left) && hovered;
    let tapped = touches().iter().any(|t| {
        t.phase == TouchPhase::Started && rect.contains(vp.screen_to_game(t.position))
    });

    clicked || tapped
}

/// タッチ / マウスドラッグ位置をゲームX座標で返す
fn read_pointer_target_x(vp: &Viewport) -> Option<f32> {
    for touch in touches() {
        if matches!(
            touch.phase,
            TouchPhase::Started | TouchPhase::Moved | TouchPhase::Stationary
        ) {
            let game_pos = vp.screen_to_game(touch.position);
            return Some(game_pos.x.clamp(0.0, GAME_WIDTH));
        }
    }

    if is_mouse_button_down(MouseButton::Left) {
        let game_pos = vp.screen_to_game(Vec2::from(mouse_position()));
        return Some(game_pos.x.clamp(0.0, GAME_WIDTH));
    }

    None
}

fn read_keyboard_dir() -> f32 {
    if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
        -3.0
    } else if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
        3.0
    } else {
        0.0
    }
}

fn is_confirm_pressed() -> bool {
    is_key_pressed(KeyCode::Space)
        || is_key_pressed(KeyCode::Enter)
        || is_key_pressed(KeyCode::R)
}

#[macroquad::main("Block Breaker")]
async fn main() {
    let mut state = AppState::Title;
    let mut game = create_game();
    let mut end_reason: Option<EndReason> = None;

    loop {
        clear_background(Color::from_hex(0x0b0d11));

        let vp = Viewport::fit_to_screen();
        let dt = get_frame_time().min(0.033);

        // 論理座標系 (480x640) を画面中央へフィットさせ、破壊時シェイクを加算するカメラ
        let cam = Camera2D {
            zoom: vec2(
                2.0 * vp.scale / screen_width(),
                2.0 * vp.scale / screen_height(),
            ),
            target: vec2(GAME_WIDTH * 0.5, GAME_HEIGHT * 0.5) + game.effects.shake_offset(),
            ..Default::default()
        };
        set_camera(&cam);

        match state {
            AppState::Title => {
                game.draw();
                draw_rectangle(0.0, 0.0, GAME_WIDTH, GAME_HEIGHT, Color::new(0.04, 0.05, 0.07, 0.72));

                let title = "BLACK BREAKER";
                let t_dims = measure_text(title, None, 40, 1.0);
                draw_text(title, (GAME_WIDTH - t_dims.width) * 0.5, 220.0, 40.0, WHITE);

                let rule = "1 Block = 100pt  |  Limit 300s  |  1 Drop End";
                let r_dims = measure_text(rule, None, 16, 1.0);
                draw_text(rule, (GAME_WIDTH - r_dims.width) * 0.5, 264.0, 16.0, LIGHTGRAY);

                let start_btn = Rect::new(GAME_WIDTH * 0.5 - 110.0, 320.0, 220.0, 56.0);
                if draw_action_button("START", start_btn, true, &vp) || is_confirm_pressed() {
                    game = create_game();
                    end_reason = None;
                    state = AppState::Playing;
                }
            }

            AppState::Playing => {
                let push_key = read_keyboard_dir();
                let target_x = read_pointer_target_x(&vp);

                if let Some(reason) = game.update(dt, push_key, target_x, TIME_LIMIT_SECS) {
                    end_reason = Some(reason);
                    state = AppState::Result;
                }

                game.draw();

                let remain = (TIME_LIMIT_SECS - game.elapsed_secs).max(0.0);
                draw_text(&format!("SCORE {:05}", game.score), 24.0, 44.0, 20.0, WHITE);
                draw_text(
                    &format!("{} / {}", game.broken_blocks, game.total_blocks()),
                    195.0,
                    44.0,
                    20.0,
                    LIGHTGRAY,
                );
                let timer_color = if remain < 30.0 { RED } else { Color::from_hex(0xfbbf24) };
                draw_text(&format_time(remain), GAME_WIDTH - 108.0, 44.0, 20.0, timer_color);
            }

            AppState::Result => {
                game.effects.update(dt);
                game.draw();
                draw_rectangle(0.0, 0.0, GAME_WIDTH, GAME_HEIGHT, Color::new(0.04, 0.05, 0.07, 0.80));

                let (headline, accent, sub) = match end_reason {
                    Some(EndReason::Clear) => ("GAME CLEAR", Color::from_hex(0x10b981), "All blocks cleared"),
                    Some(EndReason::Timeout) => ("TIME UP", Color::from_hex(0xef4444), "300 seconds reached"),
                    _ => ("GAME OVER", Color::from_hex(0xef4444), "Ball dropped"),
                };

                let h_dims = measure_text(headline, None, 40, 1.0);
                draw_text(headline, (GAME_WIDTH - h_dims.width) * 0.5, 195.0, 40.0, accent);

                let s_dims = measure_text(sub, None, 18, 1.0);
                draw_text(sub, (GAME_WIDTH - s_dims.width) * 0.5, 228.0, 18.0, LIGHTGRAY);

                draw_text(&format!("SCORE  : {:05} pt", game.score), 100.0, 290.0, 22.0, WHITE);
                draw_text(
                    &format!("BLOCKS : {} / {}", game.broken_blocks, game.total_blocks()),
                    100.0,
                    328.0,
                    22.0,
                    WHITE,
                );
                draw_text(
                    &format!("TIME   : {}", format_time(game.elapsed_secs)),
                    100.0,
                    366.0,
                    22.0,
                    WHITE,
                );

                let restart_btn = Rect::new(GAME_WIDTH * 0.5 - 115.0, 420.0, 230.0, 56.0);
                if draw_action_button("RESTART", restart_btn, true, &vp) || is_confirm_pressed() {
                    game = create_game();
                    end_reason = None;
                    state = AppState::Playing;
                }
            }
        }

        set_default_camera();
        next_frame().await;
    }
}