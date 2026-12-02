use std::error::Error;
use std::fs;

use std::collections::HashMap;

fn eval_prog(prog: String) -> u16 {
    let instrs: Vec<char> = prog.chars().collect();

    let mut dist: u16 = 0;
    let mut pos: u16 = 0;

    for inst in &instrs {
        if *inst == '\n' { continue; }
        let target: u16 = "roygbv".find(*inst).unwrap().try_into().unwrap();

        if target == pos { dist += 6; }
        else { dist += (6+target-pos)%6; }

        pos = target;
    }
    return dist;
}

fn main() -> Result<(), Box<dyn Error>> {
    let prog1: String = (fs::read_to_string("input1")?).trim_end().to_string();
    let res = eval_prog(prog1.clone());
    println!("distance for input: {}", res);

    // (for part 2)
    let mut tokens: HashMap<u16, u16> = HashMap::new();

    for i in 0..6 { tokens.insert(i, 0); }

    for inst in prog1.chars() {
        if inst == '\n' { continue; }
        let target: u16 = "roygbv".find(inst).unwrap().try_into().unwrap();
        tokens.insert(target, match tokens.get(&target) {Some(x) => x+1, None => 1});
    }

    let mut prog: Vec<char> = Vec::new();
    while prog.len() < prog1.len() {
        let mut i: u16 = 0; // fixed at 0 since the spec asks to start with r.
        // if prog.len() > 0 { i = "roygbv".find(prog[prog.len()-1]).unwrap().try_into().unwrap(); }

        loop {
            if *tokens.get(&i).unwrap() < 1 {
                i = (6+i-1) % 6;
                continue;
            }

            tokens.insert(i, tokens.get(&i).unwrap()-1); // pop the token
            prog.push((['r', 'o', 'y', 'g', 'b', 'v'])[usize::from(i)]); // use the token

            break;
        }
    }

    println!("restructured:");
    for c in &prog { print!("{}", c); }
    println!("");

    let res2 = eval_prog(prog.into_iter().collect());
    println!("optimised distance for input: {}", res2);

    Ok(())
}
