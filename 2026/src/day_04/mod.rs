use std::{cmp, collections::HashSet, println, vec};

use crate::utils;

const INST: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn get_cycles_for_period(line: &String, c: char, period: usize) -> Vec<usize> {
    let bytes = line.as_bytes();
    let mut cycles: Vec<usize> = vec![];
    for shift in 0..period {
        let mut valid = true;
        for i in (shift..line.len()).step_by(period) {
            let lc = char::from(bytes[i]);
            if lc != '?' && lc != c {
                valid = false;
                break;
            }
        }
        if valid {
            cycles.push(shift);
        }
    }
    return cycles;
}

fn get_amount(line: &String) -> usize {
    for period in 1..line.len() {
        let mut set: HashSet<usize> = HashSet::new();
        for c in INST {
            let cycles = get_cycles_for_period(&line, c, period);
            for i in cycles {
                set.insert(i);
            }
        }
        let mut valid = true;
        for i in 0..period {
            if !set.contains(&i) {
                valid = false;
                break;
            }
        }
        if !valid {
            continue;
        }

        return period;
    }
    line.len()
}

fn part_01() {
    let lines = utils::get_lines(4);

    let mut total: usize = 0;
    for l in &lines {
        total += get_amount(&l);
    }
    println!("{total}");
}

fn part_02() {
    let lines = utils::get_lines(4);
    let joined = String::from_iter(lines.iter().map(|l| l.as_str()));

    let amount = get_amount(&joined);

    println!("{amount}");
}

pub fn solve() {
    part_01();
    part_02();
}
