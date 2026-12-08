pub trait Solution {
    fn part1(&self) -> String;
    fn part2(&self) -> String;
}

macro_rules! days {
    ($($num:literal => $mod:ident => $ty:ident),* $(,)?) => {
        $(pub mod $mod;)*

        pub fn get_day(day: u8) -> &'static dyn Solution {
            match day {
                $($num => &$mod::$ty,)*
                _ => panic!("day {day} not implemented"),
            }
        }
    };
}

days!(
    1 => day1 => Day1,
    2 => day2 => Day2,
    3 => day3 => Day3,
    4 => day4 => Day4,
    5 => day5 => Day5,
);
