use std::env;
use std::fs;
use std::process;
use std::time::{Instant};

/*
For verbose output, 
	cargo run --features debug test.txt
*/
macro_rules! debugln {
    ($($arg:tt)*) => {
        if cfg!(feature = "debug") {
            println!($($arg)*);
        }
    };
}

macro_rules! debug {
    ($($arg:tt)*) => {
        if cfg!(feature = "debug") {
            print!($($arg)*);
        }
    };
}


struct Charmap {
	map: Vec<Vec<bool>>,
}

impl Charmap {	
	fn new(filename: &str) -> Self {
		let map: Vec<Vec<bool>> = fs::read_to_string(filename)
					.expect("Expected input file to exist")
					.lines()
					.map(|line| line.chars()
									.map(|c| c == '#')
									.collect())
					.collect();

		return Charmap { map };
	}

	fn get(&self, x: i64, y: i64) -> bool {
		return self.map.get(y as usize)
					.and_then(|row| row.get(x as usize))
					.copied()
					.unwrap_or(false);
	}

	fn size_x(&self) -> i64 {
		return self.map[0].len() as i64;
	}

	fn size_y(&self) -> i64 {
		return self.map.len() as i64;
	}
}

fn read_data(filename: &str) -> Charmap {
	return Charmap::new(filename);
}

#[allow(unused)]
fn show_map(tree_map: &Charmap) {
	for y in 0..tree_map.size_y() {
		for x in 0..tree_map.size_x() {
			if tree_map.get(x, y) {
				print!("#");
			} else {
				print!(".");
			}
		}
		println!();
	}	

	println!();
}

// Find the squares marked by '#'
// Brute force. n^3
// Traverse all rows and columns, look for '#'
// 	compute the min of rows and columns left
//	for each of the possible size squares check
//	the other three corners for '#'
fn part1(map: &Charmap) -> u64 {
	// show_map(map);
	// println!("{}, {}", map.size_x(), map.size_y());

	let mut result = 0;

	for y in 0..map.size_y() {
		for x in 0..map.size_x() {
			if map.get(x, y) {
				let y_size = map.size_y() - y;
				let x_size = map.size_x() - x;
				let max_size = std::cmp::min(x_size, y_size);

				debugln!("check ({x}, {y})");

				for size in 1..max_size {
					if map.get(x+size, y) && map.get(x+size, y+size) && map.get(x, y+size) {
						result += 1;
					}
				}
			}
		}
	}	

	return result;
}

fn part2(map: &Charmap) -> u64 {
	let mut result = 0;

	for y in 0..map.size_y() {
		for x in 0..map.size_x() {
			if map.get(x, y) {
				debugln!("# at ({x}, {y})");

				for size in 1..=(map.size_y() - 1 - y) {
					// set rotation min and max to keep squares in-bounds
					let rot_min = if size > x { size - x } else { 1 };
					let rot_max = size.min(map.size_x()-1-x);

					debugln!("\tsize({size}) min={rot_min}, max={rot_max}");

					for rot in rot_min..=rot_max {
						let (x1, y1) = (x+rot    	  , y+size-rot);
						let (x2, y2) = (x-size+rot    , y+rot);
						let (x3, y3) = (x-size+(2*rot), y+size);

						debug!("\t\trot({rot}) nw=({}, {}), ne=({},{}), se=({},{}), sw=({},{})",
									x, y, x1, y1, x2, y2, x3, y3);

						if map.get(x1, y1) && map.get(x2, y2) && map.get(x3, y3) {
							result += 1;
							debug!(" FOUND");
						}

						debugln!();
					}
				}
			}
		}
	}	

	return result;
}

fn main() {
	let args: Vec<String> = env::args().collect();
	if args.len() < 2 {
		println!("ERROR: No input file specified");
		process::exit(1);
	}

	let start = Instant::now();

	let masses = read_data(&args[1]);
	println!("          parse ({:9.9} ns)", Instant::now().duration_since(start).as_nanos());

	let p1_start = Instant::now();
	let p1 = part1(&masses);
	println!("{p1:>15} ({:9.9} ns)", Instant::now().duration_since(p1_start).as_nanos());

	let p2_start = Instant::now();
	let p2 = part2(&masses);

	println!("{p2:>15} ({:9.9} ns)", Instant::now().duration_since(p2_start).as_nanos());
	println!("          total ({:9.9} ns)", Instant::now().duration_since(start).as_nanos());
}
