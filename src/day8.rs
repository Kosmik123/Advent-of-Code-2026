

pub fn run(input: &str)
{
    let lines = input.lines().collect::<Vec<&str>>();
    let (_, seed) = lines[0].split_once(':').unwrap();
    let (_, start) = lines[1].split_once(':').unwrap();
    let (_, length) = lines[2].split_once(':').unwrap();

    let seed = &mut seed.trim().to_string();
    let start = start.trim().parse::<usize>().unwrap() - 1;
    let length = length.trim().parse::<usize>().unwrap();
    let password_end = (start + length);

    let mut step = 1;
    
    while seed.len() < password_end 
    {
        step_generation(seed, step);
        step += 1;
    }

    let password = &seed[start..password_end];
    println!("{password}");
}


fn step_generation(seed: &mut String, step: usize)
{
    for i in ((step-1)..((2*step) - 1)).rev()
    {
        let c = seed.as_bytes()[i] as char;
        seed.push(c);
    }
}

