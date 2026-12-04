use std::env;
use std::fs;
use std::process;
use std::time::{Instant};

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


fn read_data(filename: &str) -> Vec<String> {
	fs::read_to_string(filename)
		.expect("Expected input file to exist")
		.lines()
		.map(String::from)
		.collect()
}

/* valid code words = r, o, y, g, b, v  (6) */

/* find the minimial length code, reducing repeating patterns 
	rgbrgbrgb -> rgb

	shortest repeating string
*/
fn shortest_repeat(code: &str) -> &str {
	// try all length sub strings that are multiples
	for len in 1..=code.len() {
		let chunk = &code[..len];

		let repeats = code.len() / len + 1;
		let built = chunk.repeat(repeats);

		debugln!("\tchunk={chunk}, built={built}, len={len}");

		if built.starts_with(code) {
			debugln!("\treturn {chunk}");
			return chunk;
		}
	}

	debugln!("\treturn {code} UNCHANGED");
	return code;
}

// brute force
fn shortest(pattern: &str) -> usize {
	let operations = vec!["r", "o", "y", "g", "b", "v"];

	if !pattern.contains('?') {
		return shortest_repeat(pattern).len();
	}

	let mut min = pattern.len();
	for op in operations {
		let code = pattern.replacen('?', &op, 1);
		let len = shortest(code.as_str());
		if len < min {
			min = len;
		}
	}

	return min;
}

// 7931 - brute force
// 18209 too high
fn part1(barcodes: &Vec<String>) -> u64 {
	let mut result = 0;

	for code in barcodes {
		let len = shortest(code.as_str());
		debugln!("{code} -> {len}");

		result += len as u64;
	}

	return result;
}

fn part2(barcodes: &Vec<String>) -> u64 {
	let mut result = 0;

	for barcode in barcodes {
		result += barcode.len() as u64;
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
