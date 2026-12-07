use std::error::Error;
use std::fs;

macro_rules! eprintln {
    ($($rest:tt)*) => {
        #[cfg(NOTdebug_assertions)]
        std::eprintln!($($rest)*)
    }
}


fn validate_prog(prog: String, compression: String) -> bool {
    let mut comp_i: usize = 0;
    for c in prog.chars() {
        if !(c == '?' || compression.chars().nth(comp_i).unwrap() == c) { return false; }
        comp_i = (comp_i+1) % compression.len();
    }
    return true;
}

fn minimise_prog(prog: String) -> i64 {
    let instrs = prog.split("\n");

    /*
    basically, we want the smallest repeating string that can recreate the input eventually
    while also allowing for wildcards

    take a full program.
    start with the first character
    see if it's valid for the program
    if not.. lengthen it and retry.

    whenever we see a wildcard: try every possible character for it.
    */

    let mut total_cost = 0;
    for inst in instrs { // for each entry we need to compress..
        eprintln!("solving {}", inst);
        let mut aggr: String = "".to_string(); // any compression is ultimately a substring of the source (after dealing with wildcards) hence we start small and grow up.
        let mut cost: i64 = -1;
        for c in inst.chars() { // for shortest possibilities
            aggr.push(c);
            eprintln!("aggr is now {}", aggr);

            let mut mandatable = true;
            let mut compression: String = "".to_string();
            for (idx, lt) in aggr.chars().enumerate() { // resolving "?"s
                eprintln!("\nchecking letter {}-{} in {}", idx, lt, aggr);

                let mut range_step = aggr.len();
                let mut range_start = (range_step)+idx;
                let range_end = inst.len();
                let mut mandates: String = "".to_string();

                eprintln!("range {}:{}:{} says to be resolving along {:?}", range_start, range_end, range_step, (range_start..range_end).step_by(range_step).collect::<Vec<usize>>());
                for validees in (range_start..range_end).step_by(range_step) {
                    let mandate: char = inst.chars().nth(validees).unwrap();
                    if mandate == '?' { continue; }
                    if !mandates.contains(mandate) { mandates.push(mandate); }
                }

                eprintln!("mandates: {}", mandates);

                if (lt == '?' && mandates.len() >= 2) // if the wildcard needs to be in 2 places at once...
                    || (lt != '?' && mandates != "" && lt.to_string() != mandates) {
                    mandatable = false;
                    break;
                }
                // else if lt != '?' && mandates != "" && lt.to_string() != mandates { // if the plain characters has overlaps with non-friendlies...
                //     eprintln!("non-wild letter {} matching with {}", lt, mandates);
                //     mandatable = false;
                //     break;
                // }

                if mandates == "" && lt == '?' { compression.push('r'); }
                else if (mandates == "") {compression.push(lt); }
                else { compression.push(mandates.chars().nth(0).unwrap()); }
            }

            eprintln!("\n");

            eprintln!("mand {} inst {} comp {}", mandatable, inst, compression);
            if mandatable && validate_prog(inst.to_string(), compression.to_string()) {
                cost = aggr.len() as i64;
                break;
            }
        }

        total_cost += cost;
    }

    return total_cost;
}

fn main() -> Result<(), Box<dyn Error>> {
    let prog1: String = (fs::read_to_string("input1")?).trim_end().to_string(); // answ: 7984
    let prog1long: String = prog1.replace("\n", ""); // answ: 1999
    let prog2: String = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???".to_string();
    let prog3: String = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r".to_string();
    let prog4: String = "r???rggr\nrrrr".to_string();
    let prog5: String = "gg?v??o".to_string();

    let res = minimise_prog(prog1long.clone());
    println!("instruction cost for input: {}", res);

    Ok(())
}
