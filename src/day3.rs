use std::{fs::File, io::BufRead};

use crate::Solution;

pub struct Day3;

impl Solution for Day3 {
    fn part1(&self) -> String {
        let mut result = 0;
        let mut grid: Vec<Vec<char>> = Vec::new();
        let file = File::open("input.txt").unwrap();
        let reader = std::io::BufReader::new(file);
        for line in reader.lines() {
            grid.push(line.unwrap().chars().collect());
        }

        let in_bound = |r: usize, c: usize| r < grid.len() && c < grid[0].len();
        let is_square = |r: usize, c: usize, pt: usize| {
            in_bound(r + pt, c)
                && grid[r + pt][c] == '#'
                && in_bound(r + pt, c + pt)
                && grid[r + pt][c + pt] == '#'
        };

        for k in 0..grid.len() {
            for j in 0..grid[k].len() {
                if grid[k][j] != '#' {
                    continue;
                }

                for i in (j + 1)..grid[k].len() {
                    if grid[k][i] == '#' && is_square(k, j, i - j) {
                        result += 1;
                    }
                }
            }
        }
        return result.to_string();
    }

    fn part2(&self) -> String {
        let mut result = 0;
        let mut grid: Vec<Vec<char>> = Vec::new();
        let file = File::open("input.txt").unwrap();
        let reader = std::io::BufReader::new(file);
        for line in reader.lines() {
            grid.push(line.unwrap().chars().collect());
        }

        let mut hashes = Vec::new();

        for k in 0..grid.len() {
            for j in 0..grid[k].len() {
                if grid[k][j] == '#' {
                    hashes.push((k as i32, j as i32));
                }
            }
        }

        for k in 0..hashes.len() {
            for j in 0..hashes.len() {
                if k == j {
                    continue;
                }
                let dr = hashes[j].0 - hashes[k].0;
                let dc = hashes[j].1 - hashes[k].1;

                let p3 = (hashes[k].0 + (-dc), hashes[k].1 + dr);
                let p4 = (hashes[j].0 + (-dc), hashes[j].1 + dr);
                if hashes.contains(&p3) && hashes.contains(&p4) {
                    result += 1;
                }
            }
        }
        result = result / 4;
        return result.to_string();
    }
}
