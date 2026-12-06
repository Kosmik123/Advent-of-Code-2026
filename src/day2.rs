pub fn run(input: &str)
{
    let order = "roygbv";
    let start = 'r';

    let mut current = start;

    let mut path_len = 0;
    for c in input.chars()
    {
        let current_idx = order.find(current).expect("Current char is wrong!");
        let mut target_idx = order.find(c).expect("Target char is wrong!");
        if target_idx <= current_idx
        {
            target_idx += order.len();
        }
        let steps_count = target_idx - current_idx;
        path_len += steps_count;
        current = c;
    }

    println!("Total path length is {}", path_len);
}
