#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verbosity
{
    None,
    Squares,
    NotSquares,
    Both,
}

pub fn count_squares(input: &str, include_skewed: bool, verbose: Verbosity)
{
    let grid = input.lines().collect::<Vec<&str>>();
    let height = grid.len();
    let width = grid[0].len();

    let is_tree_u = |x: usize, y: usize|
    {
        if x >= width || y >= height 
        {
            return false;
        }
        return grid[y].as_bytes()[x] == b'#';
    };

    let is_tree = |x: isize, y: isize|
    {
        if x < 0 || y < 0
        {
            return false;
        }
        return is_tree_u(x as usize, y as usize);
    };

    let find_squares_grid_aligned = |origin_x: usize, origin_y: usize | 
    {
        let mut count = 0;
        let max_x_offset = width - origin_x - 1;
        let max_y_offset = height - origin_y - 1;
        let max_offset = max_x_offset.min(max_y_offset);

        for offset in 1..=max_offset
        {
            if is_tree_u(origin_x + offset, origin_y) && is_tree_u(origin_x, origin_y + offset) && is_tree_u(origin_x + offset, origin_y + offset)
            {
                if verbose == Verbosity::Squares || verbose == Verbosity::Both
                {
                    println!("Tree ({origin_x}, {origin_y}), with offset={offset} is square");
                }
                count += 1;
            }
            else 
            {
                if verbose == Verbosity::NotSquares || verbose == Verbosity::Both
                {
                    println!("Tree ({origin_x}, {origin_y}), with offset={offset} is NOT square");
                }
            }
        }
        return count;
    };
    
    
    let find_squares_including_skewed = |origin_x: usize, origin_y: usize| 
    {
        let mut count = 0;
        let max_x_offset1 = width - origin_x - 1;
        let max_y_offset1 = height - origin_y - 1;
        let max_offset1 = width.max(height) as isize;

        let offset2_start = -(origin_x as isize);
        let offset2_end = origin_y as isize;

        let origin_x = origin_x as isize;
        let origin_y = origin_y as isize;


        for primary_offset in 1..max_offset1
        {
            for secondary_offset in 0..=primary_offset
            {
                if is_tree(origin_x + primary_offset, origin_y - secondary_offset) &&
                    is_tree(origin_x + secondary_offset, origin_y + primary_offset) && 
                     is_tree(origin_x + secondary_offset + primary_offset, origin_y - secondary_offset + primary_offset)
                {
                    if verbose == Verbosity::Squares || verbose == Verbosity::Both
                    {
                        println!("Tree ({origin_x}, {origin_y}), with primary={primary_offset}, secondary={secondary_offset} is square");
                    }
                    count += 1;
                }
                else if verbose == Verbosity::NotSquares || verbose == Verbosity::Both
                {
                    println!("Tree ({origin_x}, {origin_y}), with primary={primary_offset}, secondary={secondary_offset} is NOT square");
                }
            }
        }
        return count;
    };
    
    let mut total_count = 0;

    let find_squares: &dyn Fn(usize, usize) -> usize = if include_skewed {&find_squares_including_skewed} else {&find_squares_grid_aligned};
    for row in 0..height
    {
        for col in 0..width
        {
            if is_tree_u(col, row) 
            {
                total_count += find_squares(col, row);
            }
        }
    }

    println!("Total tree-squares {}: {total_count}", if include_skewed {"including skewed"} else {"grid-aligned"});
}


