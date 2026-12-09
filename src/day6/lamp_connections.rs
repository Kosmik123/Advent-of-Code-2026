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


    fn add_connection(&mut self, from: u32, to: u32)
    {
        let lamp1targets = self.connections
            .entry(from)
            .or_insert(Vec::<u32>::new());
        lamp1targets.push(to);
    }
}
