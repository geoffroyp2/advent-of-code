use std::vec;

use crate::utils;

fn parse_int(input: &str) -> usize {
    u32::from_str_radix(&input, 10).unwrap() as usize
}

fn get_pw(seed: &str, start: usize, length: usize) -> String {
    println!("seed: {seed}, start: {start}, length: {length}");
    let mut pwd: Vec<char> = vec![];

    // di = (k²+3k-4)/2 - ai
    // k = floor((1+sqrt(1+8ai))/2)

    let startf = start as f64 - 1.;
    let len = seed.len() as f64;

    for i in 0..length {
        let ifl = i as f64;

        let mut idx = startf + ifl;
        while idx >= len {
            let ai = idx - len;
            let k = f64::floor((1. + f64::sqrt(1. + 8. * ai)) / 2.);
            let next = (k * k + 3. * k - 4.) / 2. - ai;
            idx = next;
        }
        pwd.push(seed.chars().nth(idx as usize).unwrap());
    }

    pwd.iter().collect()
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

/*

Let a be the char at index ai:

ai is part of block k where
* k = floor((1+sqrt(1+8ai))/2) (From A)

Let b be the first char of k

Index bi of b is
* bi = k(k-1)/2 (From C)

Value of b is the value of the char c at idx ci
* ci = 2(k-1) (From B)

Value of a is the value of char d at idx di
* di = ci - ai + bi (From B)

So (From D), the char at idx ai has the value of the char at idx di such that
* di = (k²+3k-4)/2 - ai
* k = floor((1+sqrt(1+8ai))/2)


--------------------------------------------------------------------------------
(A)

End string is
[seed][len_1][len_2][len_3](...)[len_n] (with len_n >= start+length)

blocks of len_x have increasing length (1,2,3,...,n)

let A be the [len_1][len_2][len_3](...)[len_n] portion
the total length up to the len_k block is [k(k+1) / 2]

for a char c of idx i, of the final string, its index follows  [k(k-1)/2 < i < k(k+1)/2] where k is the block containing c

Left inequality:
k(k-1)/2 < i
(k²-k)/2 - i < 0
(1/2)k² - (1/2)k - i < 0
k² - k - 2i < 0

Root for k:
D = 1+8i
k=(-1+sqrt(1+8i))/2 (only positive root because k>0)

So k > (-1+sqrt(1+8i))/2

From right inequality:
k < (1+sqrt(1+8i))/2

The 2 bounds are 1 appart
(1+sqrt(1+8i))/2 = (-1+sqrt(1+8i))/2 + 1

So k must be the only integer between the 2 bounds (unless the bounds are integers as well)
So k is the floor value of the upper bound

-> k = floor((1+sqrt(1+8i))/2)

--------------------------------------------------------------------------------
(B)

                          1      111     11111
01234 0 21 432 6543 87654 098765 2109876 43210987
abcde a cb edc caed ebcae cdebca accdebc deaccdeb bedeaccde acbedeaccd ceacbedeacc
12345 6 78 901 2345 97890 123456 7890123 45678901 234567890 1234567890 12345678901
            11 1111 11112 222222 2223333 33333344 444444445 5555555556 66666666677


--------------------------------------------------------------------------------
(C)

For the block k

Length is k
total amount of characters (including k) is [k(k+1) / 2]
first char is at idx i = k(k-1)/2

--------------------------------------------------------------------------------
(D)

d = c - a + b
b = k(k-1)/2
c = 2(k-1)


k = floor((1+sqrt(1+8a))/2)

d = 2(k-1) - a + k(k-1)/2
d=(k²+3k-4)/2 - a

*/
