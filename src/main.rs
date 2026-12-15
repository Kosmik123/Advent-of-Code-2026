use std::fs;

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day7;
mod day8;

mod day10;

fn load_input(day: u8) -> String
{
    let content = fs::read_to_string(format!("input/day{day}.txt"))
        .expect("Failed to read file!");
    return content;
}

fn main()
{
    let day = 10;
    let input = load_input(day);
    let instr_mult = day10::run(&input, true);
    assert!(day != 10 || instr_mult == 39055785984);
}
