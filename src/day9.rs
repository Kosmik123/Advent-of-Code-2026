
#[derive(Clone, Copy)]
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
            TraceType::Unknown => '.',
            TraceType::Vertical => '|',
            TraceType::Horizontal => '-',
            TraceType::DownRight => 'F',
            TraceType::DownLeft => '7',
            TraceType::UpRight => 'L',
            TraceType::UpLeft => 'J',
            TraceType::Obstruction => '#',
        }
    }

    pub fn from_char(ch: char) -> TraceType
    {
        return match ch
        {
            '|' => TraceType::Vertical,
            '-' => TraceType::Horizontal,
            'F' => TraceType::DownRight,
            '7' => TraceType::DownLeft,
            'L' => TraceType::UpRight,
            'J' => TraceType::UpLeft,
            '#' => TraceType::Obstruction,
            _ => TraceType::Unknown,
        }
    }
}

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
}



pub fn run(input: &str)
{
    let mainboard = Mainboard::parse(input);
    let visualization = mainboard.to_string();
    println!("{visualization}");
}



