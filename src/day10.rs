
pub fn run(input: &str)
{
    let newline = detect_newline_style(input).expect("No newlines!");
    for section in input.split(&newline)
    {
        parse_section(section);
    }
}

fn detect_newline_style(text: &str) -> Option<String>
{
    if text.contains("\r\n\r\n") 
    {
        return Some(String::from("\r\n\r\n"));
    }
    else if text.contains("\n\n") 
    {
        return Some(String::from("\n\n"));
    }

    return None;
}

fn parse_section(section: &str)
{
    
    for line in section.lines()
    {

    }
}