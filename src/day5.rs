use std::collections::HashSet;

pub enum FancyMicrowaveButton
{   
    Append(char),
    Multiply(char),
    Divide(char),
    Replace {find: char, replace: char},
    Octal,
    Backspace,
}

pub fn run(input: &str)
{
    let mut available_buttons = Vec::<FancyMicrowaveButton>::new();
    for button_code in input.split_whitespace()
    {
        if button_code.starts_with('[') && button_code.ends_with(']')
        {
            let trimmed_code = &button_code[1..button_code.len() - 1];
            println!("{}",trimmed_code);
            let button = parse_button(trimmed_code);
            available_buttons.push(button);
        }
    }
}

fn parse_button(button_code: &str) -> FancyMicrowaveButton
{
    if button_code == "bksp"
    {
        return FancyMicrowaveButton::Backspace;
    }

    if button_code == "oct"
    {
        return FancyMicrowaveButton::Octal;
    }

    let last_char = button_code.as_bytes()[button_code.len()-1] as char;
    if button_code.contains("->")
    {
        let first_char = button_code.as_bytes()[0] as char;
        return FancyMicrowaveButton::Replace {find: first_char, replace: last_char};
    }    

    if button_code.starts_with("/")
    {
        return FancyMicrowaveButton::Divide(last_char);
    }    

    if button_code.starts_with("*")
    {
        return FancyMicrowaveButton::Multiply(last_char)
    }    

    return FancyMicrowaveButton::Append(last_char);
}
