use std::{fs, str};

fn get_file_path(day: i32) -> String {
    format!("./src/day_{:0>2}/input", day)
}

pub fn read_input(day: i32) -> String {
    let path: String = get_file_path(day);
    fs::read_to_string(path).unwrap()
}

pub fn get_lines(day: i32) -> Vec<String> {
    read_input(day)
        .split('\n')
        .filter(|s| s.len() > 0)
        .map(|s| String::from(s))
        .collect()
}

pub fn parse_int(input: &str) -> i32 {
    i32::from_str_radix(input, 10).unwrap()
}
