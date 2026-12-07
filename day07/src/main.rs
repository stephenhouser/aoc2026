use std::env;
use std::fs;
use std::process;
use std::time::{Instant};
use std::fmt;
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

#[derive(Debug, Clone, Copy, PartialEq, Hash)]
struct Point {
	x: i64,
	y: i64,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

type Rules = Vec<(String, Box<dyn Rule>)>;	// rules
type Points = HashMap<String, Point>;		// named points

trait Rule: fmt::Display {
	fn resolve(&self, points: &Points) -> Option<Point>;
	fn inverses(&self, _name: &str) -> Rules {
		return Vec::new();
	}
}



#[derive(Debug, Clone)]
struct AbsoluteRule {
	p: Point,
}

impl AbsoluteRule {
	fn parse(line: &str) -> (String, Self) {
		let parts: Vec<&str> = line
			.split(|c: char| c == ',' || c.is_whitespace())
			.filter(|p| !(p.is_empty() || p.contains("is") || p.contains("at")))
			.collect();

		return (
			parts[0].to_string(),
			AbsoluteRule { 
				p: Point {
					x: parts[1].parse().unwrap(), 
					y: parts[2].parse().unwrap(),
				},
			},
		);
	}
}

impl Rule for AbsoluteRule {
	fn resolve(&self, _points: &Points) -> Option<Point> {
		debugln!("Resolve {}", self);
		return Some(self.p);
	}
}

impl fmt::Display for AbsoluteRule {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "AbsoluteRule: {}", self.p)
    }
}



#[derive(Debug, Clone)]
struct RelativeRule {
	p_name: String,
	d: Point,
}

impl RelativeRule {
	fn parse(line: &str) -> (String, Self) {
		let parts: Vec<&str> = line
			.split(|c: char| c == ',' || c.is_whitespace())
			.filter(|p| !(p.is_empty() || p.contains("is") || p.contains("from")))
			.collect();

		return (
			parts[0].to_string(),
			RelativeRule {
				p_name: parts[3].to_string(),
				d: Point {
					x: parts[1].parse().unwrap(),
					y: parts[2].parse().unwrap()
				},
			},
		);
	}
}

impl Rule for RelativeRule {
	fn resolve(&self, points: &Points) -> Option<Point> {
		debugln!("Resolve {}", self);
		let p = points.get(&self.p_name)?;
		return Some(Point {x: p.x + self.d.x, y: p.y + self.d.y});
	}

	fn inverses(&self, name: &str) -> Rules {
		return vec![(
			self.p_name.clone(),
			Box::new(RelativeRule {
				p_name: name.to_string(),
				d: Point {x: -self.d.x, y: -self.d.y },
			})
		)];
	}
}

impl fmt::Display for RelativeRule {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "RelativeRule: {} from {}", self.d, self.p_name)
    }
}

#[derive(Debug, Clone)]
struct ReflectRule {
    p_name: String,
    p1_name: String,
}

impl fmt::Display for ReflectRule {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "ReflectRule {} across {}", self.p1_name, self.p_name)
    }
}

impl Rule for ReflectRule {
    fn resolve(&self, points: &Points) -> Option<Point> {
        let p = points.get(&self.p_name)?;
        let p1 = points.get(&self.p1_name)?;
        Some(Point { x: 2 * p.x - p1.x, y: 2 * p.y - p1.y })
    }
}

#[derive(Debug, Clone)]
struct BetweenRule {
	p1_name: String,
	p2_name: String,
}

impl BetweenRule {
	fn parse(line: &str) -> (String, Self) {
		let parts: Vec<&str> = line
			.split(|c: char| c.is_whitespace())
			.filter(|p| !(p.is_empty() || p.contains("is") || p.contains("between") || p.contains("and")))
			.collect();

		return (
			parts[0].to_string(),
			BetweenRule { 
				p1_name: parts[1].to_string(),
				p2_name: parts[2].to_string(),
			},
		);
	}
}

impl Rule for BetweenRule {
	fn resolve(&self, points: &Points) -> Option<Point> {
		debugln!("Resolve {}", self);
		let p1 = points.get(&self.p1_name)?;
		let p2 = points.get(&self.p2_name)?;
		return Some(Point {x: (p1.x + p2.x) / 2, y: (p1.y + p2.y) / 2});
	}

	fn inverses(&self, name: &str) -> Rules {
		vec![
			// P1 = 2M - P2
			(self.p1_name.clone(), Box::new(ReflectRule {
				p_name: name.to_string(),
				p1_name: self.p2_name.clone(),
			})),
			// P2 = 2M - P1
			(self.p2_name.clone(), Box::new(ReflectRule {
				p_name: name.to_string(),
				p1_name: self.p1_name.clone(),
			})),
		]
	}}

impl fmt::Display for BetweenRule {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "BetweenRule: {}, {}", self.p1_name, self.p2_name)
    }
}

fn parse_rule(line: &str) -> Option<(String, Box<dyn Rule>)> {
	match line {
		l if l.contains("between") => { 
			let (name, rule) = BetweenRule::parse(line);
			return Some((name, Box::new(rule)));
		}
		l if l.contains("from") => { 
			let (name, rule) = RelativeRule::parse(line);
			return Some((name, Box::new(rule)));
		}
		l if l.contains("at") => {
			let (name, rule) = AbsoluteRule::parse(line);
			return Some((name, Box::new(rule)));
		}
		_ => None,
	}
}

fn read_data(filename: &str) -> Rules {
	let rules: Rules = fs::read_to_string(filename)
		.expect("Expected input file to exist")
		.lines()
		.filter_map(parse_rule)
		.collect();

	return rules;
}

fn part1(rules: &Rules) -> String {
	let mut points = Points::new();

	loop {
        let before = points.len();

        for (name, rule) in rules.iter() {
            if !points.contains_key(name) {
                if let Some(p) = rule.resolve(&points) {
                    points.insert(name.clone(), p);
                }
            }
        }

        if points.len() == before {
            break;
        }
    }

	match points.get("SHOVEL") {
		Some(p) => format!("{},{}", p.x, p.y),
		None => "no solution".to_string(),
	}
}

fn part2(rules: &Rules) -> String {
	// let irules: Rules = rules.iter()
	// 				.flat_map(|(name, rule)| rule.inverses(name))
	// 				.collect();

	return "No solution".to_string();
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
