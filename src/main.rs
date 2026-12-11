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

    let seed_len = 5;
    let index_after_seed_len = 6;
    let real_index = index_after_seed_len + seed_len;
    let seq_len = day8::calculate_recent_sequence_length(index_after_seed_len);
    let seq_lower = day8::termial(seq_len - 1) + seed_len;
    let seq_higher = day8::termial(seq_len) - 1 + seed_len;

    println!("Bazowy seed ma długość {seed_len}");
    println!("Index {} został dodany w sekwencji o długości {}, od {} do {}",
        real_index, seq_len, seq_lower, seq_higher);
    println!("Sekwencja ta pobiera wartości z pozycji od {} do {}",
        seq_len - 1, 2*(seq_len-1));

    let index_in_seq = seq_higher - real_index;
    println!("Zatem element {} jest na pozycji {} w sekwencji.", real_index, index_in_seq);
    println!("Więc pobiera on wartość z pozycji {}", seq_len - 1 + index_in_seq);  


    println!();
    println!("TEST");

    let seed = "01234";
    for i in 0..100
    {
        let c= day8::get_nth_character(seed, i);
        println!("{}: {}", i, c);
    }

    //println!("{}", day8::termial(14142135));
    //println!("{}", day8::termial(14142136));
}
