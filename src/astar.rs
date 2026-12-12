use crate::grid::{Grid, Point};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub struct SearchResult {
    pub path: Vec<Point>,
    pub visited: Vec<Point>,
    pub found: bool,
}

fn manhattan(a: Point, b: Point) -> u32 {
    a.x.abs_diff(b.x) + a.y.abs_diff(b.y)
}

pub fn astar(grid: &Grid, start: Point, goal: Point) -> SearchResult {
    let n = grid.blocked.len();

    if !grid.in_bounds(start)
        || !grid.in_bounds(goal)
        || grid.is_blocked(start)
        || grid.is_blocked(goal)
    {
        return SearchResult {
            path: vec![],
            visited: vec![],
            found: false,
        };
    }

    let start_i = grid.idx(start);
    let goal_i = grid.idx(goal);

    if start_i == goal_i {
        return SearchResult {
            path: vec![start],
            visited: vec![start],
            found: true,
        };
    }

    let mut g = vec![u32::MAX; n];
    let mut came = vec![None::<usize>; n];
    let mut closed = vec![false; n];
    let mut open = BinaryHeap::new();
    let mut visited = Vec::new();

    g[start_i] = 0;

    open.push(Reverse((manhattan(start, goal), 0u32, start_i)));

    while let Some(Reverse((_, gcost, cur_i))) = open.pop() {
        if closed[cur_i] {
            continue;
        }
        closed[cur_i] = true;
        let cur = grid.point(cur_i);

        visited.push(cur);

        if cur_i == goal_i {
            let path = reconstruct(grid, &came, cur_i);
            return SearchResult {
                path,
                visited,
                found: true,
            };
        }

        for nb in grid.neighbors4(cur) {
            let nb_i = grid.idx(nb);
            if grid.is_blocked(nb) || closed[nb_i] {
                continue;
            }

            let ng = gcost + 1;
            if ng < g[nb_i] {
                g[nb_i] = ng;
                came[nb_i] = Some(cur_i);

                open.push(Reverse((ng + manhattan(nb, goal), ng, nb_i)));
            }
        }
    }

    SearchResult {
        path: vec![],
        visited,
        found: false,
    }
}

fn reconstruct(grid: &Grid, came: &[Option<usize>], mut cur: usize) -> Vec<Point> {
    let mut path = vec![cur];
    while let Some(prev) = came[cur] {
        path.push(prev);
        cur = prev;
    }

    path.reverse();
    path.into_iter().map(|i| grid.point(i)).collect()
}
