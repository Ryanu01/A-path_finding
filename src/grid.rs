pub const GRID_W: i32 = 60;
pub const GRID_H: i32 = 40;
pub const CELL: f32 = 16.0;
pub const ORIGIN_X: f32 = 20.0;
pub const ORIGIN_Y: f32 = 40.0;

#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub struct Grid {
    pub width: i32,
    pub height: i32,
    pub blocked: Vec<bool>,
}

impl Grid {
    pub fn new(width: i32, height: i32) -> Self {
        Self {
            width,
            height,
            blocked: vec![false; (width * height) as usize],
        }
    }

    pub fn idx(&self, p: Point) -> usize {
        (p.y * self.width + p.x) as usize
    }

    pub fn in_bounds(&self, p: Point) -> bool {
        p.x >= 0 && p.y >= 0 && p.x < self.width && p.y < self.height
    }

    pub fn is_blocked(&self, p: Point) -> bool {
        self.blocked[self.idx(p)]
    }

    pub fn clear(&mut self) {
        self.blocked.fill(false);
    }

    pub fn fill_react(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for cy in y..y + h {
            for cx in x..x + w {
                let p = Point { x: cx, y: cy };
                if self.in_bounds(p) {
                    let idx = self.idx(p);
                    self.blocked[idx] = true;
                }
            }
        }
    }

    pub fn point(&self, idx: usize) -> Point {
        Point {
            x: { idx as i32 } % self.width,
            y: { idx as i32 } / self.width,
        }
    }

    pub fn neighbors4(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        DIRS.iter().filter_map(move |&(dx, dy)| {
            let q = Point {
                x: p.x + dx,
                y: p.y + dy,
            };
            self.in_bounds(q).then_some(q)
        })
    }
}
