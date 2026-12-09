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
	#[allow(unused)]
    fn new(chars: &Vec<Vec<char>>) -> Self {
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

	fn get_neighbors(&self, r: i64, c: i64) -> Vec<Point> {
		let mut neighbors: Vec<Point> = Vec::new();

		let p = Point{ r, c };
		for d in [Point{r:-1, c:0}, Point{r:1, c:0}, 
					Point{r:0, c:-1}, Point{r:0, c:1}] {
			let p = add_points(&p, &d);
			if self.map.contains_key(&p) {
				neighbors.push(p);
			}

		}

		return neighbors;
	}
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

    return CharMap::new(&chars);
}

fn part1(map: &CharMap) -> u64 {
	println!("{map}");

	for r in 0..map.r_max {
		for c in 0..map.c_max {
			let neighbors = map.get_neighbors(r, c);
			print!("{}", neighbors.len());
		}
		println!();
	}



	return map.map.len() as u64;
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