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

/*

	?rv
		.	one char split
		r
		v

		.r
		v.	two char split, no conflict try replacements

			rr, or, yr, gr, br, vr

		- two known chars, one unknown

		try all existing chars
		
	o??v???y

		3 known chars

	o..v...y	
		o.	try 2 char split
		.v
		..
		.y

		o..	try 3 char split, no conflict
		v..
		.y.
	
	

*/

// are these codes possible
fn is_valid(codes: &Vec<&str>) -> bool {
	if codes.is_empty() {
		return true;
	}

	// keep track of 
	let mut master: Vec<char> = codes[0].chars().collect();

	let c = codes[0].clone();
	print!("\t");
	// for each of the passes codes, check it is possible with master
	for code in codes {
		// pad code to be same length as first code
		// let mut fcode = code.clone();
		// if fcode.len() < master.len() {
		// 	fcode.push_str(&"?".repeat(master.len()-fcode.len()));
		// }
		print!("{code} ");

		for (i, c) in code.chars().enumerate() {
			if c != '?' {
				if master[i] == '?' {
					master[i] = c;
				} else if master[i] != c {
					return false;
				}				
			}
		}
	}
	
	return true;
}

fn codetest(pattern: &str) -> usize {
	for n in 1..=pattern.len() {
		println!("{pattern} chunk={n}");
		let parts: Vec<&str> = pattern
			.as_bytes()
			.chunks(n)
			.map(|c| std::str::from_utf8(c).unwrap())
			.collect();

		let valid = is_valid(&parts);
		println!(" : {valid}");
		if valid {
			return n;
		}
	}

	return pattern.len();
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
		let len = codetest(code.as_str());
		// let len = shortest(code.as_str());
		debugln!("{code} -> {len}");

		result += len as u64;
	}

	return result;
}

fn part2(barcodes: &Vec<String>) -> u64 {
	let code = barcodes.iter()
				.fold(String::new(), |mut acc, s| {
					acc.push_str(s);
					return acc;
				});
	let result = codetest(code.as_str()) as u64;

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
