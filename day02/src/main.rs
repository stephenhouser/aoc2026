use std::env;
use std::fs;
use std::process;
use std::time::{Instant};
use std::collections::HashMap;

fn read_data(filename: &str) -> Vec<Vec<char>> {
	fs::read_to_string(filename)
		.expect("Expected input file to exist")
		.lines()
		.map(|line| line.chars().collect())
		.collect()
}

fn value(color: &char) -> u64 {
	match color {
		'r' => 0,
		'o' => 1,
		'y' => 2,
		'g' => 3,
		'b' => 4,
		'v' => 5,
		_   => 6,
	}
}

#[allow(unused)]
fn show_program(program: &Vec<char>, distance: &u64) {
	for instruction in program {
		print!("{instruction}");
	}

	println!(" ==> {distance}");
}

fn travel(program: &Vec<char>) -> u64 {
	let mut distance = 0;
	let mut current = 0;

	for instruction in program {
		let next = value(instruction);
		let step = ((next + 5) - current) % 6 + 1;
		// println!("\tat={current} next={next} distance={step}");

		distance += step;
		current = next;
	}	

	return distance;
}

// Find the three items that appear the MOST times in the list
fn part1(programs: &Vec<Vec<char>>) -> u64 {
	let mut result = 0;

	for program in programs {
		if program.len() > 0 {
			let distance = travel(program);

			// show_program(program, &distance);

			result += distance;
		}
	}

	return result;
}

fn travel_longest(program: &Vec<char>) -> u64 {
	let mut icounts: HashMap<char, u64> = HashMap::new();

	for instruction in program {
		*icounts.entry(*instruction).or_insert(0) += 1;
	}

	let mut distance = 0;
	let order = vec!['r', 'v', 'b', 'g', 'y', 'o'];

	let mut last = 0;
	
	for color in order {
		let repeat = *icounts.entry(color).or_insert(0);
		if repeat >= 1 {
			distance += 6 * (repeat - 1);

			let step = ((value(&color) + 5) - last) % 6 + 1;
			distance += step;

			last = value(&color);
		}
	}

	return distance;
}


// Find the three items that appear the LEAST times in the list
fn part2(programs: &Vec<Vec<char>>) -> u64 {
	let mut result = 0;

	for program in programs {
		if program.len() > 0 {
			let distance = travel_longest(program);

			// show_program(program, &distance);

			result += distance;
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
