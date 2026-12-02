use std::cmp;

use crate::utils;

const PATTERN: [&'static str; 6] = ["r", "o", "y", "g", "b", "v"];

fn get_base_instructions<'a>(input: &'a Vec<String>) -> impl Iterator<Item = i32> {
    input.iter().map(|i| {
        PATTERN
            .iter()
            .position(|el| *el == i.as_str())
            .map(|el| i32::try_from(el).unwrap())
            .unwrap()
    })
}

fn get_dist(instructions: impl Iterator<Item = i32>) -> i32 {
    let mut total: i32 = 0;
    let mut idx: i32 = 0;

    for i in instructions {
        let mut target_distance = (i - idx + 6) % 6;
        if target_distance == 0 {
            target_distance = 6
        }
        idx = (idx + target_distance) % 6;
        total += target_distance;
    }

    total
}

fn part_01() {
    let instructions = utils::get_chars(2);
    let instructions_num = get_base_instructions(&instructions);

    let dist = get_dist(instructions_num);
    println!("{dist}")
}

fn part_02() {
    let instructions = utils::get_chars(2);
    let mut instructions_num: Vec<_> = get_base_instructions(&instructions).collect();
    instructions_num.sort_by(|a, b| {
        if a == b {
            return cmp::Ordering::Equal;
        }
        if a == &0 {
            return cmp::Ordering::Less;
        }
        if b == &0 {
            return cmp::Ordering::Greater;
        }
        b.cmp(a)
    });

    let dist = get_dist(instructions_num.iter().map(|e| *e));
    println!("{dist}")
}

pub fn solve() {
    part_01();
    part_02();
}
