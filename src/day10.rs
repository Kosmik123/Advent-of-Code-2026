
use pathfinding::prelude::astar;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Pos
{
    x: isize,
    y: isize
}

pub fn run(input: &str, multi: bool) -> usize
{
    let maps = parse_robot_maps(input);
    
    let mut total = 1;
    for map in maps
    {
        let instr_count = if multi {solve_map_for_multi_robots(&map)} else{solve_map_for_single_robots(&map)};
        println!("{}", instr_count);
        total *= instr_count;
    }
    println!("Product: {}", total);
    return total;
}

pub fn detect_newline_style(text: &str) -> Option<String>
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

fn parse_robot_maps(input: &str) -> Vec<RobotMap>
{
    let mut maps = Vec::<RobotMap>::new(); 
    
    let newline = detect_newline_style(input);
    if newline.is_some()
    {
        let newline = newline.unwrap();
        for section in input.split(&newline)
        {
            let map = parse_section(section);
            maps.push(map);
        }
    }
    else
    {
        let map = parse_section(input); 
        maps.push(map);
    }

    return maps;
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
        return can_pass_;
    }

    pub fn move_on_map(&self, pos: &Pos, move_amount: &Pos) -> Pos
    {
        let target = Pos {
            x: pos.x + move_amount.x,
            y: pos.y + move_amount.y
        };

        return if self.can_pass(target.x, target.y) {target} else {*pos};        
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
                starts.push(Pos{x, y});
            }
            else if ch == 'S'
            {
                finishes.push(Pos{x, y});
            }
        }
        map.push(map_line);
    }
    return RobotMap { passable: map, starts, finishes };
}

fn solve_map_for_single_robots(robot_map: &RobotMap) -> usize
{
    let mut total= 0;
    let len = robot_map.starts.len().min(robot_map.finishes.len());
    for i in 0..len
    {
        let start = &robot_map.starts[i];
        let finish = &robot_map.finishes[i];

        let heuristic = |pos: &Pos|
        {
            return manhattan_distance(pos, finish);
        };

        let successors = |pos: &Pos| 
        {
            return get_neighbours_single(robot_map, pos.x, pos.y);
        };
        
        let success = |pos: &Pos| 
        {
            return pos == finish;
        };

        let path = astar(
            start,
            successors,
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

fn get_neighbours_single(robot_map: &RobotMap, x: isize, y: isize) -> impl Iterator<Item = (Pos, usize)>
{
    let array = [
        (robot_map.can_pass(x - 1, y)).then(|| Pos{x: x - 1, y: y}),
        (robot_map.can_pass(x + 1, y)).then(|| Pos{x: x + 1, y: y}),
        (robot_map.can_pass(x, y - 1)).then(|| Pos{x: x, y: y - 1}),
        (robot_map.can_pass(x, y + 1)).then(|| Pos{x: x, y: y + 1}),
    ];
    let iter = array.into_iter();
    let flat = iter.flatten();
    //println!("({}, {}) has {} neighbours", x, y, flat.clone().count());
    return flat.map(|p| (p, 1));
}

fn manhattan_distance(lhs: &Pos, rhs: &Pos) -> usize
{
    return ((lhs.x - rhs.x).abs() + (lhs.y - rhs.y).abs()) as usize;
}

fn solve_map_for_multi_robots(robot_map: &RobotMap) -> usize
{
    let mut total = 0;
    let len = robot_map.starts.len().min(robot_map.finishes.len());

    let start = robot_map.starts.clone(); 
    let finish = robot_map.finishes.clone();

    let successors = |positions: &Vec<Pos>|
    {
        let mut result = Vec::<(Vec<Pos>, usize)>::new();
        const DIRS: [Pos; 4] = [
            Pos {x: 1, y: 0},
            Pos {x: -1, y: 0},
            Pos {x: 0, y: 1},
            Pos {x: 0, y: -1}
        ];
        
        for dir in DIRS
        {
            let targets = move_on_map(robot_map, positions, &dir);
            result.push((targets, 1));
        }
        return result;
    };

    let heuristic = |positions: &Vec<Pos>|
    {
        return 1000;
        let mut dist = 0;
        for i in 0..len
        {
            dist += manhattan_distance(&positions[i], &finish[i]);
        }
        return dist;
    };

    let success = |positions: &Vec<Pos>|
    {
        return *positions == finish;
    };

    let path = astar(
        &start, 
        successors, 
        heuristic, 
        success
    );

    
    if path.is_some()
    {
        println!("Path {:?}", path);
        total += path.unwrap().0.len() - 1;
    }

    return total;
}

fn move_on_map(map: &RobotMap, positions: &Vec<Pos>, amount: &Pos) -> Vec<Pos>
{
    let mut targets = Vec::<Pos>::new();
    for pos in positions
    {
        let target = map.move_on_map(pos, amount);
        targets.push(target);
    }

    return targets;
}