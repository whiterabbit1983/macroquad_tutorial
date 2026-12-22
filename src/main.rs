use macroquad::{
    color::{DARKPURPLE, GREEN, RED, YELLOW},
    input::{KeyCode, is_key_down},
    math::{Rect, clamp},
    miniquad::date,
    prelude::rand,
    shapes::{draw_circle, draw_rectangle},
    text::{draw_text, measure_text},
    time::get_frame_time,
    window::{clear_background, next_frame, screen_height, screen_width},
};

const MOVEMENT_SPEED: f32 = 200.0;

struct Shape {
    size: f32,
    speed: f32,
    x: f32,
    y: f32,
}

impl Shape {
    fn overlaps(&self, other: &Self) -> bool {
        self.rect().overlaps(&other.rect())
    }

    fn rect(&self) -> Rect {
        Rect {
            x: self.x - self.size / 2.0,
            y: self.y - self.size / 2.0,
            w: self.size,
            h: self.size,
        }
    }
}

#[macroquad::main("My Game")]
async fn main() {
    rand::srand(date::now() as u64);
    let mut squares = vec![];
    let mut circle = Shape {
        size: 16.0,
        speed: MOVEMENT_SPEED,
        x: screen_width() / 2.0,
        y: screen_height() / 2.0,
    };
    let mut game_over = false;

    loop {
        clear_background(DARKPURPLE);
        if game_over {
            if is_key_down(KeyCode::Space) {
                squares.clear();
                circle.x = screen_width() / 2.0;
                circle.y = screen_height() / 2.0;
                game_over = false;
            }
            let text = "GAME OVER";
            let text_dim = measure_text(text, None, 50, 1.0);
            draw_text(
                "GAME OVER",
                screen_width() / 2.0 - text_dim.width / 2.0,
                screen_height() / 2.0,
                50.0,
                RED,
            );
        }

        let delta_time = get_frame_time();
        if is_key_down(KeyCode::Right) {
            circle.x += circle.speed * delta_time;
        }
        if is_key_down(KeyCode::Left) {
            circle.x -= circle.speed * delta_time;
        }
        if is_key_down(KeyCode::Down) {
            circle.y += circle.speed * delta_time;
        }
        if is_key_down(KeyCode::Up) {
            circle.y -= circle.speed * delta_time;
        }

        circle.x = clamp(circle.x, 0.0, screen_width());
        circle.y = clamp(circle.y, 0.0, screen_height());

        if rand::gen_range(0, 99) >= 95 {
            let size = rand::gen_range(16.0, 64.0);
            squares.push(Shape {
                size,
                speed: rand::gen_range(50.0, 150.0),
                x: rand::gen_range(size / 2.0, screen_width() - size / 2.0),
                y: -size,
            });
        }

        for square in &mut squares {
            square.y += square.speed * delta_time;
        }
        squares.retain(|sq| sq.y < screen_height() + sq.size);
        if squares.iter().any(|sq| circle.overlaps(sq)) {
            game_over = true
        }

        if !game_over {
            draw_circle(circle.x, circle.y, circle.size, YELLOW);
            for sq in &squares {
                draw_rectangle(
                    sq.x - sq.size / 2.0,
                    sq.y - sq.size / 2.0,
                    sq.size,
                    sq.size,
                    GREEN,
                );
            }
        }

        next_frame().await
    }
}
