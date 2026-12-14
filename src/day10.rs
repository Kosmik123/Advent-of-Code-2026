
use pathfinding::prelude::astar;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Pos(isize, isize);

pub fn run(input: &str)
{
    let newline = detect_newline_style(input).expect("No newlines!");
    let mut maps = Vec::<RobotMap>::new(); 
    for section in input.split(&newline)
    {
        let map = parse_section(section);
        maps.push(map);
    }
    
    let mut total = 1;
    for map in maps
    {
        let instr_count = solve_map(&map);
        println!("{}", instr_count);
        total *= instr_count;
    }
    println!("Product: {}", total);
}

fn detect_newline_style(text: &str) -> Option<String>
{
    if text.contains("\r\n\r\n") 
    {
        return Some(String::from("\r\n\r\n"));
    }
    else if text.contains("\n\n") 
    {
        return Some(String::from("\n\n"));
    }

    return None;
}

struct RobotMap
{
    passable: Vec<Vec<bool>>,   
    starts: Vec<Pos>,
    finishes: Vec<Pos>,
}

impl RobotMap
{
    pub fn height(&self) -> usize
    {
        return self.passable.len();
    }    

    pub fn width(&self) -> usize
    {
        return self.passable[0].len();
    }    

    pub fn can_pass(&self, x: isize, y: isize) -> bool
    {
        if x < 0 || y < 0
        {
            return false;
        }

        let y = y as usize;
        if y >= self.height()
        {
            return false;
        }
        
        let x = x as usize;
        let row = &self.passable[y];
        if x >= row.len()
        {
            return false;
        }

        let can_pass_ = row[x];
        println!("{x}, {y}, is passable: {can_pass_}");
        return can_pass_;
    }
}


fn parse_section(section: &str) -> RobotMap
{
    let mut map = Vec::<Vec<bool>>::new();
    let mut starts = Vec::<Pos>::new();
    let mut finishes = Vec::<Pos>::new();
    for (j, line) in section.lines().enumerate()
    {
        let mut map_line = Vec::<bool>::new();
        for (i, ch) in line.char_indices()
        {
            let x = i as isize;
            let y = j as isize;
            map_line.push(ch != '#');
            if ch == '@'
            {
                starts.push(Pos(x, y));
            }
            else if ch == 'S'
            {
                finishes.push(Pos(x, y));
            }
        }
        map.push(map_line);
    }
    return RobotMap { passable: map, starts, finishes };
}

fn solve_map(robot_map: &RobotMap) -> usize
{
    let mut total= 0;
    let len = robot_map.starts.len().min(robot_map.finishes.len());
    for i in 0..len
    {
        let start = &robot_map.starts[i];
        let finish = &robot_map.finishes[i];

        let heuristic = |pos: &Pos|
        {
            let dist =((pos.0 - finish.0).abs() + (pos.1 - finish.1).abs()) as usize;
            println!("Dist between ({}, {}) and ({},{}) is {}", pos.0, pos.1, finish.0, finish.1, dist);
            return dist;
        };

        let get_neighbours = |pos: &Pos| 
        {
            return get_neighbours(robot_map, pos.0, pos.1);
        };
        
        let success = |pos: &Pos| 
        {
            return pos.0 == finish.0 && pos.1 == finish.1;
        };

        let path = astar(
            start,
            get_neighbours,
            heuristic,
            success);

        if path.is_none() == false
        {
            println!("Path {:?}", path);
            total += path.unwrap().0.len() - 1;
        }
    }
    return total;
}

fn get_neighbours(robot_map: &RobotMap, x: isize, y: isize) -> impl Iterator<Item = (Pos, usize)>
{
    let array = [
        (robot_map.can_pass(x - 1, y)).then(|| Pos(x - 1, y)),
        (robot_map.can_pass(x + 1, y)).then(|| Pos(x + 1, y)),
        (robot_map.can_pass(x, y - 1)).then(|| Pos(x, y - 1)),
        (robot_map.can_pass(x, y + 1)).then(|| Pos(x, y + 1)),
    ];
    let iter = array.into_iter();
    let flat = iter.flatten();
    println!("({}, {}) has {} neighbours", x, y, flat.clone().count());
    return flat.map(|p| (p, 1));
}
