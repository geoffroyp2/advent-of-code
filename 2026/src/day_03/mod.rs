use std::{cmp, println};

use crate::utils;

fn part_01() {
    let grid = utils::get_grid(3);
    let height = grid.len();
    let width = grid[0].len();

    let mut count = 0;
    for y in 0..height {
        for x in 0..width {
            let dmax = cmp::min(height - y, width - x);
            for d in 1..dmax {
                let tl = &grid[y][x];
                let tr = &grid[y][x + d];
                let bl = &grid[y + d][x];
                let br = &grid[y + d][x + d];
                if tl == "#" && tr == "#" && bl == "#" && br == "#" {
                    count += 1;
                }
            }
        }
    }

    println!("{count}")
}

fn part_02() {
    let grid = utils::get_grid(3);
    let height = grid.len();
    let width = grid[0].len();

    let mut count = 0;
    for y in 0..height {
        for x in 0..width {
            let dmax = cmp::min(height - y, width - x);
            for d in 1..dmax {
                for r in 0..d {
                    let tl = &grid[y][x + r];
                    let tr = &grid[y + r][x + d];
                    let bl = &grid[y + d - r][x];
                    let br = &grid[y + d][x + d - r];

                    if tl == "#" && tr == "#" && bl == "#" && br == "#" {
                        count += 1;
                    }
                }
            }
        }
    }

    println!("{count}")
}

pub fn solve() {
    part_01();
    part_02();
}
