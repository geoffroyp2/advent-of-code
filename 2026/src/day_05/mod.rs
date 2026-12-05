use std::{collections::HashSet, format, ops::Add, println, vec};

use crate::utils::{self};

fn parse_int(input: &String) -> u32 {
    u32::from_str_radix(&input, 10).unwrap()
}

fn get_char_str(input: &String, idx: usize) -> String {
    String::from(char::from(input.bytes().nth(idx).unwrap()))
}

#[derive(Debug, Clone)]
enum Command {
    Num(String),
    Mult(u32),
    Div(f32),
    Replace(String, String),
    Oct,
    Bksp,
}

impl Command {
    fn new(input: String) -> Self {
        if input == "oct" {
            return Self::Oct;
        }
        if input == "bksp" {
            return Self::Bksp;
        }
        if input.len() == 1 {
            return Self::Num(input.clone());
        }

        let first_char = get_char_str(&input, 0);
        let second_char = get_char_str(&input, 1);
        if first_char == "*" {
            return Self::Mult(parse_int(&second_char));
        }
        if first_char == "/" {
            return Self::Div(parse_int(&second_char) as f32);
        }

        assert!(input.len() == 4);
        let fourth_char = get_char_str(&input, 3);
        Self::Replace(first_char.clone(), fourth_char.clone())
    }

    fn apply(&self, s: &String) -> String {
        let new_val = match self {
            Self::Num(n) => Self::apply_num(s, n),
            Self::Mult(n) => Self::apply_mult(s, n),
            Self::Div(n) => Self::apply_div(s, n),
            Self::Replace(n1, n2) => Self::apply_replace(s, n1, n2),
            Self::Bksp => Self::apply_bksp(s),
            Self::Oct => Self::apply_oct(s),
        };
        Self::apply_max_len(s, &new_val).clone()
    }

    fn apply_max_len<'a>(initial_val: &'a String, new_val: &'a String) -> &'a String {
        if new_val.len() > 4 {
            return initial_val;
        }
        new_val
    }

    fn apply_num(input: &String, num: &String) -> String {
        if input == "0" {
            return num.clone();
        }
        input.clone().add(&num)
    }

    fn apply_mult(input: &String, num: &u32) -> String {
        let input_n = parse_int(input);
        (input_n * num).to_string()
    }

    fn apply_div(input: &String, num: &f32) -> String {
        let input_n = parse_int(input) as f32;
        ((input_n / num).floor() as u32).to_string()
    }

    fn apply_replace(input: &String, n1: &String, n2: &String) -> String {
        input.replace(n1, n2)
    }

    fn apply_bksp(input: &String) -> String {
        let len = input.len();
        assert!(len > 0);
        if len == 1 {
            return String::from("0");
        }
        return String::from(&input[0..(len - 1)]);
    }

    fn apply_oct(input: &String) -> String {
        let input_val = parse_int(&input);
        format!("{input_val:o}")
    }
}

fn get_result(chain: &Vec<Command>) -> u32 {
    let mut val = String::from("0");
    for c in chain {
        val = c.apply(&val);
    }
    parse_int(&val)
}

fn collect(commands: &Vec<Command>, collected: &mut HashSet<u32>, chain: &mut Vec<Command>) {
    collected.insert(get_result(&chain));
    if chain.len() == 3 {
        return;
    }

    for c in commands {
        chain.push(c.clone());
        collect(commands, collected, chain);
        chain.pop();
    }
}

fn get_commands() -> Vec<Command> {
    let input = utils::read_input(5);
    input
        .split(" ")
        .map(|seg| seg.replace("[", "").replace("]", ""))
        .map(|seg| Command::new(seg))
        .collect()
}

fn part_01() {
    let commands = get_commands();
    let mut collected: HashSet<u32> = HashSet::new();
    let mut chain: Vec<Command> = vec![];
    collect(&commands, &mut collected, &mut chain);

    let mut total = 0;
    for n in collected {
        total += n;
    }
    println!("{total}");
}

fn insert_next(value: &String, visited: &mut HashSet<String>, commands: &Vec<Command>) {
    for c in commands {
        let result = c.apply(&value);
        if !visited.contains(&result) {
            visited.insert(result.clone());
            insert_next(&result, visited, commands);
        }
    }
}

fn build_graph(nodes: &mut HashSet<String>, commands: &Vec<Command>) {
    let mut root = String::from("0");
    insert_next(&mut root, nodes, commands);
}

fn part_02() {
    let commands = get_commands();
    let mut collected: HashSet<String> = HashSet::new();
    build_graph(&mut collected, &commands);

    let mut total = 0;
    for n in collected {
        total += parse_int(&n);
    }
    println!("{total}");
}

pub fn solve() {
    part_01();
    part_02();
}
