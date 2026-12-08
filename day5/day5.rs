use std::error::Error;
use std::fs;
use std::collections::HashSet;

macro_rules! eprintln {
    ($($rest:tt)*) => {
        #[cfg(NOTdebug_assertions)]
        std::eprintln!($($rest)*)
    }
}

macro_rules! eprint {
    ($($rest:tt)*) => {
        #[cfg(NOTdebug_assertions)]
        std::eprintln!($($rest)*)
    }
}

enum operation {
    append(u32),
    multiply(u32),
    divide(u32),
    replace(u32, u32),
    octal(),
    backspace(),
}

fn to_octal(mut x: u32) -> u32 {
    let mut res = 0;
    let mut offset = 1;

    eprint!("val {}", x);
    while x > 0 {
        let remainder = x%8;
        x = x/8;

        res += remainder*offset;
        offset *= 10;


    }

    eprintln!(" as oct {}", res);
    return res;
}

fn parse_action(_action: String) -> operation {
    let action = _action.replace("[", "").replace("]", "");
    eprintln!("parsing action {}", action);
    if action.contains("*") { return operation::multiply(action.replace("*", "").parse().unwrap()); }
    if action.contains("/") { return operation::divide(action.replace("/", "").parse().unwrap()); }
    if action.contains("->") {eprintln!("|{}|, |{}|", action.split("->").nth(0).unwrap(), action.split("->").nth(1).unwrap()); }
    if action.contains("->") { return operation::replace(action.split("->").nth(0).unwrap().parse().unwrap(), action.split("->").nth(1).unwrap().parse().unwrap()); }
    if action.contains("oct") { return operation::octal(); }
    if action.contains("bksp") { return operation::backspace(); }
    return operation::append(action.parse().unwrap());
}

fn execute_operation(action: operation, x: u32) -> u32 {
    return match action{
        operation::append(y) => x*10+y,
        operation::multiply(y) => x*y,
        operation::divide(y) => x/y,
        operation::replace(a, b) => x.to_string().replace(&a.to_string(), &b.to_string()).parse().unwrap(),
        operation::octal() => to_octal(x),
        operation::backspace() => x/10

    }
}

fn action_navigator(position: u32, actions: std::str::Split<'_, &str>, achievable_nums: &mut HashSet<u32>) {
    for action in actions.clone() {
        let new_pos = execute_operation(parse_action(action.to_string()), position);
        if achievable_nums.contains(&new_pos) || new_pos.to_string().len() > 4 { continue; }

        achievable_nums.insert(new_pos);
        action_navigator(new_pos, actions.clone(), achievable_nums);
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let prog1: String = (fs::read_to_string("input1")?).trim_end().to_string(); // answ: 7984
    // let prog1: String = "[9] [*9] [/2] [1->9] [oct] [bksp]".to_string();

    /*
    take list of options
    permute into all combinations

    for each combination, parse as action and then execute
    execution needs to be by case, to function.
    */

    let mut achievable_nums = HashSet::new();
    let action_strs = prog1.split(" ");

    // Part 2 modification
    action_navigator(0, action_strs, &mut achievable_nums);

    // // Part 1...
    // let mut number = 0;
    // for action1 in prog1.split(" ") {
    //     for action2 in prog1.split(" ") {
    //         for action3 in prog1.split(" ") {
    //             let mut value = execute_operation(parse_action(action1.to_string()), 0);
    //             value = execute_operation(parse_action(action2.to_string()), value);
    //             value = execute_operation(parse_action(action3.to_string()), value);
    //             println!("actions {} | {} | {} produce {}", action1, action2, action3, value);
    //             achievable_nums.insert(value);
    //         }
    //     }
    // }

    eprintln!("achievable nums: {:?}", achievable_nums);

    let mut key = 0;
    for achievable_num in achievable_nums {
        key += achievable_num;
    }

    println!("all achievable nums sum to {}", key);


    Ok(())
}
