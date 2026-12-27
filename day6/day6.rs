use std::error::Error;
use std::fs;
use std::collections::HashMap;
use std::cmp;

use std::time::Instant;

macro_rules! eprintln {
    ($($rest:tt)*) => {
        #[cfg(NOTdebug_assertions)]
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

    let prog = prog1.clone();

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
        // panic!("shouldnt be here!");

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

    fn node_precacher(targets: Vec<u16>, neighbours: &HashMap<u16, Vec<u16>>, nodefinder_cache: &mut HashMap<(u16, u16), Vec<u16>>) { // item 0 is node. item 1 is distance.
        for t in targets.clone() {
            nodefinder_cache.insert((t, t), vec![t]);
        }
                                                                                                                                      //
        for c in &targets {
            let mut visited: Vec<u16> = Vec::new(); // simply, vertices we've visited.
            let mut to_propogate: Vec<u16> = vec![*c];

            while to_propogate.len() > 0 {
                let outpost: u16 = to_propogate.remove(0); // note - a place already visited, and in the cache.
                eprintln!("checking home of {}", outpost);
                let home_path: Vec<u16> = (*nodefinder_cache.iter().filter(|x| x.0.0 == outpost && x.0.1 == *c).next().unwrap().1).clone(); // TODO: revisit
                let home: u16 = *home_path.last().unwrap();
                eprintln!("{}, {} has home path {:?}", outpost, home, home_path);

                for visitable in neighbours.get(&outpost).unwrap() {
                    if visited.contains(visitable) { continue; }

                    let mut visitable_path = home_path.clone();
                    visitable_path.insert(0, *visitable);

                    eprintln!("registering that {} to {} can take {:?} through {}", visitable, home, visitable_path, outpost);
                    nodefinder_cache.insert((*visitable, home), visitable_path);

                    if !to_propogate.contains(visitable) { to_propogate.push(*visitable); }
                }

                visited.push(outpost);
            }

            println!("finished nfc for corner {}\n\n", c);
            eprintln!("nfc: {:?}", nodefinder_cache);
        }
    }

    fn corner_distances(start: u16, corners: Vec<u16>, neighbours: &HashMap<u16, Vec<u16>>, nodefinder_cache: &mut HashMap<(u16, u16), Vec<u16>>) -> Vec<Vec<u16>> {
        let mut forbiddens: Vec<u16> = Vec::new();
        let mut visited: Vec<u16> = Vec::new();

        visited.push(start);
        let mut corner_results: Vec<Vec<u16>> = Vec::new();
        for c in corners {
            let corner_path = node_finder(&forbiddens, visited.clone(), start, vec![c], &neighbours, nodefinder_cache);
            eprintln!("found corner dist of {}", corner_path.len());
            corner_results.push(corner_path);
        }

        eprintln!("corners: {:?}", corner_results);
        return corner_results;
    }

    // INFO: map from (start, destination): [list of points] where list of points includes start and destination
    let mut nodefinder_cache: HashMap<(u16, u16), Vec<u16>> = HashMap::new();

    node_precacher(corners.clone(), &neighbours, &mut nodefinder_cache);
    eprintln!("nfc: {:?}", nodefinder_cache);

    let mut corner_dists: Vec<Vec<u16>>;
    for (i, position) in neighbours.keys().enumerate() {
        println!("checking corner position of {position} being item {} out of {} ({}%)", i, neighbours.len(), 100.0*(i as f32)/(neighbours.len() as f32));

        if corners.contains(position) { continue; }
        corner_dists = corner_distances(*position, corners.clone(), &neighbours, &mut nodefinder_cache);
        eprintln!("position {} has corn dists {:?}", position, corner_dists);

        let aggr = corner_dists.first().unwrap().len();
        let mut valid: bool = true;
        for cd in corner_dists { valid &= aggr == cd.len(); }
        if !valid { continue; }

        println!("centre found: {}", position);
        break;
    }

    let elapsed = now.elapsed();
    println!("Elapsed: {:.2?}", elapsed);

    /*
    ok so now we need to, given two coords, rotate the matrix..
    we have the four corners, so we can walk between them to establish the edge?
    shortest path between top left and top right will give all of top row
    shortest path between 1-below top left and 1-below top right will give all of 2nd row
    etc.

    and then we just rotate our grid according to the points we were given
    ez
    */

    let mut start: u16 = *corners.get(0).unwrap();
    let mut end: u16 = *corners.get(1).unwrap();

    let mut forbidden_nodes: Vec<u16> = Vec::new();
    let mut visited_nodes: Vec<u16> = vec![start];
    // note: neighbours and nodefinder_cache are reused from before.


    let mut l_northerner: u16 = 0;
    let mut r_northerner: u16 = 0;


    node_precacher(vec![start, end], &neighbours, &mut nodefinder_cache);
    let mut row = node_finder(&forbidden_nodes, visited_nodes.clone(), start, vec![end], &neighbours, &mut nodefinder_cache);

    eprintln!("s {} e {}", start, end);
    while row.len()*row.len() > neighbours.len() {
        eprintln!("renegotiating because {} > {}", row.len()*row.len(), neighbours.len());
        end = *corners.get(corners.iter().position(|c| *c == end).unwrap()+1).unwrap();
        eprintln!("renegotiated end corner to {}", end);

        visited_nodes = vec![start];
        node_precacher(vec![start, end], &neighbours, &mut nodefinder_cache);
        row = node_finder(&forbidden_nodes, visited_nodes.clone(), start, vec![end], &neighbours, &mut nodefinder_cache);
        println!("row {:?}", row);
        eprintln!("s {} e {}", start, end);
    }

    let mut grid: Vec<Vec<u16>> = Vec::new();

    println!("row:");
    loop {
        eprintln!("s {} e {}", start, end);
        println!("another row (#{}): {:?}", grid.len(), row);
        grid.push(row.clone());

        let mut row_neighbours = neighbours.get(&start).unwrap().clone();
        eprintln!("L neighs: {:?} removing {} and {}", row_neighbours, *row.get(1).unwrap(), l_northerner);
        row_neighbours.retain(|x| *x != *row.get(1).unwrap()); // remove "right" neighbour
        row_neighbours.retain(|x| *x != l_northerner); // remove above/previous.
        l_northerner = start;
        if row_neighbours.len() == 0 { break; }
        start = *row_neighbours.get(0).unwrap(); // keep "below" us.

        // symmetric for the right edge.
        row_neighbours = neighbours.get(&end).unwrap().clone();
        eprintln!("R neighs: {:?} removing {} and {}", row_neighbours, *row.get(row.len()-2).unwrap(), r_northerner);
        row_neighbours.retain(|x| *x != *row.get(row.len()-2).unwrap()); // remove "left" neighbour
        row_neighbours.retain(|x| *x != r_northerner); // remove above/previous.
        r_northerner = end;
        end = *row_neighbours.get(row_neighbours.len()-1).unwrap(); // keep "below" us.

        println!("st {}", start);
        visited_nodes = vec![start];
        eprintln!("trying to find row between {}, {}", start, end);
        node_precacher(vec![start, end], &neighbours, &mut nodefinder_cache);
        row = node_finder(&forbidden_nodes, visited_nodes.clone(), start, vec![end], &neighbours, &mut nodefinder_cache);

        eprintln!();
    }


    println!("grid found!");
    println!("grd {:?}", grid);

    let mut pairings_s = "1: (47, 30)
2: (29, 59)
3: (56, 35)";
    let mut oracle_id = 2026;

    if prog == prog2 {
        pairings_s = "1: (11, 20)
2: (10, 22)
3: (12, 20)";
        oracle_id = 7;
    }

    let mut pairings: Vec<(u16, (u16, u16))> = Vec::new();
    for pair in pairings_s.split("\n") {
        let mut pair_it = pair.split(": ");
        let id: u16 = pair_it.next().unwrap().parse().unwrap();

        let mut splittable_str = pair_it.next().unwrap();
        let splittable_str2 = &splittable_str.replace(&['(', ')'], "");
        let mut pos_it = splittable_str2.split(", ");

        let x: u16 = pos_it.next().unwrap().parse().unwrap();
        let y: u16 = pos_it.next().unwrap().parse().unwrap();

        pairings.push((id, (x, y)));
    }

    let mut x_offset: u16 = 0;
    let mut y_offset: u16 = 0;
    let mut rot90_counts: u16 = 0;
    let mut flipped: bool = false;

    fn id_to_pos(id: u16, grid: Vec<Vec<u16>>) -> (u16, u16) { // WARN: DOESNT DO ANY OFFSETTING OR MIRRORING.
        for (y, row) in grid.iter().enumerate() {
            for (x, col) in row.iter().enumerate() {
                if *col != id { continue; }
                return (x.try_into().unwrap(), y.try_into().unwrap())
            }
        }
        println!("couldnt find {}", id);
        panic!();
    }

    /*
    we have horizontal and vertical offsets
    we have rotate
    we have flip

    horiz+vert are both easy by setting ID 1 to where it's supposed to go
    rotate we can achieve by rotating until one other point matches
    and then flip can be done by whether the third point matches or not.
    how do we compute these?
    offets is trivial
    rotate can be done by...
        for a given coord
        we can rotate by 90 degrees CLOCKWISE around a first point
        by taking the vector difference
        rotate 0 to 1: swap x<->y and negate NEW x
        rotate 1 to 2: swap x<->y and negate NEW x
        rotate 2 to 3: swap x<->y and negate NEW x
        ^ riight the patern from excalidraw debugging is obvious..
    */
    fn id_to_pos_translated(id: u16, grid: Vec<Vec<u16>>, x_offset: u16, y_offset: u16, mut rot90_counts: u16, flipped: bool) -> (u16, u16) { // WARN: DOESNT DO ANY OFFSETTING OR MIRRORING.
        let w: u16 = (grid.first().unwrap().len()-1).try_into().unwrap();
        let mut position = id_to_pos(id, grid);

        // do a flip!
        if flipped { position.0 = w-position.0; }

        // rotations
        while rot90_counts > 0 {
            eprintln!("p {:?}", position);
            position = (w-position.1, position.0);
            rot90_counts -= 1;
        }

        // simple translate
        position.0 += x_offset;
        position.1 += y_offset;

        return position;
    }

    let first_pair = pairings.get(0).unwrap();
    let second_pair = pairings.get(1).unwrap();
    let third_pair = pairings.get(2).unwrap();

    loop {
        while (id_to_pos_translated(second_pair.0, grid.clone(), x_offset, y_offset, rot90_counts, flipped) != second_pair.1) &&
            (id_to_pos_translated(first_pair.0, grid.clone(), x_offset, y_offset, rot90_counts, flipped) != first_pair.1) {

            let translated = id_to_pos_translated(first_pair.0, grid.clone(), x_offset, y_offset, rot90_counts, flipped);

            println!("current raw position: {:?} current translated position: {:?}", first_pair, translated);
            println!("y_offset first_pair.1.1 - thing : {} | {} - {}", y_offset, first_pair.1.1, id_to_pos_translated(first_pair.0, grid.clone(), x_offset, y_offset, rot90_counts, flipped).1);
            if translated.1 > first_pair.1.1 { println!("failure predicted!"); break; }
            // ^ the subtraction in the y_offset fails if this is true, and that ONLY HAPPENS if the grid needs to be flipped.
            // there's a good way to predict this by getting the pre-modifcation vectors a->b and b->c, and then applying rotation, and then checking their shape and angle matches,
            // however I'm not rewriting more of this, esp. when it already works for getting the answer :)
            // anyways, the check below catches it's not complete, then does the flip, and then loops for the re-compute. yay. goodnight.

            x_offset = x_offset + first_pair.1.0 - translated.0;
            // y_offset = (y_offset as i16 + first_pair.1.1 as i16 - translated.1 as i16) as u16;
            y_offset = y_offset + first_pair.1.1 - translated.1;

            if id_to_pos_translated(second_pair.0, grid.clone(), x_offset, y_offset, rot90_counts, flipped) != second_pair.1
            { rot90_counts += 1; }
        }

        if (id_to_pos_translated(second_pair.0, grid.clone(), x_offset, y_offset, rot90_counts, flipped) == second_pair.1) &&
            (id_to_pos_translated(first_pair.0, grid.clone(), x_offset, y_offset, rot90_counts, flipped) == first_pair.1) &&
            (id_to_pos_translated(third_pair.0, grid.clone(), x_offset, y_offset, rot90_counts, flipped) == third_pair.1) {
            break;
        }
        else {
            x_offset = 0;
            y_offset = 0;
            rot90_counts = 0;
            flipped = true;
        }
    }

    println!("completed! oracle {} leads to: {:?}", oracle_id, id_to_pos_translated(oracle_id, grid.clone(), x_offset, y_offset, rot90_counts, flipped));
    eprintln!("x {} | y {} | rot90 {} | flip {}", x_offset, y_offset, rot90_counts, flipped);
    eprintln!("corners: {:?}", corners);
    eprintln!("grid: {:?}", grid);

    Ok(())
}
