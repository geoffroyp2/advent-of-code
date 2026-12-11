use core::panic;
use std::{collections::HashSet, print, println, vec};

use crate::utils;

#[derive(Debug, PartialEq, Eq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, PartialEq, Eq)]
enum Block {
    Empty,
    UpDown,
    LeftRight,
    DownRight,
    UpRight,
    DownLeft,
    UpLeft,
    Blocked,
}

impl Block {
    fn new(c: char) -> Self {
        match c {
            '.' => Block::Empty,
            '|' => Block::UpDown,
            '-' => Block::LeftRight,
            'F' => Block::DownRight,
            'L' => Block::UpRight,
            '7' => Block::DownLeft,
            'J' => Block::UpLeft,
            '#' => Block::Blocked,
            _ => panic!("Invalid char {c}"),
        }
    }

    fn from_directions(d1: &Dir, d2: &Dir) -> Self {
        match (d1, d2) {
            (Dir::Up, Dir::Down) | (Dir::Down, Dir::Up) => Block::UpDown,
            (Dir::Left, Dir::Right) | (Dir::Right, Dir::Left) => Block::LeftRight,
            (Dir::Down, Dir::Right) | (Dir::Right, Dir::Down) => Block::DownRight,
            (Dir::Up, Dir::Right) | (Dir::Right, Dir::Up) => Block::UpRight,
            (Dir::Down, Dir::Left) | (Dir::Left, Dir::Down) => Block::DownLeft,
            (Dir::Up, Dir::Left) | (Dir::Left, Dir::Up) => Block::UpLeft,
            _ => panic!("Cannot build block from ({d1:?}, {d2:?})"),
        }
    }

    fn has_forced_connexion(&self, dir: &Dir) -> bool {
        match dir {
            Dir::Up => *self == Block::UpDown || *self == Block::UpRight || *self == Block::UpLeft,
            Dir::Down => {
                *self == Block::UpDown || *self == Block::DownRight || *self == Block::DownLeft
            }
            Dir::Left => {
                *self == Block::LeftRight || *self == Block::DownLeft || *self == Block::UpLeft
            }
            Dir::Right => {
                *self == Block::LeftRight || *self == Block::DownRight || *self == Block::UpRight
            }
        }
    }

