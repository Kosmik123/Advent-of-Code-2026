use std::fs;

struct ProductCount
{
    id: u32,
    count: u32,
}

pub fn run_test()
{
    let input = "
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
    ".trim();
    run(input);
}


pub fn run_from_file(path: &str)
{
    let content = fs::read_to_string(path).expect("File reading error!");
    run(&content);
}


pub fn run(input: &str)
{
    let mut product_counts = Vec::<ProductCount>::new();
    for line in input.lines()
    {
        let input_id = line.parse::<u32>().expect("Parse error!");

        let index = product_counts
            .iter()
            .position(|prod| prod.id == input_id)
            .unwrap_or_else(||{
                product_counts.push(ProductCount { id: input_id, count: 0 });
                return product_counts.len() - 1;     
            });

        product_counts[index].count += 1;
    }
        
    product_counts.sort_by(|p1, p2| p2.count.cmp(&p1.count));
    for prod in product_counts.iter()
    {
        println!("Produkt {}: {} sztuk", prod.id ,prod.count )
    }

    println!();
    println!("Najczęstsze to: {}, {} i {}", product_counts[0].id,  product_counts[1].id,  product_counts[2].id);
    println!("Ich iloczyn to: {}", product_counts[0].id *  product_counts[1].id * product_counts[2].id);
    println!();
    let last = product_counts.len() - 1;


    println!("Najrzadsze to: {}, {} i {}", product_counts[last].id,  product_counts[last-1].id,  product_counts[last-2].id);
    println!("Iloczyn najrzadszych to: {}", product_counts[last].id *  product_counts[last-1].id * product_counts[last-2].id);
}
