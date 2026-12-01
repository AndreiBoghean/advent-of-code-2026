use std::error::Error;
use std::fs;
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn Error>> {
    let ids = fs::read_to_string("input1")?;
    let mut freqs: HashMap<u16, u16> = HashMap::new();

    for _id in ids.split("\n") {
        if _id == "" {continue; }
        let id: u16 =  _id.parse().unwrap();

        if freqs.contains_key(&id) { freqs.insert(id, freqs.get(&id).unwrap()+1); }
        else { freqs.insert(id, 1); }

        println!("here is ID {}", id);
    }

    let mut freq_pairs: Vec<(&u16, &u16)> = freqs.iter().collect();
    freq_pairs.sort_by_key(|p| p.1);
    freq_pairs.reverse();

    // for pair in freq_pairs {
    //     println!("{}: {}", pair.0, pair.1);
    // }

    println!("1: {}", freq_pairs[0].0);
    println!("2: {}", freq_pairs[1].0);
    println!("3: {}", freq_pairs[2].0);
    Ok(())
}
