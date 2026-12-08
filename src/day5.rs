use std::{collections::HashMap, fs};

use regex::Regex;

use crate::{Solution, day5::Op::Append};

pub struct Day5;
enum Op {
    Append(i64),
    Mul(usize),
    Div(usize),
    Replace(i64, i64),
    Oct,
    Bksp,
}

fn perform_op(op: Op, num: i64) -> i64 {
    match op {
        Append(val) => {
            if num == 0 {
                return val;
            } else {
                return (num.to_string() + val.to_string().as_str())
                    .parse::<i64>()
                    .unwrap();
            }
        }
        Op::Mul(val) => num * val as i64,
        Op::Div(val) => num / val as i64,
        Op::Replace(before, after) => {
            let bf = before.to_string().chars().next().unwrap();
            let af = after.to_string().chars().next().unwrap();
            return num
                .to_string()
                .chars()
                .map(|c| if c == bf { af } else { c })
                .collect::<String>()
                .parse::<i64>()
                .unwrap();
        }
        Op::Oct => {
            let mut octal = 0;
            let mut place = 1;
            let mut num = num.clone();
            while num != 0 {
                octal += (num % 8) * place;
                num /= 8;
                place *= 10;
            }
            return octal;
        }
        Op::Bksp => {
            let mut val = num.to_string();
            if val.len() == 1 {
                return 0;
            }
            val.pop();
            return val.parse::<i64>().unwrap();
        }
    }
}

fn compute(combo: &Vec<String>) -> Option<i64> {
    let num_re = Regex::new(r"^[0-9]$").unwrap();
    let mul_re = Regex::new(r"^\*[0-9]$").unwrap();
    let div_re = Regex::new(r"^\/[0-9]$").unwrap();
    let rep_re = Regex::new(r"^[0-9]->[0-9]$").unwrap();

    let mut res = 0;

    for i in 0..combo.len() {
        let pattern = combo[i].clone();
        let pattern = pattern.strip_prefix("[").unwrap();
        let pattern = pattern.strip_suffix("]").unwrap();
        let op = if num_re.is_match(&pattern) {
            Op::Append(pattern.parse::<i64>().unwrap())
        } else if mul_re.is_match(&pattern) {
            let pattern = pattern.strip_prefix("*").unwrap();
            Op::Mul(pattern.parse::<usize>().unwrap())
        } else if div_re.is_match(&pattern) {
            let pattern = pattern.strip_prefix("/").unwrap();
            Op::Div(pattern.parse::<usize>().unwrap())
        } else if rep_re.is_match(&pattern) {
            let parts = pattern.split("->").collect::<Vec<&str>>();
            Op::Replace(
                parts[0].parse::<i64>().unwrap(),
                parts[1].parse::<i64>().unwrap(),
            )
        } else if pattern == "oct" {
            Op::Oct
        } else if pattern == "bksp" {
            Op::Bksp
        } else {
            panic!("Unknown operation: {}", pattern);
        };
        let interm = perform_op(op, res);
        if interm.to_string().len() > 4 {
            // println!(
            //     "Skipping combo {:?} because intermediate result {} has more than 4 digits",
            //     combo, interm
            // );
            // if it is the last entry means we can stop
            if i == combo.len() - 1 {
                return None;
            }
            continue;
        }
        res = interm;
    }
    return Some(res);
}

impl Solution for Day5 {
    fn part1(&self) -> String {
        let contents = fs::read_to_string("input.txt").unwrap();
        println!("Contents: {}", contents);
        let ops = contents
            .split_whitespace()
            .map(str::to_string)
            .collect::<Vec<String>>();
        let num_re = Regex::new(r"^[0-9]$").unwrap();
        let mul_re = Regex::new(r"^\*[0-9]$").unwrap();
        let div_re = Regex::new(r"^\/[0-9]$").unwrap();
        let rep_re = Regex::new(r"^[0-9]->[0-9]$").unwrap();

        println!("Ops: {:?}", ops);
        fn generate(
            ops: &Vec<String>,
            _: usize,
            curr: &mut Vec<String>,
            res: &mut Vec<Vec<String>>,
        ) {
            if curr.len() > 0 {
                res.push(curr.clone());
            }
            if curr.len() == 3 {
                return;
            }

            for i in 0..ops.len() {
                curr.push(ops[i].clone());
                generate(ops, i, curr, res);
                curr.pop();
            }
        }

        let mut result = Vec::new();
        let mut curr = Vec::new();
        generate(&ops, 0, &mut curr, &mut result);

        let mut final_map = HashMap::new();
        for combo in &result {
            let mut res = 0;
            // println!("Combo {:?}", combo);
            for pattern in combo {
                let pattern = pattern.strip_prefix("[").unwrap();
                let pattern = pattern.strip_suffix("]").unwrap();
                let op = if num_re.is_match(&pattern) {
                    Op::Append(pattern.parse::<i64>().unwrap())
                } else if mul_re.is_match(&pattern) {
                    let pattern = pattern.strip_prefix("*").unwrap();
                    Op::Mul(pattern.parse::<usize>().unwrap())
                } else if div_re.is_match(&pattern) {
                    let pattern = pattern.strip_prefix("/").unwrap();
                    Op::Div(pattern.parse::<usize>().unwrap())
                } else if rep_re.is_match(&pattern) {
                    let parts = pattern.split("->").collect::<Vec<&str>>();
                    Op::Replace(
                        parts[0].parse::<i64>().unwrap(),
                        parts[1].parse::<i64>().unwrap(),
                    )
                } else if pattern == "oct" {
                    Op::Oct
                } else if pattern == "bksp" {
                    Op::Bksp
                } else {
                    panic!("Unknown operation: {}", pattern);
                };
                res = perform_op(op, res);
            }

            final_map.insert(res, combo);
        }

        let keys = final_map.keys().collect::<Vec<&i64>>();

        let total: i64 = keys.into_iter().copied().sum();

        return total.to_string();
    }

    fn part2(&self) -> String {
        let contents = fs::read_to_string("input.txt").unwrap();
        println!("Contents: {}", contents);
        let ops = contents
            .split_whitespace()
            .map(str::to_string)
            .collect::<Vec<String>>();

        println!("Ops: {:?}", ops);
        fn generate(
            ops: &Vec<String>,
            _: usize,
            curr: &mut Vec<String>,
            res: &mut Vec<Vec<String>>,
            final_map: &mut HashMap<i64, Vec<String>>,
        ) {
            if curr.len() > 0 {
                res.push(curr.clone());
            }

            // println!("Curr: {:?}", curr);
            match compute(curr) {
                Some(res) => {
                    if final_map.contains_key(&res) {
                        // println!("Key: {} already exists with value", res);
                        return;
                    }
                    final_map.insert(res, curr.clone());
                }
                None => return,
            }

            for i in 0..ops.len() {
                curr.push(ops[i].clone());
                generate(ops, i, curr, res, final_map);
                curr.pop();
            }
        }

        let mut result = Vec::new();
        let mut curr = Vec::new();
        let mut final_map = HashMap::new();
        generate(&ops, 0, &mut curr, &mut result, &mut final_map);

        let keys = final_map.keys().collect::<Vec<&i64>>();
        // for key in keys {
        //     // println!("{}: {:?}", key, final_map.get(key).unwrap());
        // }

        let total: i64 = keys.into_iter().copied().sum();

        return total.to_string();
    }
}
