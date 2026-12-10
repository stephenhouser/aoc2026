use std::env;
use std::fs;
use std::process;
use std::fmt;
use std::time::{Instant};
use std::collections::{HashMap};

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


#[derive(Debug)]
#[allow(unused)]
struct CharMapVec {
    map: Vec<Vec<char>>,
}

impl CharMapVec {
	#[allow(unused)]
    fn new(chars: &Vec<Vec<char>>) -> Self {
        Self { map: chars.clone() }
    }
}
//#[allow(unused)]
impl fmt::Display for CharMapVec {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		for row in &self.map {
			for c in row {
				write!(f, "{c}")?;
			}
			writeln!(f)?;
		}

		Ok(())
    }
}

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
#[allow(unused)]
struct Point {
	r: i64,
	c: i64,
}

fn add_points(p1: &Point, p2: &Point) -> Point {
	return Point {
		r: p1.r + p2.r,
		c: p1.c + p2.c,
	};
}


#[allow(unused)]
struct CharMapHash {
	map: HashMap<Point, char>,
	r_max: i64,
	c_max: i64,
}

impl CharMapHash {
	fn new() -> Self {
		return CharMapHash { map: HashMap::new(), r_max: 0, c_max: 0 };
	}

	fn add(&mut self, r: i64, c: i64, ch: char) {
		self.map.insert(Point{r, c}, ch);

		self.r_max = self.r_max.max(r+1);
		self.c_max = self.c_max.max(c+1);
	}

	fn empty_spaces(&self) -> i64 {
		return (self.r_max * self.c_max) - self.map.len() as i64;
	}

	#[allow(unused)]
    fn load(chars: &Vec<Vec<char>>) -> Self {
		let mut map: HashMap<Point, char> = HashMap::new();

		let mut c_max = 0;
		let mut r_max = 0;

		for (r, row) in chars.iter().enumerate() {
			let r = r as i64;
			r_max = r as i64 + 1;

			for (c, ch) in row.iter().enumerate() {
				let c = c as i64;
				c_max = c as i64 + 1;
				
				if *ch != '.' {
					map.insert(Point{r, c}, *ch);
				}
			}
		}

        return Self { map, r_max, c_max };
    }

	fn get_point(&self, p: &Point) -> Option<char> {
		if 0 <= p.r && p.r < self.r_max && 0 <= p.c && p.c < self.c_max {
			return Some(self.map.get(p).copied().unwrap_or('.' ));
		}

		return None;
	}

	fn get(&self, r: i64, c: i64) -> Option<char> {
		if 0 <= r && r < self.r_max && 0 <= c && c < self.c_max {
			let p = Point{ r, c };
			return Some(self.map.get(&p).copied().unwrap_or('.' ));
		}

		return None;
	}
	
	fn find(&self, ch: char) -> Option<Point> {
		for r in 0..self.r_max {
			for c in 0..self.c_max {
				if let Some(ch) = self.get(r, c) && ch == '.' {
					return Some(Point {r, c});
				}
			}
		}

		return None;
	}

	fn get_neighbors(&self, r: i64, c: i64) -> Vec<Point> {
		let mut neighbors: Vec<Point> = Vec::new();
		let directions = [
			Point{r:-1, c: 0}, Point{r:1, c:0}, 
			Point{r: 0, c:-1}, Point{r:0, c:1}
		];

		let p = Point{ r, c };
		for d in directions {
			let p = add_points(&p, &d);
			if self.map.contains_key(&p) {
				neighbors.push(p);
			}

		}

		return neighbors;
	}

	fn get_neighbor_code(&self, r: i64, c: i64) -> u8 {
		let mut code = 0b0000;

		let p = Point{ r, c };

		let above = add_points(&p, &Point{r:-1, c: 0});
		if let Some(a) = self.get_point(&above) && ".F7|".contains(a) {
			if a != '.' {
				code |= 0b10000000;
			}
			code |= 0b1000;
		}

		let left  = add_points(&p, &Point{r: 0, c:-1});
		if let Some(a) = self.get_point(&left) && ".FL-".contains(a) {
			if a != '.' {
				code |= 0b01000000;
			}
			code |= 0b0100;
		}

		let below = add_points(&p, &Point{r: 1, c: 0});
		if let Some(a) = self.get_point(&below) && ".LJ|".contains(a) {
			if a != '.' {
				code |= 0b00100000;
			}
			code |= 0b0010;
		}

		let right = add_points(&p, &Point{r: 0, c: 1});
		if let Some(a) = self.get_point(&right) && ".J7-".contains(a) {
			if a != '.' {
				code |= 0b00010000;
			}
			code |= 0b0001;
		}

		return code;
	}

	// fn trace(&self, p: &Point, dir: &Point) -> Point {

	// }
}

impl fmt::Display for CharMapHash {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		for r in 0..self.r_max {
			for c in 0..self.c_max {
				write!(f, "{}", self.get(r, c).unwrap())?;
			}
			writeln!(f)?;
		}

