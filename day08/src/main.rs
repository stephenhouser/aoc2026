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
	let start: usize = lines[1].parse().unwrap();
	let length = lines[2].parse().unwrap();

	return PasswordRules { 
		seed: seed, 
		start: start - 1,
		length: length };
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

/* Return integer offset (in seed) of what should be at location `i`
 * NOTE: 0-based index
 */
fn get_pos(mut i: usize, len: usize) -> usize {
	/* 
	string is seed followed by a sequence of blocks of length 1, 2, 3,..., k
	seed (L) | block 0 (1) | block 1 (2) | block 2 (3) | ... | block k (k+1)

	The blocks before k (the one we want) have length = k(k+1)/2
	So block k starts at seed.len() + k(k+1)/2

	The position (i) is in is the largest k where k(k+1)/2 <= i-seed.len()
	so the block k = (sqrt(8*(i-seed.len())+1) - 1) / 2
	and the offset t = (i-seed.len()) - k(k+1)/2

	block k is in the string from [k..2k] reversed with offset k-t
	so the index in the seed is = 2k - t
	*/
    while i >= len {
        let m = i - len;
        let k = ((8 * m + 1).isqrt() - 1) / 2;   // largest k with k(k+1)/2 <= m
        let t = m - k * (k + 1) / 2;
        i = 2 * k - t;
    }

    return i;
}

/* Return the character that should be at location `i` in the string
 * constructed, without actually constructing the string.
 * NOTE: 0-based index
 */
fn decode_pos(i: usize, seed: &str) -> char {
	let seed_index = get_pos(i, seed.len());
	return seed.as_bytes()[seed_index] as char;
}

fn part1(rules: &PasswordRules) -> String {
	debugln!("seed={}, start={}, length={}", rules.seed, rules.start, rules.length);

	let start = rules.start;
	let end = start + rules.length;

	// Use original code to make string long and extract password
	let code = lengthen(&rules.seed, end);

	let password = &code[start..end];
	return password.to_string();
}

fn part2(rules: &PasswordRules) -> String {
	let start = rules.start + 100000000000000;
	let end = start + rules.length;

	// use formula to construct what should be at those positions.
	let password = (start..end)
			.map(|i| decode_pos(i, &rules.seed))
			.collect();

	return password;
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