    fn get_cost(&self) -> u64 {
        match self {
            Block::Empty => 0,
            Block::UpDown => 2,
            Block::LeftRight => 3,
            Block::DownRight => 5,
            Block::UpRight => 11,
            Block::DownLeft => 7,
            Block::UpLeft => 13,
            Block::Blocked => 0,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
struct Coord {
    x: usize,
    y: usize,
}
const EMPTY_COORD: Coord = Coord {
    x: usize::MAX,
    y: usize::MAX,
};

struct Grid {
    g: Vec<Vec<Block>>,
    width: usize,
    height: usize,
    blocked_amount: usize,
}

impl Grid {
    fn new(lines: &Vec<String>) -> Self {
        let mut grid: Vec<Vec<Block>> = vec![];
        for l in lines {
            grid.push(l.chars().map(|c| Block::new(c)).collect());
        }
        let height = grid.len();
        let width = grid[0].len();
        let blocked_amount = grid.iter().fold(0, |total, l| {
            total
                + l.iter().fold(0, |total2, b| {
                    total2 + if b == &Block::Blocked { 1 } else { 0 }
                })
        }) as usize;
        Grid {
            g: grid,
            width,
            height,
            blocked_amount,
        }
    }

    fn direct_fill(&mut self) {
        loop {
            let mut changed = false;

            for y in 0..self.height {
                for x in 0..self.width {
                    let b = &self.g[y][x];
                    if *b != Block::Empty {
                        continue;
                    }

                    let (forced_connexions, empty_connexions) = self.get_possible_connexions(x, y);

                    if forced_connexions.len() == 2 {
                        self.g[y][x] =
                            Block::from_directions(&forced_connexions[0], &forced_connexions[1]);
                        changed = true;
                    } else if forced_connexions.len() == 1 && empty_connexions.len() == 1 {
                        self.g[y][x] =
                            Block::from_directions(&forced_connexions[0], &empty_connexions[0]);
                        changed = true;
                    } else if forced_connexions.len() == 0 && empty_connexions.len() == 2 {
                        self.g[y][x] =
                            Block::from_directions(&empty_connexions[0], &empty_connexions[1]);
                        changed = true;
                    }
                }
            }

            if !changed {
                break;
            }
        }
    }

    fn get_possible_connexions(&self, x: usize, y: usize) -> (Vec<Dir>, Vec<Dir>) {
        let mut forced_connexions: Vec<Dir> = vec![];
        let mut empty_connexions: Vec<Dir> = vec![];
        if x > 0 {
            let bl = &self.g[y][x - 1];
            if bl.has_forced_connexion(&Dir::Right) {
                forced_connexions.push(Dir::Left);
            } else if *bl == Block::Empty {
                empty_connexions.push(Dir::Left);
            }
        }
        if x < self.width - 1 {
            let bl = &self.g[y][x + 1];
            if bl.has_forced_connexion(&Dir::Left) {
                forced_connexions.push(Dir::Right);
            } else if *bl == Block::Empty {
                empty_connexions.push(Dir::Right);
            }
        }
        if y > 0 {
            let bl = &self.g[y - 1][x];
            if bl.has_forced_connexion(&Dir::Down) {
                forced_connexions.push(Dir::Up);
            } else if *bl == Block::Empty {
                empty_connexions.push(Dir::Up);
            }
        }
        if y < self.height - 1 {
            let bl = &self.g[y + 1][x];
            if bl.has_forced_connexion(&Dir::Up) {
                forced_connexions.push(Dir::Down);
            } else if *bl == Block::Empty {
                empty_connexions.push(Dir::Down);
            }
        }
        (forced_connexions, empty_connexions)
    }

    fn get_possible_blocks(&self, x: usize, y: usize) -> Vec<Block> {
        let (forced_connexions, empty_connexions) = self.get_possible_connexions(x, y);
        let mut blocks: Vec<Block> = vec![];

        if forced_connexions.len() > 2 || forced_connexions.len() + empty_connexions.len() < 2 {
            return blocks; // Invalid
        }

        if forced_connexions.len() == 2 {
            blocks.push(Block::from_directions(
                &forced_connexions[0],
                &forced_connexions[1],
            ));
        } else if forced_connexions.len() == 1 {
            for c in empty_connexions {
                blocks.push(Block::from_directions(&forced_connexions[0], &c));
            }
        } else {
            for i in 0..empty_connexions.len() {
                for j in (i + 1)..empty_connexions.len() {
                    blocks.push(Block::from_directions(
                        &empty_connexions[i],
                        &empty_connexions[j],
                    ))
                }
            }
        }
        blocks
    }

    fn recurs(&mut self, empty: &Vec<Coord>, empty_idx: usize) -> bool {
        if empty_idx >= empty.len() {
            panic!("Should have not reached this");
        }

        let c = empty[empty_idx];

        let possible_blocks = self.get_possible_blocks(c.x, c.y);
        for b in possible_blocks {
            // Set blocks
            self.g[c.y][c.x] = b;
            let empty_2 = self.get_empty_coordinates(); // Keep empty for later revert
            self.direct_fill();

            let loop_length = self.get_loop_length(c.x, c.y);
            if loop_length == (self.height * self.width) - self.blocked_amount {
                println!("FOUND !");
                return true;
            }

            // Small loop: revert the direct fill
            if loop_length != 0 {
                for c2 in empty_2 {
                    self.g[c2.y][c2.x] = Block::Empty;
                }
                continue; // No need to check further
            }

            if self.recurs(empty, empty_idx + 1) {
                return true;
            };

            // Revert
            for c2 in empty_2 {
                self.g[c2.y][c2.x] = Block::Empty;
            }
            self.g[c.y][c.x] = Block::Empty;
        }
        false
    }

    fn get_empty_coordinates(&self) -> Vec<Coord> {
        self.g
            .iter()
            .enumerate()
            .map(|(y, l)| {
                l.iter()
                    .enumerate()
                    .map(|(x, b)| {
                        if b != &Block::Empty {
                            return EMPTY_COORD;
                        } else {
                            return Coord { x, y };
                        }
                    })
                    .filter(|c| *c != EMPTY_COORD)
                    .collect::<Vec<_>>()
            })
            .flatten()
            .collect()
    }

    fn try_fill(&mut self) {
        self.direct_fill();
        let empty = self.get_empty_coordinates();
        self.recurs(&empty, 0);
    }

    fn get_cost(&self) -> u64 {
        let mut cost: u64 = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                let b = &self.g[y][x];
                cost += b.get_cost() * (1 + y as u64 + 1000 * x as u64);
            }
        }

        cost
    }

    fn get_loop_length(&self, x: usize, y: usize) -> usize {
        let mut l: HashSet<Coord> = HashSet::new();
        let mut current = Coord { x, y };
        let mut previous = Coord { x, y };

        loop {
            let b = &self.g[current.y][current.x];

            // println!("  {b:?} ({current:?}|{current:?}) {l:?}");

            if b == &Block::Empty {
                return 0;
            }
            if l.contains(&current) {
                // println!("FOUND LOOP {}", l.len());
                // self.print();
                return l.len();
            }

            l.insert(current);
            let saved = current;

            // Priority Up, Right, Down, Left
            match b {
                Block::UpDown => {
                    if previous.y != current.y - 1 {
                        current.y -= 1;
                    } else {
                        current.y += 1;
                    }
                }
                Block::UpRight => {
                    if previous.y != current.y - 1 {
                        current.y -= 1;
                    } else {
                        current.x += 1;
                    }
                }
                Block::UpLeft => {
                    if previous.y != current.y - 1 {
                        current.y -= 1;
                    } else {
                        current.x -= 1;
                    }
                }
                Block::DownRight => {
                    if previous.x != current.x + 1 {
                        current.x += 1;
                    } else {
                        current.y += 1;
                    }
                }
                Block::DownLeft => {
                    if previous.y != current.y + 1 {
                        current.y += 1;
                    } else {
                        current.x -= 1;
                    }
                }
                Block::LeftRight => {
                    if previous.x != current.x + 1 {
                        current.x += 1;
                    } else {
                        current.x -= 1;
                    }
                }
                _ => {
                    panic!("Cannot be part of the loop: {current:?}");
                }
            }

            previous = saved;
        }
    }

    fn print(&self) {
        for l in &self.g {
            for c in l {
                let p = match c {
                    Block::Empty => '∙',
                    Block::UpDown => '│',
                    Block::LeftRight => '─',
                    Block::DownRight => '┌',
                    Block::UpRight => '└',
                    Block::DownLeft => '┐',
                    Block::UpLeft => '┘',
                    Block::Blocked => '#',
                };
                print!("{p}");
            }
            print!("\n");
        }
        println!("");
    }
}

fn part_01() {
    let lines = utils::get_lines(9);
    let mut g = Grid::new(&lines);

    g.direct_fill();
    let cost = g.get_cost();

    println!("{cost}");
}

fn part_02() {
    // Can't be bothered with writing the non-recursive version & manage the stack myself
    // The bruteforce takes ~30 seconds
    let res = std::thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(|| {
            let lines = utils::get_lines(9);
            let mut g = Grid::new(&lines);
            g.try_fill();
            g.print();
            let cost = g.get_cost();

            println!("{cost}");
        })
        .unwrap()
        .join();

    res.unwrap();
}

pub fn solve() {
    part_01();
    part_02();
}
