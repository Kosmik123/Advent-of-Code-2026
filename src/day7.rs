use std::collections::HashMap;
use std::cell::RefCell;

struct LocationInfo
{
    name: String,
    details: LocationDetails,
    position: Option<(i32, i32)>,
}

#[derive(Clone)] 
enum LocationDetails
{
    ExactPosition,
    Between {point1: String, point2: String},
    Shift {point: String, x: i32, y: i32}
}


pub fn run(input: &str)
{
    let mut location_info_dict = HashMap::<String, RefCell<LocationInfo>>::new();
    for line in input.lines()
    {
        let info = parse_line(line).unwrap();
        location_info_dict.insert(info.name.clone(), RefCell::new(info));
    }

    let (shovel_x, shovel_y) = get_position("SHOVEL", &mut location_info_dict);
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

pub fn get_position(location_name: &str, location_info_dict: &HashMap<String, RefCell<LocationInfo>>) -> (i32, i32)
{
    //let info = location_info_dict.get(location_name).unwrap();
    let (position, details) = {
        let loc_info = location_info_dict.get(location_name).unwrap().borrow();
        (loc_info.position, &loc_info.details.clone())
    };

    if position == None
    {
        match details
        {
            LocationDetails::Between { point1, point2 } =>
            {
                let (p1x, p1y) = get_position(point1, location_info_dict);
                let (p2x, p2y) = get_position(point2, location_info_dict);

                let mut mutable_info = location_info_dict.get(location_name).unwrap().borrow_mut();
                mutable_info.position = Some(((p1x + p2x) / 2, (p1y + p2y) / 2));

            },
            LocationDetails::Shift { point, x, y } => 
            {
                let (p_x, p_y) = get_position(point, location_info_dict);

                let mut mutable_info = location_info_dict.get(location_name).unwrap().borrow_mut();
                mutable_info.position = Some((p_x + x, p_y + y));
            },
            LocationDetails::ExactPosition => {}
        }
    }
    
    let updated_info = location_info_dict.get(location_name).unwrap().borrow();
    return updated_info.position.unwrap();
}
