use std::env;
use std::fs;
use std::process;
use std::time::{Instant};
use itertools::Itertools;
use std::iter::repeat_n;
use std::collections::HashSet;

/*
For verbose output, 
	cargo run --features debug test.txt
*/
#[allow(unused_macros)]
macro_rules! debugln {
    ($($arg:tt)*) => {
        if cfg!(feature = "debug") {
            println!($($arg)*);
        }
    };
}

#[allow(unused_macros)]
macro_rules! debug {
    ($($arg:tt)*) => {
        if cfg!(feature = "debug") {
            print!($($arg)*);
        }
    };
}

fn read_data(filename: &str) -> Vec<Vec<String>> {
	fs::read_to_string(filename)
		.expect("Expected input file to exist")
		.lines()
		.map(|line| line.split([' ', '[', ']'])
						.filter(|t| !t.is_empty())
						.map(String::from)
						.collect())
		.collect()
}

fn to_octal(n: u64) -> u64 {
	let d = format!("{:o}", n);
	return d.parse().unwrap_or(0);
}

fn replace_digits(a: u64, i: &str, j: &str) -> u64 {
	let d = format!("{}", a).replace(i, j);
	return d.parse().unwrap_or(0);
}

fn run_program(program: &Vec<&String>) -> u64 {
	let mut a = 0;
	let mut last = a;

	for op in program {
		match op.as_str() {
			"bksp" => { a = a / 10; }
			"oct" => { a = to_octal(a); }
			l if l.starts_with("*") => { a = a * op[1..].parse().unwrap_or(1); }
			l if l.starts_with("/") => { a = a / op[1..].parse().unwrap_or(1); }
			l if l.contains("->") => { 
				a = replace_digits(a, &op[..1], &op[3..]);
			}
			_ => { a = a * 10 + op.parse().unwrap_or(0); }
		}

		if a >= 10000 {
			a = last;
		}

		last = a;
		// println!("\t{op}, a:{a}");
	}

	// if a != 0 {
		println!("{:5}: {:?}", a, program);
	// }
	return a;
}

fn start_symbols(items: &[String]) -> Vec<String> {
	return items.iter()
		.filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
		.cloned()
		.collect();
}

/* return vector of n combinations (with replacement) of instructions
 * in program */
fn combinations(items: &[String], k: usize) -> u64 {

	let starts = start_symbols(&items);
	println!("starts={:?}", starts);
	// for start in starts {
	// 	for len in 0..k {
	// 		for tail in repeat_n(items.iter(), n).multi_cartesian_product() {
	// 			let mut combo = vec![start];
	// 			combo.extend(tail);

	// 		}
	// 	}
	// }

	return (1..=k)
    	.flat_map(|n| repeat_n(items.iter(), n).multi_cartesian_product())
    	// .filter(|combo| starts.contains(combo[0]))
    	.filter(|combo| combo.len() <= 1 || combo[1] !="bksp" )
		.map(|combination| run_program(&combination))
		.unique()
		.sum();

	// return (1..=k)
	// 	.flat_map(|n| repeat_n(items.iter(), n).multi_cartesian_product())
	// 	.map(|combination| run_program(&combination))
	// 	.unique()
	// 	.sum();
}

/* Return vector of functions (Operation) that implement each button. */
type Operation = Box<dyn Fn(u64) -> u64>;

fn button_functions(buttons: &[String]) -> Vec<Operation> {
	return buttons.iter()
		.map(|b| -> Operation {
			match b.as_str() {
				"bksp" => { Box::new(|a| a / 10) }
				"oct"  => { Box::new(|a| to_octal(a)) }
				l if l.starts_with("*") => {
					let n: u64 = l[1..].parse().unwrap_or(0);
					Box::new(move |a| a * n)
				}
				l if l.starts_with("/") => { 
					let n: u64 = l[1..].parse().unwrap_or(0);
					Box::new(move |a| a / n)
				}
				l if l.contains("->") => {
					let (from, to) = l.split_once("->").unwrap();
					let (from, to) = (from.to_string(), to.to_string());
					Box::new(move |a| replace_digits(a, &from, &to))
				}
				_ => { 
					let n: u64 = b.parse().unwrap_or(0);
					Box::new(move |a| a * 10 + n)
				}
			}
		})
		.collect();
}

/* Depth first search of tree of all possible combinations of operations. 
 * Collect all possible sums in the sums hashset.
 */
fn dfs(a: u64, depth: u64, operations: &Vec<Operation>, sums: &mut HashSet<u64>) {
	if depth == 0 {
		sums.insert(a);
		return;
	}

	for op in operations {
		dfs(op(a), depth-1, operations, sums);
	}
}


fn part1(programs: &Vec<Vec<String>>) -> u64 {
	return programs.iter()
		.map(|p| {
			let operations = button_functions(p);
			let mut results = HashSet::new();
			dfs(0, 3, &operations, &mut results);
			return results.iter().sum::<u64>();
		})
		.sum();
}

fn part2(programs: &Vec<Vec<String>>) -> u64 {
	return programs.len() as u64;
	// println!("\nPART 2\n");
	// return programs.iter()
	// 		.map(|p| combinations(p, p.len()))
	// 		.sum();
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
