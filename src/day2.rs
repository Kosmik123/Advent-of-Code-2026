use std::vec;

const ORDER: &str = "roygbv";

pub fn run1(input: &str)
{
    let start = 'r';

    let mut current = start;

    let mut path_len = 0;
    for c in input.chars()
    {
        let current_idx = ORDER.find(current).expect("Current char is wrong!");
        let mut target_idx = ORDER.find(c).expect("Target char is wrong!");
        if target_idx <= current_idx
        {
            target_idx += ORDER.len();
        }
        let steps_count = target_idx - current_idx;
        path_len += steps_count;
        current = c;
    }

    println!("Total path length is {}", path_len);
}


pub fn run2(input: &str)
{
    let mut color_counts:[i32; ORDER.len()] = [0; ORDER.len()];  
    for c in input.chars()
    {
        let idx = ORDER.find(c).expect("Target char is wrong!");
        color_counts[idx] += 1;
    }

    let order_len = ORDER.len() as i32;
    let mut max_length:i32 = (order_len - 1) * (order_len - 1); // pass between colors
    max_length += order_len; // first enter from starting position
    for cc in color_counts.iter()
    {
        max_length += (cc - 1) * order_len; // pass between same color fields 
    }

    println!("Max length is {max_length}");
}
