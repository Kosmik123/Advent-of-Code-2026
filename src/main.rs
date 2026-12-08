use std::fs;
mod day1;
mod day2;
mod day3;
mod day4;

fn load_input(day: u8) -> String
{
    let content = fs::read_to_string(format!("input/day{day}.txt")).expect("Failed to read file!");
    return content;
}


fn main()
{
    let input = load_input(4);
    let count = day4::count_instructions_for_whole_barcode(&input);
    println!("Total count: {count}");
}
