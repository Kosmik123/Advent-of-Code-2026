use std::fs;

mod day2;

fn main()
{
    //day1::run_test();
    let input = fs::read_to_string("input/day2.txt").expect("Failed to read file!");
    day2::run2(&input);
}
