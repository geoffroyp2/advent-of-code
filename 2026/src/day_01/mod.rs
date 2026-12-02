use std::collections::HashMap;

use crate::utils;

fn get_counts() -> Vec<(String, i32)> {
    let lines = utils::get_lines(1);

    let mut counts: HashMap<String, i32> = HashMap::new();
    lines.iter().for_each(|line| {
        let count = counts.get(line).unwrap_or(&0);
        counts.insert(line.clone(), count + 1);
    });

    counts
        .iter()
        .map(|el| (el.0.clone(), el.1.clone()))
        .collect()
}

fn part_01() {
    let mut counts = get_counts();
    counts.sort_by(|a, b| b.1.cmp(&a.1));

    let total = utils::parse_int(&counts[0].0)
        * utils::parse_int(&counts[1].0)
        * utils::parse_int(&counts[2].0);

    println!("{:?}", total);
}

fn part_02() {
    let mut counts = get_counts();
    counts.sort_by(|a, b| a.1.cmp(&b.1));

    let total = utils::parse_int(&counts[0].0)
        * utils::parse_int(&counts[1].0)
        * utils::parse_int(&counts[2].0);

    println!("{:?}", total);
}

pub fn solve() {
    part_01();
    part_02();
}
