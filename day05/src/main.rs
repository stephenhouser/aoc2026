use std::env;
use std::fs;
use std::process;
use std::time::{Instant};
use itertools::Itertools;
use std::iter::repeat_n;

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

	for op in program {
		match op.as_str() {
			"bksp" => { a = a / 10; }
			"oct" => { a = to_octal(a); }
			l if l.starts_with("*") => { a = a * op[1..].parse().unwrap_or(0); }
			l if l.starts_with("/") => { a = a / op[1..].parse().unwrap_or(0); }
			l if l.contains("->") => { 
				a = replace_digits(a, &op[..1], &op[3..]);
			}
			_ => { a = a * 10 + op.parse().unwrap_or(0); }
		}

		// println!("\t{op}, a:{a}");
	}

	return a;
}

/* return vector of n combinations (with replacement) of instructions
 * in program */
fn combinations(items: &Vec<String>, k: usize) -> u64{
	return (1..=k)
		.flat_map(|n| repeat_n(items.iter(), n).multi_cartesian_product())
		.map(|combination| run_program(&combination))
		.unique()
		.sum();
}

fn part1(programs: &Vec<Vec<String>>) -> u64 {
	return programs.iter()
			.map(|p| combinations(p, 3))
			.sum();
}

fn part2(programs: &Vec<Vec<String>>) -> u64 {
	return programs.len() as u64;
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
