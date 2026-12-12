use crate::grid::{Grid, Point};
use rand::Rng;

pub fn generate<R: Rng>(grid: &mut Grid, rng: &mut R, start: Point, goal: Point) {
    grid.clear();

    let count = rng.random_range(10..25);

    for _ in 0..count {
        let w = rng.random_range(2..8);
        let h = rng.random_range(2..8);
        let x = rng.random_range(1..grid.width - 1 - w);
        let y = rng.random_range(1..grid.height - 1 - h);

        if covers(x, y, w, h, start) || covers(x, y, w, h, goal) {
            continue;
        }
        grid.fill_react(x, y, w, h);
    }
}

fn covers(x: i32, y: i32, w: i32, h: i32, p: Point) -> bool {
    p.x >= x && p.x < x + w && p.y >= y && p.y < y + h
}
