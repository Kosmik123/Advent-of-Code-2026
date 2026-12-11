use std::ptr::read_unaligned;


pub fn run(input: &str, offset: usize)
{
    let lines = input.lines().collect::<Vec<&str>>();
    let (_, seed) = lines[0].split_once(':').unwrap();
    let (_, start) = lines[1].split_once(':').unwrap();
    let (_, length) = lines[2].split_once(':').unwrap();

    let initial_seed = seed.trim().to_string();
    let start = start.trim().parse::<usize>().unwrap() - 1 + offset;
    let length = length.trim().parse::<usize>().unwrap();
    let password_end = start + length;

    let seed = &mut initial_seed.to_string();
    let mut step = 1;
    while seed.len() < password_end 
    {
        step_generation(seed, step, &initial_seed);

        println!("Step: {}, len: {}", step, seed.len());
        step += 1;
    }

    let password = &seed[start..password_end];
    
    for (i, c) in password.char_indices()
    {
        let (index, _) = i.overflowing_sub(initial_seed.len());
        println!("{} ({}): {}", i, index, c);
    }
    println!("{password}");
}

pub fn test_termials()
{
    for i in 1..1000
    {
        println!("{}: {}", i, calculate_recent_sequence_length(i));
    }
}

fn step_generation(seed: &mut String, step: usize, initial_seed: &str)
{
    for i in ((step-1)..((2*step) - 1)).rev()
    {
        let c = seed.as_bytes()[i] as char;
        let c = char::from_digit(initial_seed.find(c).unwrap() as u32, 10).unwrap();
        seed.push(c);
    }
}

pub fn calculate_recent_sequence_length(index: usize)-> usize
{
    return inverse_termial(index) + 1;
}

pub fn termial(n: usize) -> usize
{
    return n * (n + 1) / 2;
}

pub fn inverse_termial(termial: usize) -> usize
{
    let sqrt = f64::sqrt(8.0 * (termial as f64) + 1.0);
    let n = (sqrt - 1.0) / 2.0;
    return n as usize;
}


pub fn get_nth_character(seed: &str, index: usize) -> char
{   
    let seed_len =  seed.len();
    if index < seed_len
    {
        return seed.as_bytes()[index] as char;
    }

    let index_after_seed_len = index - seed_len;
    let seq_len = calculate_recent_sequence_length(index_after_seed_len);
    let seq_higher = termial(seq_len) - 1 + seed_len;
    let index_in_seq = seq_higher - index;
    let source_index = seq_len - 1 + index_in_seq;

    return get_nth_character(seed, source_index);
}