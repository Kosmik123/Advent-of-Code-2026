use std::collections::HashMap;

struct LocationInfo
{
    name: String,
    details: LocationDetails,
}

#[derive(Clone)] 
enum LocationDetails
{
    ExactPosition {x: i32, y: i32 },
    Between {point1: String, point2: String},
    Shift {point: String, x: i32, y: i32}
}

pub fn search(searched_item: &str, instructions: &str)
{
    let location_info_dict = parse_instructions(instructions);
    
    let mut positions = HashMap::<String, (i32,i32)>::new();
    let (shovel_x, shovel_y) = get_position(searched_item, &location_info_dict, &mut positions);
    println!("{} is at: {},{}.", searched_item, shovel_x, shovel_y);
}

fn parse_instructions(instructions: &str) -> HashMap<String, LocationInfo>
{
    let mut location_info_dict = HashMap::<String, LocationInfo>::new();
    for line in instructions.lines()
    {
        let info = parse_line(line).unwrap();
        location_info_dict.insert(info.name.clone(), info);
    }
    return location_info_dict;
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
            details: LocationDetails::ExactPosition {x, y}});
    }
    
    if loc_info.contains("between")
    {
        let surronding = &loc_info[7..];
        let (p1, p2) = surronding.split_once("and").unwrap();
        return Some(LocationInfo {
            name: name.to_string(), 
            details: LocationDetails::Between { point1: p1.trim().to_string(), point2: p2.trim().to_string() }});
    }

    if loc_info.contains("from")
    {
        let (shift, point) = loc_info.split_once("from").unwrap();
        let (x, y) = parse_coords(shift);
        return Some(LocationInfo {
            name: name.to_string(), 
            details: LocationDetails::Shift { point: point.trim().to_string(), x: x, y: y }});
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

fn get_position(location_name: &str, 
    location_info_dict: &HashMap<String, LocationInfo>, 
    positions: &mut HashMap::<String, (i32,i32)>) -> (i32, i32)
{
    let position = positions.get(location_name);
    if position.is_none()
    {
        let info = location_info_dict.get(location_name).unwrap();
        match info.details
        {
            LocationDetails::Between { ref point1, ref point2 } =>
            {
                let (p1x, p1y) = get_position(&point1, location_info_dict, positions);
                let (p2x, p2y) = get_position(&point2, location_info_dict, positions);
                positions.insert(location_name.to_string(), ((p1x + p2x) / 2, (p1y + p2y) / 2));

            },
            LocationDetails::Shift { ref point, x, y } => 
            {
                let (p_x, p_y) = get_position(&point, location_info_dict, positions);
                positions.insert(location_name.to_string(), (p_x + x, p_y + y));
            },
            LocationDetails::ExactPosition { x , y } =>
            {
                positions.insert(location_name.to_string(),(x, y));
            }
        }
    }
    let result = positions.get(location_name).unwrap();
    return *result;
}
