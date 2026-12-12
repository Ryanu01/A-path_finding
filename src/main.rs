#[allow(unused_imports)]
use ::rand::Rng;
use astar::astar;
use macroquad::prelude::*;
mod astar;
mod grid;
mod maze;
use grid::{CELL, GRID_H, GRID_W, Grid, ORIGIN_X, ORIGIN_Y, Point};

use crate::maze::generate;

fn window_conf() -> Conf {
    Conf {
        window_title: "A* Maze".to_owned(),
        window_width: (GRID_W as f32 * CELL) as i32 + 240,
        window_height: (GRID_H as f32 * CELL) as i32 + 200,
        ..Default::default()
    }
}

fn draw_marker(p: Point, color: Color) {
    let px = ORIGIN_X + p.x as f32 * CELL;
    let py = ORIGIN_Y + p.y as f32 * CELL;
    draw_rectangle(px + 2.0, py + 2.0, CELL - 4.0, CELL - 4.0, color);
}

fn cell_corner(p: Point) -> (f32, f32) {
    (ORIGIN_X + p.x as f32 * CELL, ORIGIN_Y + p.y as f32 * CELL)
}

fn cell_center(p: Point) -> (f32, f32) {
    let (x, y) = cell_corner(p);
    (x + CELL / 2.0, y + CELL / 2.0)
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut rng = ::rand::rng();
    let mut grid = Grid::new(GRID_W, GRID_H);
    let start = Point { x: 1, y: 1 };
    let goal = Point {
        x: GRID_W - 2,
        y: GRID_H - 2,
    };
    generate(&mut grid, &mut rng, start, goal);
    let mut result = astar(&grid, start, goal);
    let mut progress = 0.0f32;
    let mut playing = true;

    loop {
        if is_key_pressed(KeyCode::R) {
            grid.clear();
            generate(&mut grid, &mut rng, start, goal);
            result = astar(&grid, start, goal);
            progress = 0.0;
            playing = true
        }

        if is_key_pressed(KeyCode::Space) {
            playing = !playing;
        }

        if playing {
            progress = (progress + 350.0 * get_frame_time()).min(result.visited.len() as f32);
        }

        let shown = progress as usize;
        let done = shown >= result.visited.len();

        clear_background(Color::from_rgba(18, 18, 24, 255));

        for y in 0..GRID_H {
            for x in 0..GRID_W {
                let p = Point { x, y };
                let px = ORIGIN_X + x as f32 * CELL;
                let py = ORIGIN_Y + y as f32 * CELL;

                if grid.is_blocked(p) {
                    draw_rectangle(px, py, CELL, CELL, Color::from_rgba(70, 70, 85, 255));
                } else {
                    draw_rectangle_lines(
                        px,
                        py,
                        CELL,
                        CELL,
                        1.0,
                        Color::from_rgba(35, 35, 45, 255),
                    );
                }
            }
        }

        for p in &result.visited[..shown.min(result.visited.len())] {
            let (px, py) = cell_corner(*p);
            draw_rectangle(
                px + 3.0,
                py + 3.0,
                CELL - 6.0,
                CELL - 6.0,
                Color::from_rgba(60, 110, 200, 120),
            );
        }

        if done && result.found {
            for w in result.path.windows(2) {
                let (ax, ay) = cell_center(w[0]);
                let (bx, by) = cell_center(w[1]);
                draw_line(ax, ay, bx, by, 3.0, YELLOW);
            }
        }

        draw_marker(start, RED);
        draw_marker(goal, GREEN);
        /*
                draw_text(
                    "R: regenerate   Start: red   Goal: green",
                    ORIGIN_X,
                    24.0,
                    22.0,
                    WHITE,
                );
        */
        let status = if done {
            if result.found {
                format!(
                    "path len: {}   R: regenerate   Space: pause",
                    result.path.len()
                )
            } else {
                "No path found   R: regenerate   Space: pause".to_string()
            }
        } else {
            format!(
                "searching {}/{}   R: regenerate   Space: pause",
                shown,
                result.visited.len()
            )
        };
        let color = if done && !result.found { RED } else { WHITE };
        draw_text(&status, ORIGIN_X, 24.0, 22.0, color);

        next_frame().await;
    }
}
