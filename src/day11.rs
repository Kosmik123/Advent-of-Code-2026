#[derive(Debug)]
enum Operation 
{
    SubAccFrom(i32),
    AddToAcc(i32),
}

impl Operation
{
    pub fn get_result(&self, acc: &i32) -> i32
    {
        return match self
        {
            Operation::SubAccFrom(sub) => sub - acc,
            Operation::AddToAcc(add) => acc + add,
        };
    }
}

#[derive(Debug)]
enum Condition 
{
    None,
    AccGreater(i32),
    AccLess(i32),
}

impl Condition
{
    pub fn check(&self, acc: &i32) -> bool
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
    pub fn evaluate(&self, acc: &i32) -> i32
    {
        if self.condition.check(acc)
        {
            return self.operation.get_result(acc);
        }

        return *acc;
    }
}

pub fn run(input: &str, item_number: i32) -> i32
{
    let mut program = Vec::<Instruction>::new();
    for line in input.lines()
    {
        let eq_index = line.find('=').unwrap();
        let instruction = line[(eq_index + 1)..].trim();
        let instruction = parse_instruction(instruction);
        println!("{:?}", &instruction);
        program.push(instruction);
    }

    let mut acc = item_number;
    acc = execute_program(&program, acc);   
    return acc;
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
        let cond_num = rhs.trim().parse::<i32>().unwrap();
        return Condition::AccGreater(cond_num);
    }
    else if text.contains(LT)
    {
        let (_, rhs) = text.split_once(LT).unwrap();
        let cond_num = rhs.trim().parse::<i32>().unwrap();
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
        let add = rhs.trim().parse::<i32>().unwrap();
        return Operation::AddToAcc(add);
    }
    else if text.contains(MINUS)
    {
        let (lhs, _) = text.split_once(MINUS).unwrap();
        let sub = lhs.trim().parse::<i32>().unwrap();
        return Operation::SubAccFrom(sub);
    }
    
    return Operation::AddToAcc(0);
}

fn execute_program(program: &[Instruction], acc: i32) -> i32
{
    let mut acc = acc;
    for instr in program
    {
        acc = instr.evaluate(&acc);
    }

    return acc;
}