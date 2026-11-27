use macroquad::prelude::*;

struct Paddle {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    speed: f32,
}

struct Ball {
    x: f32,
    y: f32,
    r: f32,
    vx: f32,
    vy: f32,
}

struct Block {
    rect: Rect,
    alive: bool,
    color: Color,
}

fn create_blocks() -> Vec<Block> {
    let rows = 5;
    let cols = 8;
    let margin_x = 40.0;
    let gap = 8.0;
    let top_offset = 60.0;
    let block_h = 24.0;

    let usable_w = screen_width() - margin_x * 2.0 - gap * (cols as f32 - 1.0);
    let block_w = usable_w / cols as f32;

    let row_colors = [RED, ORANGE, GREEN, WHITE, SKYBLUE];
    // with_capacityとは？
    let mut blocks = Vec::with_capacity(rows * cols);

    for r in 0..rows {
        for c in 0..cols {
            let x = margin_x + c as f32 * (block_w + gap);
            let y = top_offset + r as f32 * (block_h + gap);
            blocks.push(Block {
                rect: Rect::new(x, y, block_w, block_h),
                alive: true,
                color: row_colors[r % row_colors.len()],
            });
        }
    }
    blocks
}

fn reset_game() -> (Paddle, Ball, Vec<Block>, u32) {
    let sw = screen_width();
    let sh = screen_height();

    let paddle = Paddle {
        x: sw * 0.5 - 60.0,
        y: sh * 0.8,
        w: 160.0,
        h: 16.0,
        speed: 560.0,
    };

    let ball = Ball {
        x: sw * 0.5,
        y: sh * 0.7,
        r: 9.0,
        vx: 260.0,
        vy: -320.0,
    };

    (paddle, ball, create_blocks(), 0)
}

#[macroquad::main("BreakOut")]
async fn main() {
    let (mut paddle, mut ball, mut blocks, mut score) = reset_game();
    let mut game_over = false;
    let mut cleared = false;

    loop {
        let dt = get_frame_time().min(0.05);
        let sw = screen_width();
        let sh = screen_height();

        if is_key_pressed(KeyCode::R) {
            (paddle, ball, blocks, score) = reset_game();
            game_over = false;
            cleared = false;
        }
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        //paddle移動
        if !game_over && !cleared {
            if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
                paddle.x -= paddle.speed * dt;
            }
            if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
                paddle.x += paddle.speed * dt;
            }
            // 0付近の時だけパドルめり込めないか？
            paddle.x = paddle.x.clamp(0.0, (sw - paddle.w).max(0.0));

            //ball移動
            ball.x += ball.vx * dt;
            ball.y += ball.vy * dt;

            if ball.x - ball.r < 0.0 {
                ball.x = ball.r;
                ball.vx = ball.vx.abs();
            } else if ball.x + ball.r > sw {
                ball.x = sw - ball.r;
                ball.vx = -ball.vx.abs();
            }
            if ball.y - ball.r < 0.0 {
                ball.y = ball.r;
                ball.vy = ball.vy.abs();
            }
            // GameOver
            if ball.y - ball.r > sh {
                game_over = true;
            }

            // paddleとボールの当たり判定
            let paddle_rect = Rect::new(paddle.x, paddle.y, paddle.w, paddle.h);
            let ball_box = Rect::new(ball.x - ball.r, ball.y - ball.r, ball.r * 2.0, ball.r * 2.0);
            if ball.vy > 0.0 && ball_box.overlaps(&paddle_rect) {
                ball.y = paddle.y - ball.r;
                let hit_offset =
                    ((ball.x - (paddle.x + paddle.w * 0.5)) / (paddle.w * 0.5)).clamp(-1.0, 1.0);
                let speed = (ball.vx * ball.vx + ball.vy * ball.vy).sqrt();
                let bounce_angle = hit_offset * std::f32::consts::FRAC_PI_3; // 60度制限、翌わからん
                ball.vx = speed * bounce_angle.sin();
                ball.vy = -speed * bounce_angle.cos();
            }
            // blockとボールさっきのball_boxを使う
            for block in &mut blocks {
                if !block.alive {
                    continue;
                }
                if ball_box.overlaps(&block.rect) {
                    block.alive = false;
                    score += 100;

                    // 各辺のめり込みを計算
                    let overlap_left = (ball.x + ball.r) - block.rect.x;
                    let overlap_right = (block.rect.x + block.rect.w) - (ball.x - ball.r);
                    let overlap_top = (ball.y + ball.r) - block.rect.y;
                    let overlap_bottom = (block.rect.y + block.rect.h) - (ball.y - ball.r);

                    let min_x = overlap_left.min(overlap_right);
                    let min_y = overlap_top.min(overlap_bottom);

                    if min_x < min_y {
                        ball.vx = -ball.vx;
                    } else {
                        ball.vy = -ball.vy;
                    }
                    break;
                }
            }
            if blocks.iter().all(|b| !b.alive) {
                cleared = true;
            }

            // draw
            clear_background(BLACK);

            for block in &blocks {
                if block.alive {
                    draw_rectangle(
                        block.rect.x,
                        block.rect.y,
                        block.rect.w,
                        block.rect.h,
                        block.color,
                    );
                }
            }

            draw_rectangle(paddle.x, paddle.y, paddle.w, paddle.h, WHITE);
            draw_circle(ball.x, ball.y, ball.r, WHITE);

            draw_text(&format!("SCORE: {score}"), 16.0, 28.0, 24.0, WHITE);
            draw_text("R: RESTART", sw - 120.0, 28.0, 20.0, WHITE);
            draw_text("Esc: QUIT", sw - 240.0, 28.0, 20.0, WHITE);
        }
        if game_over {
            let msg = "GAME OVER - Press R";
            let w = measure_text(msg, None, 36, 1.0).width; //メッセージの幅を考えてくれる。
            draw_text(msg, (sw - w) * 0.5, sh * 0.5, 36.0, RED);
        } else if cleared {
            let msg = "STAGE CLEAR - Press R";
            let w = measure_text(msg, None, 36, 1.0).width;
            draw_text(msg, (sw - w) * 0.5, sh * 0.5, 36.0, GREEN);
            draw_text("Esc: QUIT", sw - 240.0, 28.0, 20.0, WHITE);
        }
        next_frame().await;
    }
}
