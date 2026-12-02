use core::panic;
use std::env;

mod day_01;
mod day_02;
mod utils;

fn main() {
    let args: Vec<String> = env::args().collect();
    let day = utils::parse_int(args.get(1).unwrap_or(&String::from("1")));

    println!("day {day}");

    match day {
        1 => day_01::solve(),
        2 => day_02::solve(),
        _ => panic!("invalid day {day}"),
    }
}
