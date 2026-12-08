use std::collections::HashSet;


pub fn count_all_instructions(input: &str) -> usize
{
    let mut total_count = 0;
    for line in input.lines()
    {
        total_count += count_instructions_for_barcode(line);
    }
    return total_count;
}

pub fn count_instructions_for_whole_barcode(input: &str) -> usize
{
    let long_barcode = input.lines().collect::<String>();
    return count_instructions_for_barcode(&long_barcode);
}


fn count_instructions_for_barcode(barcode: &str) -> usize
{
    let min_size = get_distinct_characters_count(barcode);
    for sequence_length in min_size..barcode.len()
    {
        if try_create_sequence(barcode, sequence_length)
        {
            return sequence_length;
        }
    }

    return barcode.len();
}

fn get_distinct_characters_count(text: &str) -> usize
{
    let mut char_set = HashSet::<char>::new();
    for c in text.chars()
    {
        if c != '?'
        {
            char_set.insert(c);
        }
    }
    return char_set.len().max(1);
}

fn try_create_sequence(barcode: &str, seq_len: usize) -> bool
{
    for i in 0..seq_len
    {
        if try_determine_coding_color(barcode, i, seq_len) == false
        {
            return false;
        }
    }
    return true;
}

fn try_determine_coding_color(barcode: &str, position: usize, modulo: usize) -> bool
{
    let mut character = '?';
    let mut position = position;

    while position < barcode.len()
    {
        let current = barcode.as_bytes()[position] as char;
        if character == '?'
        {
            character = current;
        }
        
        if current != '?' && character != '?' && current != character
        {
            return false;
        }
        position += modulo;
    }
    return true;
}
