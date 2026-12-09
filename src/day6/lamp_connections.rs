use std::collections::HashMap;

pub struct LampConnections
{
    connections: HashMap<u32, Vec<u32>>,
}

impl LampConnections
{
    pub fn new() -> Self 
    {
        Self
        {           
            connections: HashMap::<u32, Vec<u32>>::new()
        }
    }

    pub fn join(&mut self, lamp1: u32, lamp2: u32)
    {
        self.add_connection(lamp1, lamp2);
        self.add_connection(lamp2, lamp1);
    }

    pub fn print(&self)
    {
        for (source, targets) in &self.connections
        {
            print!("{source} connects to: ");
            for t in targets
            {
                print!("{t},");
            }
            println!();
        }
    }

    pub fn to_grid(&self) -> Vec<Vec<u32>>
    {
        let mut map = HashMap::<(u32, u32), MapNode>::new();

        let mut corners = Vec::<(u32, &Vec<u32>)>::new();
        let mut edges = Vec::<(u32, &Vec<u32>)>::new();
        let mut internals = Vec::<(u32, &Vec<u32>)>::new();
        for (source, targets) in &self.connections
        {
            if targets.len() == 2
            {
                corners.push((*source, targets));
                println!("{source} is corner");
            }
            else if targets.len() == 3
            {
                edges.push((*source, targets));
            }
            else
            {
                internals.push((*source, targets));
            }
        }

        let (corner0, neighbours) = corners.pop().unwrap();
        map.insert((0,0), MapNode::Decided(corner0));
        map.insert((0,1), MapNode::Decided(neighbours[0]));
        map.insert((1,0), MapNode::Decided(neighbours[1]));

        
        return grid;
    
        enum MapNode
        {
            Unknown,
            Undecided {potential_values: Vec::<u32>},
            Decided(u32),
        }
    }

    fn add_connection(&mut self, from: u32, to: u32)
    {
        let lamp1targets = self.connections
            .entry(from)
            .or_insert(Vec::<u32>::new());
        lamp1targets.push(to);
    }
}
