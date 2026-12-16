use std::fs;

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day7;
mod day8;

mod day10;
mod day11;

fn load_input(day: u8) -> String
{
    let content = fs::read_to_string(format!("input/day{day}.txt"))
        .expect("Failed to read file!");
    return content;
}

fn main()
{
    let day = 11;
    let input = load_input(day);

    // Test
    let location = day11::run(&input, 2026);

    if day == 0
    {
        assert_eq!(location, 3545);
    }

    println!("{location}");
}
