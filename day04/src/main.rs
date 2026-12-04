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

/* Return true if the codes are compatible with each other, false otherwise.
 *
 * Do the operations in each position either match or there is a don't care
 * in that position.
 */
fn is_valid(codes: &Vec<&str>) -> bool {
	if codes.is_empty() {
		return true;
	}

	let dont_care = b'?';
	for i in 0..codes[0].len() {
		let mut master = dont_care;
		for code in codes {
			// get char, continue if we ran out at end
			let Some(&c) = code.as_bytes().get(i) else {continue};
			if c != dont_care {
				if master == dont_care {
					master = c;
				} else if c != master {
					return false;
				}					
			}
		}
	}

	// let mut master: Vec<char> = codes[0].chars().collect();

	// // for each of the passes codes, check it is possible with master
	// for code in codes {
	// 	for (i, c) in code.chars().enumerate() {
	// 		if c != '?' {
	// 			if master[i] == '?' {
	// 				master[i] = c;
	// 			} else if master[i] != c {
	// 				return false;
	// 			}				
	// 		}
	// 	}
	// }
	
	return true;
}

/* Return the size of the smallest valid code. */
fn smallest_code(pattern: &str) -> u64 {
	// iterate through all possible code sizes,
	// smallest to largest, return on solution
	for n in 1..=pattern.len() as u64 {
		// break pattern into chunks of size n
		let parts: Vec<&str> = pattern
			.as_bytes()
			.chunks(n as usize)
			.map(|c| std::str::from_utf8(c).unwrap())
			.collect();

		// if the chunks are compatible, we found our solution.
		if is_valid(&parts) {
				return n;
		}
	}

	// no solution
	return 0;
}

fn part1(barcodes: &Vec<String>) -> u64 {
	// compute the sum of the shortest possible solutions.
	return barcodes.iter()
		.map(|code| smallest_code(code.as_str()))
		.sum();
}

fn part2(barcodes: &Vec<String>) -> u64 {
	// merge the code lines into a single code
	let code = barcodes.iter()
				.fold(String::new(), |mut acc, s| {
					acc.push_str(s);
					return acc;
				});

	// return the length of the shortest possible solution.
	return smallest_code(code.as_str()) as u64;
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
