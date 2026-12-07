use std::{fs::File, io::BufRead};

use crate::Solution;

pub struct Day4;

fn min_repeatable_pattern(line: &[char]) -> usize {
    let mut min = line.len();
    // println!("Checking line: {:?}", line);
    let mut min_found = false;
    for k in 1..line.len() {
        if min_found {
            return min;
        }
        let parts: Vec<String> = line.chunks(k).map(|c| c.iter().collect()).collect();
        // println!("Parts: {:?}", parts);
        let to_check = parts[0].clone();
        for j in 1..parts.len() {
            if !to_check.starts_with(&parts[j]) {
                min_found = false;
                min = line.len();
                break;
            } else {
                // println!("Found repeatable pattern: {}", to_check);
                min_found = true;
                min = to_check.len();
                // println!("New min pattern length: {}", min);
            }
        }
    }

    return min;
}

impl Solution for Day4 {
    fn part1(&self) -> String {
        let file = File::open("input.txt").unwrap();
        let reader = std::io::BufReader::new(file);
        let choices = ['r', 'o', 'y', 'g', 'b', 'v'];
        let mut result = 0;
        for line in reader.lines() {
            let line = line.unwrap().chars().collect::<Vec<char>>();
            let slots = line
                .iter()
                .enumerate()
                .filter(|(_, c)| **c == '?')
                .map(|(i, _)| i)
                .collect::<Vec<usize>>();

            fn fill(
                pos: usize,
                slots: &[usize],
                line: &mut Vec<char>,
                choices: &[char],
                min_pattern: &mut usize,
            ) {
                if pos == slots.len() {
                    let min = min_repeatable_pattern(line);
                    if min < *min_pattern {
                        *min_pattern = min;
                    }
                    return;
                }

                let idx = slots[pos];
                for &choice in choices {
                    line[idx] = choice;
                    fill(pos + 1, slots, line, choices, min_pattern);
                }
            }
            let mut min_pattern = line.len();
            fill(0, &slots, &mut line.clone(), &choices, &mut min_pattern);
            // println!("Min pattern length: {}", min_pattern);
            result += min_pattern;
        }

        return result.to_string();
    }

    fn part2(&self) -> String {
        let file = File::open("input.txt").unwrap();
        let reader = std::io::BufReader::new(file);
        let content = reader.lines().map(|l| l.unwrap()).collect::<String>();

        let line = content.chars().collect::<Vec<char>>();

        let mut min_num = line.len();

        for k in 1..line.len() {
            let parts: Vec<Vec<char>> = line.chunks(k).map(|c| c.to_vec()).collect();
            let mut transposed: Vec<Vec<char>> = Vec::new();
            for j in 0..parts[0].len() {
                let mut col = Vec::new();
                for row in &parts {
                    if let Some(&ch) = row.get(j) {
                        col.push(ch);
                    }
                }
                transposed.push(col);
            }

            let mut min_found = true;
            for tr in &transposed {
                let mut to_comp = tr[0];
                if to_comp == '?' {
                    for i in 1..tr.len() {
                        if tr[i] != '?' {
                            to_comp = tr[i];
                            break;
                        }
                    }
                }

                for i in 1..tr.len() {
                    if tr[i] != to_comp && tr[i] != '?' {
                        min_found = false;
                        break;
                    }
                }
            }
            if min_found {
                min_num = k;
                break;
            }
        }

        return min_num.to_string();
    }
}
