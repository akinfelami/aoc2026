pub mod day1;

pub trait Solution {
    fn part1(&self) -> String;
    fn part2(&self) -> String;
}

pub fn get_day(day: u8) -> &'static dyn Solution {
    match day {
        1 => &day1::Day1,
        _ => panic!("day {day} not implemented"),
    }
}
