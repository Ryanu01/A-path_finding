use macroquad::prelude::*;
#[allow(unused_imports)]
use ::rand::Rng;

mod grid;
mod maze;

use grid::{Grid, Point, CELL, GRID_W, GRID_H, ORIGIN_Y, ORIGIN_X};

use crate::maze::generate;

fn window_conf() -> Conf {
    Conf {
        window_title: "A* Maze".to_owned(),
        window_width: (GRID_W as f32 * CELL) as i32 + 40,
        window_height: (GRID_H as f32 * CELL) as i32 + 60,
        ..Default::default()
    }
}

fn draw_marker(p: Point, color: Color) {
    let px = ORIGIN_X + p.x as f32 * CELL;
    let py = ORIGIN_Y + p.y as f32 * CELL;
    draw_rectangle(px + 2.0, py + 2.0, CELL - 4.0, CELL - 4.0, color);
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut rng = ::rand::rng();
    let mut grid = Grid::new(GRID_W, GRID_H);
    let start = Point{x: 1, y: 1};
    let goal = Point{x: GRID_W - 2, y: GRID_H - 2};
    generate(&mut grid, &mut rng, start, goal);

    loop {
        if is_key_pressed(KeyCode::R) {
            grid.clear();
            generate(&mut grid, &mut rng, start, goal);
        }

        clear_background(Color::from_rgba(18, 18, 24, 255));

        for y in 0..GRID_H {
            for x in 0..GRID_W {
                let p = Point {x, y};
                let px = ORIGIN_X + x as f32 * CELL;
                let py = ORIGIN_Y + y as f32 * CELL;

                if grid.is_blocked(p) {
                    draw_rectangle(px, py, CELL, CELL, Color::from_rgba(70, 70, 85, 255));
                } else {
                    draw_rectangle_lines(px, py, CELL, CELL, 1.0, Color::from_rgba(35, 35, 45, 255));
                }
            }
        }

        draw_marker(start, RED);
        draw_marker(goal, GREEN);
        draw_text("R: regenerate   Start: red   Goal: green",
    ORIGIN_X, 24.0, 22.0, WHITE,);
        next_frame().await;
    }
}
