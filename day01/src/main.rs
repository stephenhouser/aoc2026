use std::env;
use std::fs;
use std::process;
use std::time::{Instant};
use std::collections::HashMap;

fn read_data(filename: &str) -> Vec<u64> {
	fs::read_to_string(filename)
		.expect("Expected input file to exist")
		.lines()
		.map(|line| line.parse::<u64>().unwrap())
		.collect()
}

// Find the three items that appear the MOST times in the list
fn part1(part_numbers: &Vec<u64>) -> u64 {
	let largest_n = 3;
	let mut part_counts: HashMap<u64, u64> = HashMap::new();

	// create hash map of part id and the number of the part
	// vector -> hashmap
	for &part_id in part_numbers {
		*part_counts.entry(part_id).or_insert(0) += 1;
	}

	// collect into vector of (key, value)
	let mut parts_c: Vec<(_, _)> = part_counts.iter().collect();

	// sort first largest_n numbers at start of vector
	parts_c.select_nth_unstable_by(largest_n - 1, |a, b| b.1.cmp(&a.1));

	// for (k, v) in parts_c[..largest_n].iter() {
	// 	println!("part={k}, {v}");
	// }

	return parts_c[..largest_n].iter().map(|&(part, _)| part).product();
}


// Find the three items that appear the LEAST times in the list
fn part2(part_numbers: &Vec<u64>) -> u64 {
	let smallest_n = 3;
	let mut part_counts: HashMap<u64, u64> = HashMap::new();

	// create hash map of part id and the number of the part
	// vector -> hashmap
	for &part_id in part_numbers {
		*part_counts.entry(part_id).or_insert(0) += 1;
	}

	// collect into vector of (key, value)
	let mut parts_c: Vec<(_, _)> = part_counts.iter().collect();

	// sort first smallest_n numbers at start of vector
	parts_c.select_nth_unstable_by(smallest_n - 1, |a, b| a.1.cmp(&b.1));

	return parts_c[..smallest_n].iter().map(|&(part, _)| part).product();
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
