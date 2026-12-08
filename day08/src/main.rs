use std::env;
use std::fs;
use std::process;
use std::time::{Instant};
// use std::fmt;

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


struct PasswordRules {
	seed: String,
	start: usize,
	length: usize,
}

fn read_data(filename: &str) -> PasswordRules {
	let input = fs::read_to_string(filename).expect("Expected input file to exist");

	let lines: Vec<&str> = input
			.lines()
			.filter(|l| !l.is_empty())
			.map(|l| l.split([':', ' ']).last().unwrap())
			.collect();

	let seed = lines[0].to_string();
	let start = lines[1].parse().unwrap();
	let length = lines[2].parse().unwrap();

	return PasswordRules {seed, start, length};
}

fn lengthen(seed: &String, length: usize) -> String {
	let mut code = String::from(seed);
	let mut i = 0;

	while code.len() < length {
		let end = (i + 1) + i;
		debug!("\tstart={i}, end={end}");

		let copy = code[i..end].to_string();
		debugln!(" copy={copy}");

		code.extend(copy.chars().rev());
		debugln!("{code} length={}", code.len());

		i = i + 1;
	}

	return code;
}

fn part1(rules: &PasswordRules) -> String {

	debugln!("seed={}, start={}, length={}", rules.seed, rules.start, rules.length);

	let code = lengthen(&rules.seed, rules.start + rules.length);
	let password = &code[rules.start-1 .. rules.start + rules.length - 1];
	// debugln!("{password} length={}", code.len());

	return password.to_string();
}

fn part2(rules: &PasswordRules) -> String {
	return rules.seed.to_string();
}

fn main() {
	let args: Vec<String> = env::args().collect();
	if args.len() < 2 {
		println!("ERROR: No input file specified");
		process::exit(1);
	}

	let start = Instant::now();

	let data = read_data(&args[1]);
	println!("          parse ({:9.9} ns)", Instant::now().duration_since(start).as_nanos());

	let p1_start = Instant::now();
	let p1 = part1(&data);
	println!("{p1:>15} ({:9.9} ns)", Instant::now().duration_since(p1_start).as_nanos());

	let p2_start = Instant::now();
	let p2 = part2(&data);

	println!("{p2:>15} ({:9.9} ns)", Instant::now().duration_since(p2_start).as_nanos());
	println!("          total ({:9.9} ns)", Instant::now().duration_since(start).as_nanos());
}