		Ok(())
    }
}

type CharMap = CharMapHash;


fn read_data(filename: &str) -> CharMap {
    let input = fs::read_to_string(filename).expect("Expected input file to exist");

    let chars: Vec<Vec<char>> = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().collect())   // &str → Vec<char>
        .collect();                     // Iterator<Vec<char>> → Vec<Vec<char>>

    return CharMap::load(&chars);
}

fn resolve(map: &CharMap) -> (CharMap, usize) {
	let mut changes = 0;
	let mut next = CharMap::new();

	for r in 0..map.r_max {
		for c in 0..map.c_max {
			let ch = map.get(r, c).unwrap();
			// debug!("{ch}:");
			if ch == '.' {
				let code = map.get_neighbor_code(r, c);
				debug!("{code:08b} ");
				// 1 means must connect in high bits
				match (code >> 4, code & 0xF) {
					(0b0000, 0b0011) | (0b0001, 0b0011) | (0b0010, 0b0011) | (0b011, _)
						=> { changes += 1; next.add(r, c, 'F') }
					(0b000, 0b00110) | (0b0010, 0b0110) | (0b0100, 0b0110) | (0b0110, _)
						=> { changes += 1; next.add(r, c, '7') }
					(0b0000, 0b1100) | (0b0100, 0b1100) | (0b1000, 0b1100) | (0b1100, _)
						=> { changes += 1; next.add(r, c, 'J') }
					(0b0000, 0b1001) | (0b0001, 0b1001) | (0b1000, 0b1001) | (0b1001, _)
						=> { changes += 1; next.add(r, c, 'L') }
					(0b0000, 0b0101) | (0b0100, 0b0101) | (0b0001, 0b0101) | (0b0101, _)
						=> { changes += 1; next.add(r, c, '-') }
					(0b0000, 0b1010) | (0b1000, 0b1010) | (0b0010, 0b1010) | (0b1010, _)
						=> { changes += 1; next.add(r, c, '|') }
					(     _ ,     _) => { /* next.add(r, c, ch) */ }
				}
				// debug!(":{}", next.get(r, c).unwrap());
			} else {
				debug!("{ch} {ch} {ch} {ch}  ");
				next.add(r, c, ch);
			}
		}
		debugln!();
	}

	return (next, changes);
}

fn pcb_cost(pcb: &CharMap) -> u64 {
	fn position_factor(p: &Point) -> u64 {
		let r = p.r as u64;
		let c = p.c as u64;
		return 1 + r + (c * 1000);
	}

	fn trace_time(trace: char) -> u64 {
		match trace {
			'|' => {  2 }
			'-' => {  3 }
			'F' => {  5 }
			'7' => {  7 }
			'L' => { 11 }
			'J' => { 13 }
			 _  => {  0 }
		}
	}

	let cost = pcb.map.iter()
		.map(|(p, ch)| {
			// let r = p.r;
			// let c = p.c;
			let tt = trace_time(*ch);
			let pf = position_factor(p);
			let s = tt * pf;
			// println!("({r},{c})={ch}: trace={tt}, pos={pf} = {s}");
			s
		})
		.sum();

	return cost;
}

fn monkey_patch(r: i64, c: i64, map: &CharMap) -> Option<char> {
	let code = map.get_neighbor_code(r, c);
	debug!("monkey patch ({r},{c})={code:08b} ");

	// 1 means must connect in high bits
	match (code >> 4, code & 0xF) {
		(0b0110, _) | (0b0100, 0b0111)
			=> { '7' }
		(0b0011, _)
			=> { 'F' }
		(0b1001, _) | (0b1000, 0b1011)
			=> { 'L' }
		(0b1100, _)
			=> { 'J' }
		(0b0101, _)
			=> { '-' }
		(0b1010, _)
			=> { '|' }	
		(0b1000, 0b1011) | (0b1010, 0b1011) | (0b1000, 0b1010) |
		(0b0010, 0b1011) | (0b0010, 0b1010)
			=> { '|' }
		(     _ ,     _) => { '.' }
	}
}

fn part1(map: &CharMap) -> u64 {
	println!("{map}");

	let (mut current, mut changes) = resolve(map);

	while changes > 0 {
		debugln!();
		let (next, c) = resolve(&current);

		(current, changes) = (next, c);

		if changes == 0 {
			print!("\nchanges={changes} ");
			println!("empty spaces={}", current.empty_spaces());
			println!("{current}");	
		}
	
		if changes == 0 && current.empty_spaces() != 0 {
			if let Some(p) = current.find('.') {
				let ch = monkey_patch(p.r, p.c, &current);
				current.add(p.r, p.c, ch);
				changes += 1;
			}
		}
	}

	return pcb_cost(&current);
}

fn part2(map: &CharMap) -> u64 {
	return map.map.len() as u64;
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