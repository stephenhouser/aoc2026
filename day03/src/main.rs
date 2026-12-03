use std::env;
use std::fs;
use std::process;
use std::time::{Instant};

struct Charmap {
	map: Vec<Vec<char>>,
}

impl Charmap {	
	fn new(filename: &str) -> Self {
		let map: Vec<Vec<char>> = fs::read_to_string(filename)
					.expect("Expected input file to exist")
					.lines()
					.map(|line| line.chars().collect())
					.collect();

		return Charmap { map };
	}

	fn get(&self, x: usize, y: usize) -> Option<char> {
		return self.map.get(y)?.get(x).copied();
	}

	fn size_x(&self) -> usize {
		return self.map[0].len();
	}

	fn size_y(&self) -> usize {
		return self.map.len();
	}
}

fn read_data(filename: &str) -> Charmap {
	return Charmap::new(filename);
}

#[allow(unused)]
fn show_map(tree_map: &Charmap) {
	for y in 0..tree_map.size_y() {
		for x in 0..tree_map.size_x() {
			if let Some(c) = tree_map.get(x, y) {
				print!("{c}");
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
			if map.get(x, y) == Some('#') {
				let y_size = map.size_y() - y;
				let x_size = map.size_x() - x;
				let max_size = std::cmp::min(x_size, y_size);

				// println!("check ({x}, {y})");

				for size in 1..max_size {
					if map.get(x+size, y) == Some('#')
						&& map.get(x+size, y+size) == Some('#')
						&& map.get(x, y+size) == Some('#') {
							result += 1;
					}
				}
			}
		}
	}	

	return result;
}

// Find the three items that appear the LEAST times in the list
fn part2(map: &Charmap) -> u64 {
	let mut result = 0;

	for y in 0..map.size_y() {
		for x in 0..map.size_x() {
			if map.get(x, y) == Some('#') {
				let y_size = map.size_y() - y;
				let x_size = map.size_x() - x;
				let max_size = std::cmp::min(x_size, y_size);

				println!("check ({x}, {y})");

				for size in 1..max_size {
					println!("\tsize ({size})");

					// rotations = size - 1
					for rot in 0..size+1 {
						print!("\trot ({rot}) ");
						println!("ne=({},{}), se=({},{}), sw=({},{})",
							x+size, y+rot, x+size-rot, y+size, x-rot, y+size-rot );

						if map.get(x+size, y+rot) == Some('#')		// ne
							&& map.get(x+size-rot, y+size) == Some('#')		// se
							&& map.get(x-rot, y+size-rot) == Some('#') {		// sw
								result += 1;
						}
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
