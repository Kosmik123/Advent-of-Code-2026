use crate::day10::detect_newline_style;

pub enum RoomSide
{
    Up,
    Right,
    Down,
    Left
}

pub struct Room
{
    name: char,
    recursive_data: Vec<String>,
    mundane_data: Vec<Vec<bool>>,
}

impl Room
{
    pub fn recursive_at(&self, x: usize, y: usize) -> char
    {
        return self.recursive_data[y].as_bytes()[x] as char;
    }   

    pub fn mundane_at(&self, x: usize, y: usize) -> bool
    {
        return self.mundane_data[y][x];
    }   

    pub fn parse(section: &str) -> Option<Room>
    {
        let double_enter = detect_newline_style(section).unwrap();
        if let Some((title_line, content)) = section.split_once(&double_enter)
        {
            let name = extract_room_name(title_line);
            let (recursive, mundane) = content.split_once(&double_enter).unwrap();
            
            let mut recursive_data = Vec::<String>::new();
            for line in recursive.lines()
            {
                recursive_data.push(line.to_string());
            }

            let mut mundane_data = Vec::<Vec<bool>>::new();
            for line in mundane.lines()
            {
                let mut row = Vec::<bool>::new();
                for ch in line.as_bytes()
                {
                    let ch = *ch as char;
                    row.push(ch == '#');
                }
                mundane_data.push(row);
            }

            return Some(Room { name, recursive_data, mundane_data });

        }

        return Option::None;
    }
}


fn extract_room_name(line: &str) -> char
{
    return line.trim().as_bytes()[1] as char;
}