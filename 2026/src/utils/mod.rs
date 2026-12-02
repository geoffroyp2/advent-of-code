use std::{fs, str};

fn get_file_path(day: i32) -> String {
    format!("./src/day_{:0>2}/input", day)
}

pub fn read_input(day: i32) -> String {
    let path: String = get_file_path(day);
    fs::read_to_string(path).unwrap()
}

fn split_input(day: i32, separator: &str) -> Vec<String> {
    read_input(day)
        .split(separator)
        .filter(|s| s.len() > 0)
        .map(|s| String::from(s))
        .collect()
}

pub fn get_lines(day: i32) -> Vec<String> {
    split_input(day, "\n")
}

pub fn get_chars(day: i32) -> Vec<String> {
    split_input(day, "")
}

pub fn parse_int(input: &str) -> i32 {
    i32::from_str_radix(input, 10).unwrap()
}
