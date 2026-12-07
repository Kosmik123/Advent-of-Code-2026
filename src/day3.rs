const TREE_SYMBOL: char = '#';

pub fn count_squares(input: &str)
{
    let grid = input.lines().collect::<Vec<&str>>();
    let height = grid.len();
    let width = grid[0].len();
    
    let is_tree = |x: usize, y: usize|
    {
        return grid[y].as_bytes()[x] == b'#';
    };

    let find_squares = |origin_x: usize, origin_y: usize| 
    {
        let mut count = 0;
        let max_x_offset = width - origin_x - 1;
        let max_y_offset = height - origin_y - 1;
        let max_offset = max_x_offset.min(max_y_offset);

        for offset in 1..=max_offset
        {
            if is_tree(origin_x, origin_y + offset) && is_tree(origin_x + offset, origin_y) && is_tree(origin_x + offset, origin_y + offset)
            {
                count += 1;
            }
        }
        return count;
    };
    let mut total_count = 0;
    
    for row in 0..height
    {
        for col in 0..width
        {
            if is_tree(col, row) 
            {
                total_count += find_squares(col, row);
            }
        }
    }

    println!("Total tree-squares: {total_count}");
}
