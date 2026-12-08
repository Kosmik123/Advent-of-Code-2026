use std::fs;

mod day1;
mod day2;
mod day3;

fn load_input(day: u8) -> String
{
    let content = fs::read_to_string(format!("input/day{day}.txt")).expect("Failed to read file!");
    return content;
}


fn main()
{
    let input = load_input(3);
    day3::count_squares(&input, true, day3::Verbosity::Squares);
    //day1::run_test();

}
