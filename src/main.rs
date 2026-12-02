use std::env;
use std::fs;
use std::path::Path;

fn scaffold_day(day: u8) {
    let file_path = format!("src/day{day}.rs");
    assert!(
        !Path::new(&file_path).exists(),
        "{file_path} already exists"
    );

    let template = format!(
        "\
use crate::Solution;

pub struct Day{day};

impl Solution for Day{day} {{
    fn part1(&self) -> String {{
        todo!()
    }}

    fn part2(&self) -> String {{
        todo!()
    }}
}}
"
    );
    fs::write(&file_path, template).expect("failed to write day file");

    let lib_path = "src/lib.rs";
    let mut lib = fs::read_to_string(lib_path).expect("failed to read src/lib.rs");
    let entry = format!("    {day} => day{day} => Day{day},");
    if !lib.contains(&entry) {
        let idx = lib
            .rfind("\n);")
            .expect("could not find days! macro in src/lib.rs");
        lib.insert_str(idx, &format!("\n{entry}"));
        fs::write(lib_path, lib).expect("failed to update src/lib.rs");
    }

    println!("Created {file_path} and registered Day{day} in {lib_path}");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args[0] == "new" {
        let day: u8 = args[1].parse().expect("day number");
        scaffold_day(day);
        return;
    }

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
