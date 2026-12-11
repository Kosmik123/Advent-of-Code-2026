
#[derive(Clone, Copy, Debug, PartialEq)]
enum TraceDirection
{
    Up,
    Right,
    Down,
    Left, 
}

#[derive(PartialEq)]
enum Answer
{
    No,
    Maybe,
    Yes,
}

impl TraceDirection 
{
    pub fn reversed(&self) -> TraceDirection
    {
        return match self
        {
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
        }
    }    

    pub fn all() -> [TraceDirection; 4]
    {
        return [Self::Up, Self::Right, Self::Down, Self::Left];
    }

}

#[derive(Clone, Copy, PartialEq, Debug)]
enum TraceType 
{
    Unknown,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
    Obstruction,
}

impl TraceType
{
    pub fn to_char(&self) -> char
    {
        match &self 
        {
            Self::Unknown => '.',
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::DownRight => 'F',
            Self::DownLeft => '7',
            Self::UpRight => 'L',
            Self::UpLeft => 'J',
            Self::Obstruction => '#',
        }
    }

    pub fn from_char(ch: char) -> Self
    {
        return match ch
        {
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::DownRight,
            '7' => Self::DownLeft,
            'L' => Self::UpRight,
            'J' => Self::UpLeft,
            '#' => Self::Obstruction,
            _ => Self::Unknown,
        }
    }

    pub fn from_directions(dir: (TraceDirection, TraceDirection)) -> Self
    {
        let mut sum = 0;
        match dir.0 
        {
            TraceDirection::Up => {sum += 1},
            TraceDirection::Right => {sum += 2},
            TraceDirection::Down => {sum += 4},
            TraceDirection::Left => {sum += 8},
        }
        match dir.1 
        {
            TraceDirection::Up => {sum += 1},
            TraceDirection::Right => {sum += 2},
            TraceDirection::Down => {sum += 4},
            TraceDirection::Left => {sum += 8},
        }

        return match sum
        {
            3 => Self::UpRight,
            5 => Self::Vertical,
            6 => Self::DownRight,
            9 => Self::UpLeft,
            10 => Self::Horizontal,
            12 => Self::DownLeft,
            _ => Self::Unknown
        }
    }

    pub fn has_direction(&self, direction: TraceDirection) -> Answer
    {
        if self == &Self::Unknown
        {
            return Answer::Maybe;
        }

        let has_dir = match direction 
        {
            TraceDirection::Up => 
                self == &Self::UpRight || self == &Self::UpLeft || self == &Self::Vertical,
            
            TraceDirection::Right => 
                self == &Self::UpRight || self == &Self::DownRight || self == &Self::Horizontal,
            
            TraceDirection::Down => 
                self == &Self::DownRight || self == &Self::DownLeft || self == &Self::Vertical,
            
            TraceDirection::Left => 
                self == &Self:: DownLeft || self == &Self::UpLeft || self == &Self::Horizontal,
        };

        return if has_dir {Answer::Yes} else {Answer::No};

    }
}


#[derive(Clone)]
struct Mainboard
{
    traces: Vec<Vec<TraceType>>,
}

impl Mainboard 
{
    pub fn to_string(&self) -> String
    {   
        let as_text = &mut String::new();
        for y in 0..self.traces.len()
        {
            for x in 0..self.traces[y].len()
            {   
                let trace = self.traces[y][x];
                as_text.push(trace.to_char());
            }
            as_text.push('\n');
        }

        return as_text.to_string();
    }    

    pub fn parse(text: &str) -> Self
    {
        let mut traces = Vec::<Vec<TraceType>>::new();
        for line in text.lines()
        {
            let mut line_vec = Vec::<TraceType>::new();
            for ch in line.chars()
            {
                line_vec.push(TraceType::from_char(ch));
            }
            traces.push(line_vec);
        }
        return  Self { traces: traces};
    }

    pub fn get_trace(&self, x: isize, y: isize) -> TraceType
    {
        if x < 0 || y < 0
        {
            return TraceType::Obstruction;
        }

        let y = y as usize;
        if y >= self.traces.len()
        {
            return TraceType::Obstruction;
        }
        
        let x = x as usize;
        let line = &self.traces[y];
        if x >= line.len()
        {
            return TraceType::Obstruction;
        }
        
        return line[x];
    }

