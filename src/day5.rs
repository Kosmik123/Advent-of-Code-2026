use std::collections::HashSet;
use std::fmt;

#[derive(Clone, Copy)]
pub enum FancyMicrowaveButton
{   
    Append(char),
    Multiply(char),
    Divide(char),
    Replace {find: char, replace: char},
    Octal,
    Backspace,
}

impl fmt::Display for FancyMicrowaveButton 
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result 
    {
        match self 
        {
            FancyMicrowaveButton::Append(a) => write!(f, "Append {}", a),
            FancyMicrowaveButton::Multiply(m) => write!(f, "Mutliply {}", m),
            FancyMicrowaveButton::Divide(q) => write!(f, "Divide {}", q),
            FancyMicrowaveButton::Replace { find, replace } =>write!(f, "Replace {} with {}", find, replace),
            FancyMicrowaveButton::Octal => write!(f, "Octal"),
            FancyMicrowaveButton::Backspace => write!(f, "Backspace"),
        }
    }
}

impl FancyMicrowaveButton 
{
    pub fn evaluate(&self, num: u32) -> u32
    {
        return match self 
        {
            FancyMicrowaveButton::Append(a) => num * 10 + a.to_digit(10).unwrap() ,
            FancyMicrowaveButton::Multiply(f) => num * f.to_digit(10).unwrap() ,
            FancyMicrowaveButton::Divide(q) => num / q.to_digit(10).unwrap(),
            FancyMicrowaveButton::Replace { find, replace } => num.to_string().replace(*find, &replace.to_string()).parse::<u32>().unwrap(),
            FancyMicrowaveButton::Octal => format!("{num:o}").parse::<u32>().unwrap(),
            FancyMicrowaveButton::Backspace => num / 10,
        };
    }
}

pub fn run1(input: &str, verbose: bool) 
{
    let available_buttons = parse_available_buttons(input);
    let mut achievable_numbers = HashSet::<u32>::new();
    let mut buttons_stack_buffer = Vec::<FancyMicrowaveButton>::new();
    collect_achievable_numbers(&mut achievable_numbers, &available_buttons, &mut buttons_stack_buffer, 10, verbose);
    println!("Achievable numbers count: {}", achievable_numbers.len());
    println!("Achievable numbers sum: {}", achievable_numbers.iter().sum::<u32>());
}

fn parse_available_buttons(codes: &str) -> Vec<FancyMicrowaveButton> 
{
    let mut available_buttons = Vec::<FancyMicrowaveButton>::new();
    for button_code in codes.split_whitespace()
    {
        if button_code.starts_with('[') && button_code.ends_with(']')
        {
            let trimmed_code = &button_code[1..button_code.len() - 1];
            let button = parse_button(trimmed_code);
            available_buttons.push(button);
        }
    }
    return available_buttons;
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

fn collect_achievable_numbers(achievable_numbers: &mut HashSet<u32>, available_buttons: &[FancyMicrowaveButton], button_stack: &mut Vec<FancyMicrowaveButton>, used_buttons_count: usize, verbose: bool)
{
    if used_buttons_count <= 0
    {
        // evaluate buttons effect
        let mut number = 0;
        for b in button_stack.iter()
        {
            if verbose
            {
                print!("{b}, ");
            }   
            let new_number = b.evaluate(number);
            if new_number <= 9999
            {
                number = new_number;
            }
        }
        if verbose
        {
            println!("=> {number}");
        }
        achievable_numbers.insert(number);
        return;
    }

    for b in available_buttons
    {
        button_stack.push(*b);
        collect_achievable_numbers(achievable_numbers, available_buttons, button_stack, used_buttons_count - 1, verbose);   
        button_stack.pop();
    }
}
