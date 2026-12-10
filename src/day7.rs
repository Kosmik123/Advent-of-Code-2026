use std::collections::HashMap;


struct LocationInfo
{
    name: String,
    details: LocationDetails,
    position: Option<(i32, i32)>,
}

impl LocationInfo
{
    pub fn get_position(&mut self) -> (i32, i32)
    {
        let pos = self.position;
        if pos == None
        {
            self.evaluate();
        }

        return pos.unwrap();
    }

    fn evaluate(&mut self)
    {   
        match self.details
        {
            LocationDetails::Between { ref point1, ref point2 } =>
            {
                
            },
            LocationDetails::Shift { ref point, x, y } => 
            {

            },
            LocationDetails::ExactPosition => {}
        }
    }
}


enum LocationDetails
{
    ExactPosition,
    Between {point1: String, point2: String},
    Shift {point: String, x: i32, y: i32}
}


pub fn run(input: &str)
{
    let mut location_info_dict = HashMap::<String, LocationInfo>::new();
    for line in input.lines()
    {
        let info = parse_line(line).unwrap();
        location_info_dict.insert(info.name.clone(), info);
    }

    let (shovel_x, shovel_y) = location_info_dict
        .get_mut("SHOVEL").unwrap()
        .get_position();

    println!("Shovel is at: {},{}.", shovel_x, shovel_y);
}

fn parse_line(line: &str) -> Option<LocationInfo>
{
    let (name, loc_info) = line.split_once(" is ").unwrap();
    let name = name.trim(); 

    if loc_info.contains("at")
    {
        let coords = &loc_info[2..];
        let (x, y) = parse_coords(coords);
        return Some(LocationInfo {
            name: name.to_string(), 
            details: LocationDetails::ExactPosition, 
            position: Some((x, y)) });
    }
    
    if loc_info.contains("between")
    {
        let surronding = &loc_info[7..];
        let (p1, p2) = surronding.split_once("and").unwrap();
        return Some(LocationInfo {
            name: name.to_string(), 
            details: LocationDetails::Between { point1: p1.trim().to_string(), point2: p2.trim().to_string() },
            position: None});
    }

    if loc_info.contains("from")
    {
        let (shift, point) = loc_info.split_once("from").unwrap();
        let (x, y) = parse_coords(shift);
        return Some(LocationInfo {
            name: name.to_string(), 
            details: LocationDetails::Shift { point: point.trim().to_string(), x: x, y: y },
            position: None});
    }
    
    return None;
}

fn parse_coords(text: &str) -> (i32, i32)
{
    let (x, y) = text.split_once(',').unwrap();
    let x = x.trim().parse::<i32>().unwrap();
    let y = y.trim().parse::<i32>().unwrap();
    return (x, y);
}
