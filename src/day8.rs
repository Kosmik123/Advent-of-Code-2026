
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
    for i in ((step-1)..((2*step) - 1))
    {
        let c = seed.as_bytes()[i] as char;
        let c = char::from_digit(initial_seed.find(c).unwrap() as u32, 10).unwrap();
        seed.push(c);
    }
}

pub fn calculate_recent_sequence_length(index: usize)-> usize
{
    return inverse_termial(index - 1) + 1;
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
