use std::env;
use std::fs;
use std::process;
use std::time::{Instant};
use std::collections::{HashSet, VecDeque};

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

/* Return vector of functions (Operation) that implement each button. */
type Operation = Box<dyn Fn(u64) -> u64>;

fn button_functions(buttons: &[String]) -> Vec<Operation> {
	return buttons.iter()
		.map(|b| -> Operation {
			match b.as_str() {
				"bksp" => { Box::new(|a| a / 10) }
				"oct"  => { Box::new(|a| if to_octal(a) < 10000 { to_octal(a) } else {a }) }
				l if l.starts_with("*") => {
					let n: u64 = l[1..].parse().unwrap_or(0);
					Box::new(move |a| if a * n < 10000 { a * n } else { a })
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
					Box::new(move |a| if a < 1000 { a * 10 + n } else { a } )
				}
			}
		})
		.collect();
}

/* Return set of all numbers that can be produced with
 * button_functions. (Breadth first search)
 */
fn bfs(start: u64, max_depth: u64, button_functions: &[Operation]) -> HashSet<u64> {
	let mut seen = HashSet::new();
	let mut queue = VecDeque::new();

	// prime the queue
	queue.push_back((start, 0));
	seen.insert(start);

	while let Some((acc, depth)) = queue.pop_front() {
		if depth == max_depth {
			continue; 	// at max depth
		}

		// add result for each button function
		for button_fn in button_functions {
			let next = button_fn(acc);

			// once we have seen a number, we have seem all it's
			// permutations from that point onward. No need to recalculate.
			if seen.insert(next) {
				queue.push_back((next, depth + 1));
			}
		}	
	}

	return seen;
}

/* Return number of numbers that can be generated with
 * 3 or less button presses 
 */
fn part1(programs: &Vec<Vec<String>>) -> u64 {
	return programs.iter()
		.map(|p| {
			bfs(0, 3, &button_functions(p))
				.iter()
				.sum::<u64>()
		})
		.sum();
}

/* Return number of numbers that can be generated with 
 * any number of button presses 
 */
fn part2(programs: &Vec<Vec<String>>) -> u64 {
	return programs.iter()
		.map(|p| {
			bfs(0, 20, &button_functions(p))
				.iter()
				.sum::<u64>()
		})
		.sum();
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
