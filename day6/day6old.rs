use std::error::Error;
use std::fs;
use std::collections::HashMap;
use std::cmp;

use std::time::Instant;

macro_rules! eprintln {
    ($($rest:tt)*) => {
        // #[cfg(NOTdebug_assertions)]
        std::eprintln!($($rest)*)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let now = Instant::now();


    let prog1: String = (fs::read_to_string("input1")?).trim_end().to_string(); // note: 893 too high :(
    let prog2: String = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3".to_string();
    let prog3: String = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
10-11
11-12,4
12-13,9
13-14,2
14-15
15-2,16
16-5,17
17-7,18
18-19
19-7,20
20-8,21
21-3,22
22-23
23-3,24
24-1,25
25-4,10".to_string();

    let prog = prog2;

    let mut neighbours: HashMap<u16, Vec<u16>> = HashMap::new();
    for record in prog.split("\n") {
        let source: u16 = record.split("-").nth(0).unwrap().parse().unwrap();
        let sinks_iter = record.split("-").nth(1).unwrap().split(",");
        for _sink in sinks_iter {
            let sink: u16 = _sink.parse().unwrap();

            // record this link one way
            if !neighbours.contains_key(&source) { neighbours.insert(source, Vec::new()); }
            neighbours.get_mut(&source).unwrap().push(sink);

            // backwards reference
            if !neighbours.contains_key(&sink) { neighbours.insert(sink, Vec::new()); }
            neighbours.get_mut(&sink).unwrap().push(source);
        }
    }
    eprintln!("neighs: {:?}", neighbours);

    /*
    ok now how to find the middle?
    could compute distances, and find item with smallest total distance from everything.. i.e. the most "central"..
    but this is very performance intensive.

    unique property - corners only have two neighbours.
    pick a corner, and find another corner that is orthogonal.
    then, record the distance, walk halfway, turn towards the middle, and walk again.
    success?
    */

    // step 1: find corners
    let mut corners: Vec<u16> = Vec::new();
    for (node, neighs) in &neighbours {
        if neighs.len() == 2 { corners.push(*node); }
    }

    println!("corners: {:?}", corners);

    // INFO: map from (start, destination): [list of points] where list of points includes start and destination
    let mut nodefinder_cache: HashMap<(u16, u16), Vec<u16>> = HashMap::new();

    for corner in corners.clone() {
        nodefinder_cache.insert((corner, corner), vec![corner]);
    }


    for c in &corners {
        let mut visited: Vec<u16> = Vec::new(); // simply, vertices we've visited.
        // let mut to_propogate: Vec<u16> = corners.clone(); // vertices to visit (not in nodefinder_cache)
        let mut to_propogate: Vec<u16> = vec![*c];

        while to_propogate.len() > 0 {
            let outpost: u16 = to_propogate.remove(0); // note - a place already visited, and in the cache.
            eprintln!("checking home of {}", outpost);
            let home_path: Vec<u16> = (*nodefinder_cache.iter().filter(|x| x.0.0 == outpost).next().unwrap().1).clone(); // TODO: revisit
            let home: u16 = *home_path.last().unwrap();
            eprintln!("{}:{} has home path {:?}", outpost, home, home_path);

            for visitable in neighbours.get(&outpost).unwrap() {
                if visited.contains(visitable) { continue; }

                let mut visitable_path = home_path.clone();
                visitable_path.insert(0, *visitable);

                eprintln!("registering that {} to {} can take {:?} through {}", visitable, home, visitable_path, outpost);
                nodefinder_cache.insert((*visitable, home), visitable_path);

                // let has_potential_saviour: bool = nodefinder_cache.iter().filter(|x| x.0.0 == *visitable).count() != 0; // WARN: this was a dumb "was visited before" attempt, cuz I forgot I have a "visited" vec lol.

                if !to_propogate.contains(visitable) { to_propogate.push(*visitable); }
            }

            visited.push(outpost);
    }

        eprintln!("nfc: {:?}", nodefinder_cache);
    }

    eprintln!("pre-computed nodefinder cache: {:?}", nodefinder_cache);
    return Ok(());


    fn node_finder(forbidden_nodes: &Vec<u16>, mut visited_nodes: Vec<u16>, position: u16, targets: Vec<u16>, neighbours: &HashMap<u16, Vec<u16>>, nodefinder_cache: &mut HashMap<(u16, u16), Vec<u16>>) -> Vec<u16> { // item 0 is node. item 1 is distance.
        eprintln!("forbidden {:?}, visited {:?}, position {}", forbidden_nodes, visited_nodes, position);

        for target in &targets {
            // eprintln!("{:?} contains {}? {}", forbidden_nodes, &target, forbidden_nodes.contains(&target));
            if nodefinder_cache.contains_key(&(*visited_nodes.last().unwrap(), *target)) {
                let candidate = nodefinder_cache.get(&(*visited_nodes.last().unwrap(), *target)).unwrap().to_vec();

                let mut invalid: bool = false;
                for point in &candidate { invalid |= forbidden_nodes.contains(&point); }
                if invalid { continue; }

                eprintln!("used cache :)");
                return candidate;
            }
        }

        println!("actually computing :o !!! need {} to {:?} ignoring {:?}", position, targets, forbidden_nodes);
        panic!("shouldnt be here!");

        let mut shortest: Vec<u16> = Vec::new();
        for path in neighbours.get(&position).unwrap() {
            eprintln!("\n");
            eprintln!("{} can go to {:?}", position, neighbours.get(&position).unwrap());
            eprintln!("{} is considering path {}", position, path);
            if forbidden_nodes.contains(path) { continue; } // dont search backwards.
            if visited_nodes.contains(path) {continue; } // similar.
            eprintln!("{} is considering path {} still", position, path);

            let mut child_visited = visited_nodes.clone();
            child_visited.push(*path);

            if targets.contains(path) {
                shortest = visited_nodes.clone();
                shortest.push(*path);
                break;
            }

            let mut solution = node_finder(&forbidden_nodes, child_visited, *path, targets.clone(), neighbours, nodefinder_cache);
            if solution.is_empty() { continue; }

            eprintln!("soltuion: {:?}", solution);
            eprintln!("comparing old shortest {:?} with candidate {:?}", shortest, solution);
            eprintln!("remaining options: currently at {} out of {:?}", path, neighbours.get(&position).unwrap());

            if shortest.is_empty() { shortest = solution; }
            else { shortest = cmp::min_by_key(shortest, solution, |x: &Vec<u16>| x.len()); }

            eprintln!("victor is {:?}", shortest);
        }

        eprintln!("found shortest {:?}", shortest);

        if !shortest.is_empty() && !nodefinder_cache.contains_key(&(*visited_nodes.get(0).unwrap(), *visited_nodes.last().unwrap())) { // WARN: this is potentially unoptimal, since forbidden nodes exists
            eprintln!("writing nf cache {:?} -> {:?}", (*visited_nodes.get(0).unwrap(), *visited_nodes.last().unwrap()), shortest);
            nodefinder_cache.insert((*visited_nodes.get(0).unwrap(), *visited_nodes.last().unwrap()), shortest.clone());
            eprintln!("nf cache has size {}\n{:?}", nodefinder_cache.len(), nodefinder_cache);
        }

        return shortest;
    }

    fn corner_distances(start: u16, corners: Vec<u16>, neighbours: &HashMap<u16, Vec<u16>>, nodefinder_cache: &mut HashMap<(u16, u16), Vec<u16>>) -> (Vec<u16>, Vec<u16>, Vec<u16>, Vec<u16>) {
        let mut forbiddens: Vec<u16> = Vec::new();
        let mut visited: Vec<u16> = Vec::new();

        // forbiddens.push(start);
        visited.push(start);
        let first_corner = node_finder(&forbiddens, visited.clone(), start, corners.clone(), &neighbours, nodefinder_cache);
        println!("found corner 1 dist of {}", first_corner.len());

        forbiddens.push(*first_corner.last().unwrap());
        let second_corner  = node_finder(&forbiddens, visited.clone(), start, corners.clone(), &neighbours, nodefinder_cache);
        println!("found corner 2 dist of {}", second_corner.len());

        forbiddens.push(*second_corner.last().unwrap());
        let third_corner  = node_finder(&forbiddens, visited.clone(), start, corners.clone(), &neighbours, nodefinder_cache);
        println!("found corner 3 dist of {}", third_corner.len());

        forbiddens.push(*third_corner.last().unwrap());
        let fourth_corner  = node_finder(&forbiddens, visited.clone(), start, corners.clone(), &neighbours, nodefinder_cache);
        println!("found corner 4 dist of {}", fourth_corner.len());

        return (first_corner, second_corner, third_corner, fourth_corner);
    }

    // eprintln!("corners: {:?} {:?} {:?} {:?}", corner_dists.0, corner_dists.1, corner_dists.2, corner_dists.3);

    for (i, position) in neighbours.keys().enumerate() {
        println!("checking corner position of {position} being item {} out of {} ({}%)", i, neighbours.len(), 100.0*(i as f32)/(neighbours.len() as f32));

        if corners.contains(position) { continue; }
        let corner_dists = corner_distances(*position, corners.clone(), &neighbours, &mut nodefinder_cache);
        eprintln!("position {} has corn dists {:?}", position, corner_dists);
        if !(corner_dists.0.len() == corner_dists.1.len() && corner_dists.1.len() == corner_dists.2.len() && corner_dists.2.len() == corner_dists.3.len()) { continue; }

        println!("centre paths:\n{:?}\n{:?}\n{:?}\n{:?}", corner_dists.0, corner_dists.1, corner_dists.2, corner_dists.3);

        println!("centre found: {}", position);
        break;
    }


    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);
    Ok(())
}
