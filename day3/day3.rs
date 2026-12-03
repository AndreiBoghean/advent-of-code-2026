use std::fs;
use std::cmp;
use std::error::Error;

fn count_trees(data: Vec<Vec<i32>>) -> (i32, i32) {
    let w = data.len();
    let h = data[0].len();

    let mut squares = 0;
    let mut straight_squares = 0;

    let mut finds: Vec<(usize, usize, usize, usize)> = Vec::new();

    for y1 in 0..h {
        for x1 in 0..w {
            if data[y1][x1] != 1 { continue; }

            for y2 in 0..h {
                for x2 in 0..w {
                    // println!("{},{} {},{}", y1,x1, y2,x2);
                    if x1 == x2 && y1 == y2 { continue; } // if we've picked the same start and end points.. dont.
                    if data[y2][x2] != 1 { continue; } // if there isnt a tree. dont.
                    // println!("");

                    let y_step: f64 = (y2 as f64 - (y1 as f64))/2.0; // note that y step is negated because, to go up in array coords, u subtract.
                    let x_step: f64 = (x2 as f64 - (x1 as f64))/2.0;

                    let xmid = x1 as f64 + x_step;
                    let ymid = y1 as f64 + y_step;
                    // println!("ymid,xmid {},{} | yd,xd {},{}", ymid, xmid, y_step, x_step);

                    let _x3 = xmid+-y_step;
                    let _y3 = ymid+x_step;

                    let _x4 = xmid--y_step;
                    let _y4 = ymid-x_step;

                    // println!("in {},{} {},{} has irrational desires : {},{} {},{}",y1,x1, y2,x2, _y3,_x3, _y4,_x4);
                    if _y3 < 0.0 || _x3 < 0.0 { continue; } // top right (or rather - clockwise corner)
                    if _y4 < 0.0 || _x4 < 0.0 { continue; } // bottom left (or rather - counterclockwise corner)
                    if _y3.fract() != 0.0 || _x3.fract() != 0.0|| _y4.fract() != 0.0 || _x4.fract() != 0.0 { continue; } // if the position doesnt fit into the grid perfectly..
                    // ^ lower-bound checking happens here, because cast to usize drops negative.

                    let x3 = _x3 as usize;
                    let y3 = _y3 as usize;

                    let x4 = _x4 as usize;
                    let y4 = _y4 as usize;


                    if (y3 >= h || x3 >= w) || (data[y3][x3] != 1) { continue; } // top right (or rather - clockwise corner)
                    if (y4 >= h || x4 >= w) || (data[y4][x4] != 1) { continue; } // bottom left (or rather - counterclockwise corner)
                                                                                 //
                    println!("computed ({},{}) ({},{}) ({},{}) ({},{})", y1,x1, y3,x3, y4,x4, y2,x2);

                    let mut start_point: (usize, usize) = (y1, x1);
                    let mut end_point: (usize, usize) = (y1, x1);

                    for candidate in [(y1, x1), (y2, x2), (y3, x3), (y4, x4)] {
                        start_point = cmp::min_by_key(start_point, candidate, |c: &(usize, usize)| h*c.0 + c.1);
                        end_point = cmp::max_by_key(end_point, candidate, |c: &(usize, usize)| h*c.0 + c.1);
                    }

                    if finds.contains(&(start_point.0,start_point.1, end_point.0,end_point.1)) { continue; } // if we've already done this, dont
                    if (end_point.0 as i32 - start_point.0 as i32) == (end_point.1 as i32 - start_point.1 as i32) { straight_squares += 1; }
                    squares += 1;

                    println!("storing {:?} -> {:?}", start_point, end_point);
                    finds.push((start_point.0,start_point.1, end_point.0,end_point.1));
                }
            }
        }
    }

    return (squares, straight_squares);
}

fn main() -> Result<(), Box<dyn Error>> {
    let _test_str = "#.###
.##.#
##.##
.#.#.
.##.#";
    let actual_str = fs::read_to_string("input1")?;

    let action_str = actual_str.trim_end();
    // let action_str = _test_str;

    let data: Vec<Vec<i32>> = action_str.split("\n").map(|s| s.chars().map(|c| if c == '#' {1} else {0}).collect()).collect();
    // for row in &data { println!("{:?}", row); }

    let (tree_count, straight_tree_count) = count_trees(data);

    println!("total squares: {}", tree_count);
    println!("total straight squares: {}", straight_tree_count);

    Ok(())
}