    pub fn height(&self) -> isize
    {
        return self.traces.len() as isize;
    }

    pub fn width(&self) -> isize
    {
        return self.traces[0].len() as isize;
    }

    pub fn set_trace(&mut self, x: isize, y: isize, trace: TraceType)
    {
        self.traces[y as usize][x as usize] = trace;
    }

}


pub fn run(input: &str)
{
    let mainboard = Mainboard::parse(input);
    let width = mainboard.width();
    let height = mainboard.height();

    let mut next_state = mainboard.clone();
    for i in 0..100
    {
        let prev = next_state.clone();
        for y in 0..height
        {
            for x in 0..width
            {
                let current = prev.get_trace(x, y);
                if current != TraceType::Unknown
                {
                    continue;
                }
                
                let candidate = decide_trace(x, y, &prev);
                if candidate != TraceType::Unknown
                {
                    println!("{}, {} could be {}", x, y, candidate.to_char());
                    next_state.set_trace(x, y, candidate);
                }
            }
        }
        println!("{}: \n{}",i,  next_state.to_string());
    }
    
    println!("Before \n{}", mainboard.to_string());
    println!();
    println!("After \n{}", next_state.to_string());
    
    
    println!();
    let mut total_duration = 0;
    for y in 0..height
    {
        for x in 0..width
        {
            let trace = next_state.get_trace(x, y);
            if trace != TraceType::Unknown
            {
                let print_time = calculate_print_time(x, y, trace); 
                total_duration += print_time;
            }
        }
    }
    println!("Total duration {total_duration}");
}

fn decide_trace(x: isize, y: isize, mainboard: &Mainboard) -> TraceType
{
    let top = mainboard.get_trace(x, y - 1);
    let left = mainboard.get_trace(x - 1, y);
    let bottom = mainboard.get_trace(x, y + 1);
    let right = mainboard.get_trace(x + 1, y);

    let mut have_to = Vec::<TraceDirection>::new();
    let mut cant = Vec::<TraceDirection>::new();
    
    let bottom_goes_up = bottom.has_direction(TraceDirection::Up);
    let top_goes_down = top.has_direction(TraceDirection::Down);
    let right_goes_left = right.has_direction(TraceDirection::Left);
    let left_goes_right = left.has_direction(TraceDirection::Right);

    match bottom_goes_up
    {
        Answer::No => {cant.push(TraceDirection::Down)},
        Answer::Yes => {have_to.push(TraceDirection::Down)},
        Answer::Maybe => { },
    };

    match top_goes_down
    {
        Answer::No => {cant.push(TraceDirection::Up)},
        Answer::Yes => {have_to.push(TraceDirection::Up)},
        Answer::Maybe => { },
    };

    match right_goes_left
    {
        Answer::No => {cant.push(TraceDirection::Right)},
        Answer::Yes => {have_to.push(TraceDirection::Right)},
        Answer::Maybe => { },
    };

    match left_goes_right
    {
        Answer::No => {cant.push(TraceDirection::Left)},
        Answer::Yes => {have_to.push(TraceDirection::Left)},
        Answer::Maybe => { },
    };

    if have_to.len() == 2
    {
        return TraceType::from_directions((have_to[0], have_to[1]));
    }
    
    if cant.len() == 2
    {
        let can = &mut Vec::from(TraceDirection::all());
        can.retain(|x| !cant.contains(x));
        return TraceType::from_directions((can[0], can[1]));
    }

    return TraceType::Unknown;

}

fn calculate_print_time(x: isize, y: isize, trace: TraceType) -> u32
{
    let base = base_print_time(trace) as u32;
    let position_factor = (1 + y + x * 1000) as u32;
    return base * position_factor;
}

fn base_print_time(trace: TraceType) -> u8
{
    match trace 
    {
        TraceType::Vertical => 2,
        TraceType::Horizontal => 3,
        TraceType::DownRight => 5,
        TraceType::DownLeft => 7,
        TraceType::UpRight=> 11,
        TraceType::UpLeft => 13,
        _ => 0,    
    }
}
