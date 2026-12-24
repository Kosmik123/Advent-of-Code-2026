mod room;
use std::collections::HashMap;
use room::Room;

use crate::day12::room::RoomSide;


struct RoomWeight
{
    pass_weights: HashMap<RoomSide, usize>
}

impl RoomWeight
{
    pub fn create(room: &Room) -> RoomWeight
    {
        let pass_weights = HashMap::<RoomSide, usize>::new();


        return RoomWeight { pass_weights };
    }    
}


struct RoomRegistry
{
    rooms: HashMap<String, Room>,
    weights_map: HashMap<String, RoomWeight>
}


pub fn run(input: &str)
{
    for room_str in input.split("Room ")
    {
        let room_str = room_str.trim();
        let room = Room::parse(room_str).unwrap();
    }
}
