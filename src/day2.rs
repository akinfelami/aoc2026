use std::{
    collections::HashMap,
    fs::{self},
};

use crate::Solution;

pub struct Day2;

const MTRX: [[i32; 6]; 6] = [
    [6, 1, 2, 3, 4, 5],
    [5, 6, 1, 2, 3, 4],
    [4, 5, 6, 1, 2, 3],
    [3, 4, 5, 6, 1, 2],
    [2, 3, 4, 5, 6, 1],
    [1, 2, 3, 4, 5, 6],
];

impl Solution for Day2 {
    fn part1(&self) -> String {
        let idx: HashMap<char, usize> = "roygbv".chars().enumerate().map(|(i, c)| (c, i)).collect();
        let contents = fs::read_to_string("input.txt").unwrap();
        let contents = contents.trim();
        return std::iter::once('r')
            .chain(contents.chars())
            .zip(contents.chars())
            .map(|(a, b)| (idx[&a], idx[&b]))
            .map(|(i, j)| MTRX[i][j])
            .sum::<i32>()
            .to_string();
    }

    fn part2(&self) -> String {
        let idx: HashMap<char, usize> = "roygbv".chars().enumerate().map(|(i, c)| (c, i)).collect();
        let contents = fs::read_to_string("input.txt").unwrap();
        let contents = contents.trim();

        let order = ['r', 'v', 'b', 'g', 'y', 'o'];
        let mut new_contents: Vec<char> = Vec::new();
        for ch in order {
            let reps: Vec<char> = contents.chars().filter(|&c| c == ch).collect();
            new_contents.extend(reps);
        }

        return std::iter::once('r')
            .chain(new_contents.iter().copied())
            .zip(new_contents.iter().copied())
            .map(|(a, b)| (idx[&a], idx[&b]))
            .map(|(i, j)| MTRX[i][j])
            .sum::<i32>()
            .to_string();
    }
}
