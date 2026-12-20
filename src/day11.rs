use std::{collections::HashSet, fs::File, io::BufWriter, io::Write};

#[derive(Debug)]
enum Operation 
{
    SubAccFrom(i64),
    AddToAcc(i64),
}

impl Operation
{
    pub fn get_result(&self, acc: &i64) -> i64
    {
        return match self
        {
            Operation::SubAccFrom(sub) => sub - acc,
            Operation::AddToAcc(add) => acc + add,
        };
    }
}

#[derive(Debug, PartialEq)]
enum Condition 
{
    None,
    AccGreater(i64),
    AccLess(i64),
}

impl Condition
{
    pub fn check(&self, acc: &i64) -> bool
    {
        return match self
        {
            Condition::None => true,
            Condition::AccGreater(num) => acc > num, 
            Condition::AccLess(num) => acc < num,
        };
    }
}

#[derive(Debug)]
struct Instruction
{
    operation: Operation,
    condition: Condition,
}

impl Instruction
{
    pub fn evaluate(&self, acc: &i64) -> i64
    {
        if self.condition.check(acc)
        {
            return self.operation.get_result(acc);
        }

        return *acc;
    }
}

pub fn execute_program(input: &str, item_number: i64) -> i64
{
    let program = parse_program(input);

    let mut acc = item_number;
    for instr in program
    {
        acc = instr.evaluate(&acc);
    }
    return acc;
}

pub fn count_sources(input: &str, location_id: i64) -> usize
{
    let program = parse_program(input);
    let last_index = program.len() - 1;
    return count_instruction_sources(&program, last_index, location_id, 0, 0);
}


fn count_instruction_sources(program: &Vec<Instruction>, instruction_index: usize, target: i64, mut branch_count: u32, mut branch_depth: u8) -> usize
{
    let instruction = &program[instruction_index];
    let sources = inverse_execute_instruction(instruction, &target);
    
    let is_branch =instruction.condition != Condition::None && sources.len() > 1; 
    if is_branch
    {
        branch_depth += 1;
    }
    
    if instruction_index == 0
    {
        return sources.len();
    }

    let mut count = 0;
    for source in sources
    {
        count += count_instruction_sources(program, instruction_index - 1, source, branch_count, branch_depth);
        branch_count |= (1 << (30 - branch_depth));
    }

    if is_branch
    {
        println!("{}%", (branch_count * 100) as f32 / (1 << 30) as f32);
        branch_depth -= 1;
    }

    return count;
}


pub fn reverse_execute_program(input: &str, location_id: i64) -> Vec<i64>
{
    let program = parse_program(input);
    let mut acc_states = HashSet::<i64>::new();
    acc_states.insert(location_id);
    for (i, instr) in program.iter().enumerate().rev()
    {
        println! ("Inversing {}/{} instruction. States count: {}.", i, program.len(), acc_states.len());

        let mut prev_acc_states = HashSet::<i64>::new();
        for acc in acc_states
        {
            let mut prev_accs = inverse_execute_instruction(instr, &acc);
            for prev_acc in prev_accs
            {
                prev_acc_states.insert(prev_acc);
            }
        }

        File::create(format!("BeforeInstruction{:0>3}.txt", i)).and_then(|file|
        {
            let mut writer = BufWriter::new(file);
            for prev_acc_state in &prev_acc_states
            {
                writeln!(writer, "{}", prev_acc_state)?;
            }
            writer.flush()?; 
            Ok(())
        }).unwrap_or_default();

        acc_states = prev_acc_states;
    }

    let mut sources_list: Vec<i64> = acc_states.into_iter().collect();
    sources_list.sort();
    return sources_list;
}

fn parse_program(text: &str) -> Vec<Instruction>
{
    let mut program = Vec::<Instruction>::new();
    for line in text.lines()
    {
        let eq_index = line.find('=').unwrap();
        let instruction = line[(eq_index + 1)..].trim();
        let instruction = parse_instruction(instruction);
        program.push(instruction);
    }
    return program;
}

fn parse_instruction(mut instruction_text: &str) -> Instruction
{
    let condition: Condition;
    if let Some(if_index) = instruction_text.find("if")
    {
        let condition_text: &str;
        (instruction_text, condition_text) = instruction_text.split_at(if_index);
        condition = parse_condition(condition_text);
    }
    else
    {
        condition = Condition::None;
    };

    let operation = parse_operation(instruction_text);
    return Instruction { operation, condition };
}

fn parse_condition(text: &str) -> Condition
{
    const GT: &str = " > ";
    const LT: &str = " < ";
    if text.contains(GT)
    {
        let (_, rhs) = text.split_once(GT).unwrap();
        let cond_num = rhs.trim().parse::<i64>().unwrap();
        return Condition::AccGreater(cond_num);
    }
    else if text.contains(LT)
    {
        let (_, rhs) = text.split_once(LT).unwrap();
        let cond_num = rhs.trim().parse::<i64>().unwrap();
        return Condition::AccLess(cond_num);
    }

    return Condition::None;
}

fn parse_operation(text: &str) -> Operation
{
    const PLUS: &str = " + ";
    const MINUS: &str = " - ";
    if text.contains(PLUS)
    {
        let (_, rhs) = text.split_once(PLUS).unwrap();
        let add = rhs.trim().parse::<i64>().unwrap();
        return Operation::AddToAcc(add);
    }
    else if text.contains(MINUS)
    {
        let (lhs, _) = text.split_once(MINUS).unwrap();
        let sub = lhs.trim().parse::<i64>().unwrap();
        return Operation::SubAccFrom(sub);
    }
    
    return Operation::AddToAcc(0);
}

fn inverse_execute_instruction(instruction: &Instruction, target: &i64) -> Vec<i64>
{
    let mut sources = Vec::<i64>::new();

    if instruction.condition.check(target) == false
    {
        sources.push(*target);
    }

    let source: i64;
    match instruction.operation
    {
        Operation::SubAccFrom(sub) =>
        {   
            // target = sub - source
            source = sub - target;
        },
        Operation::AddToAcc(add) => 
        {
            // target = source + add
            source = target - add;
        },
    } 

    if instruction.condition.check(&source)
    {
        sources.push(source);
    }

    return sources;
}