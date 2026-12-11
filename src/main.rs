use std::fs;

mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day7;
mod day8;

fn load_input(day: u8) -> String
{
    let content = fs::read_to_string(format!("input/day{day}.txt")).expect("Failed to read file!");
    return content;
}


fn main()
{
    let input = load_input(0);
    //day8::run(&input, 0);
    //day8::test_termials();
    
    let offset: usize = 100000000000000;


    let number_index = 4;
    let seq_len = day8::calculate_recent_sequence_length(number_index + 1);
    let seq_lower = day8::termial(seq_len - 1);
    let seq_higher = day8::termial(seq_len) - 1;
    println!("Index {} został dodany w sekwencji o długości {}, od {} do {}",
        number_index, seq_len, seq_lower, seq_higher);

    
    //println!("{}", day8::termial(14142135));
    //println!("{}", day8::termial(14142136));
}
