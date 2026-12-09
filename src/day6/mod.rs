mod lamp_connections;

pub fn run(input: &str)
{
    let mut lamps = lamp_connections::LampConnections::new();
    for line in input.lines()
    {
        let (source, targets) = line.split_once('-').unwrap();
        let targets = targets.split(',');
        let source = source.trim().parse::<u32>().unwrap();
        for target in targets
        {
            let target = target.trim().parse::<u32>().unwrap();
            lamps.join(source, target);
        }
    }
    lamps.print();

    lamps.to_grid();
}
