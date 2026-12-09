use std::vec;

use crate::utils;

fn parse_int(input: &str) -> usize {
    u32::from_str_radix(&input, 10).unwrap() as usize
}

fn get_pw(seed: &str, start: usize, length: usize) -> String {
    let mut buf: Vec<char> = vec![];
    for c in seed.chars() {
        buf.push(c);
    }

    let mut it: usize = 0;
    while buf.len() < start + length {
        for i in (it..=(2 * it)).rev() {
            buf.push(buf[i]);
        }
        it += 1;
    }

    buf[(start - 1)..(start - 1) + length].iter().collect()
}

fn find_pwd(start_offset: usize) {
    let lines = utils::get_lines(8);

    let mut l1s = lines[0].split(": ");
    let seed = l1s.nth(1).unwrap();

    let mut l2s = lines[1].split(": ");
    let start = parse_int(l2s.nth(1).unwrap()) + start_offset;

    let mut l3s = lines[2].split(": ");
    let length = parse_int(l3s.nth(1).unwrap());

    let pwd = get_pw(seed, start, length);
    println!("{pwd}");
}

fn part_01() {
    find_pwd(0);
}

fn part_02() {
    find_pwd(100000000000000);
}

pub fn solve() {
    part_01();
    part_02();
}
