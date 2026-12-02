use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let day: u8 = args[0].parse().expect("day number");
    let part: u8 = args[1].parse().expect("part number (1 or 2)");

    let solution = aoc2026::get_day(day);
    let answer = match part {
        1 => solution.part1(),
        2 => solution.part2(),
        _ => panic!("part must be 1 or 2"),
    };

    println!("{answer}");
}

