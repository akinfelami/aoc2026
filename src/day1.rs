use std::{cmp::Reverse, collections::HashMap, fs::File, io::BufRead};

use crate::Solution;

pub struct Day1;

impl Solution for Day1 {
    fn part1(&self) -> String {
        let mut map = HashMap::new();
        let file = File::open("input.txt").unwrap();
        let reader = std::io::BufReader::new(file);

        for line in reader.lines() {
            map.entry(line.unwrap())
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }

        let mut sorted: Vec<_> = map.iter().collect();
        sorted.sort_by_key(|entry| Reverse(entry.1));
        return sorted[0..3]
            .iter()
            .map(|f| f.0.parse::<i64>().unwrap())
            .product::<i64>()
            .to_string();
    }

    fn part2(&self) -> String {
        let mut map = HashMap::new();
        let file = File::open("input.txt").unwrap();
        let reader = std::io::BufReader::new(file);

        for line in reader.lines() {
            map.entry(line.unwrap())
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }

        let mut sorted: Vec<_> = map.iter().collect();
        sorted.sort_by_key(|entry| entry.1);
        return sorted[0..3]
            .iter()
            .map(|f| f.0.parse::<i64>().unwrap())
            .product::<i64>()
            .to_string();
    }
}
