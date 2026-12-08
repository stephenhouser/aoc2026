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
        write!(f, "({},{})", self.x, self.y)
    }
}


trait Rule: fmt::Display {
	fn name(&self) -> &str;
	fn resolve(&self, points: &mut Points, rules: &Rules) -> Option<Point>;
}

type Rules = Vec<Box<dyn Rule>>;
type Points = HashMap<String, Point>;

fn find_rule<'a>(name: &str, rules: &'a Rules) -> Option<&'a Box<dyn Rule>> {
    rules.iter().find(|r| r.name() == name)
}

#[derive(Debug, Clone)]
struct AbsoluteRule {
	name: String,
	p: Point,
}

impl AbsoluteRule {
	fn parse(line: &str) -> Self {
		let parts: Vec<&str> = line
			.split(|c: char| c == ',' || c.is_whitespace())
			.filter(|p| !(p.is_empty() || p.contains("is") || p.contains("at")))
			.collect();

		return AbsoluteRule {
			name: parts[0].to_string(),
			p: Point {
				x: parts[1].parse().unwrap(), 
				y: parts[2].parse().unwrap(),
			},
		};
	}
}

impl Rule for AbsoluteRule {
	fn name(&self) -> &str {
		return &self.name;
	}

	fn resolve(&self, points: &mut Points, _rules: &Rules) -> Option<Point> {
		debugln!("Resolve {}", self);

		if let Some(&value) = points.get(&self.name) {
			return Some(value);
		}

		points.insert(self.name.clone(), self.p);
		return Some(self.p);
	}
}

impl fmt::Display for AbsoluteRule {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "AbsoluteRule: {} = {}", self.name, self.p)
    }
}

#[derive(Debug, Clone)]
struct RelativeRule {
	name: String,
	p1_name: String,
	distance: Point,
}

impl RelativeRule {
	fn parse(line: &str) -> Self {
		let parts: Vec<&str> = line
			.split(|c: char| c == ',' || c.is_whitespace())
			.filter(|p| !(p.is_empty() || p.contains("is") || p.contains("from")))
			.collect();

		return RelativeRule {
			name: parts[0].to_string(),
			p1_name: parts[3].to_string(),
			distance: Point {
				x: parts[1].parse().unwrap(),
				y: parts[2].parse().unwrap()
			},
		};
	}
}

impl Rule for RelativeRule {
	fn name(&self) -> &str {
		return &self.name;
	}

	fn resolve(&self, points: &mut Points, rules: &Rules) -> Option<Point> {
		debugln!("Resolve {}", self);

		if let Some(&value) = points.get(&self.name) {
			return Some(value);
		}

		let p1 = points
			.get(&self.p1_name)
			.copied()
			.or_else(|| find_rule(&self.p1_name, rules)?.resolve(points, rules))?;

		let value = Point {x: p1.x + self.distance.x, y: p1.y + self.distance.y};
		points.insert(self.name.clone(), value);
		return Some(value);
	}
}

impl fmt::Display for RelativeRule {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "RelativeRule: {} = {} + {}", self.name, self.p1_name, self.distance)
    }
}

#[derive(Debug, Clone)]
struct BetweenRule {
	name: String,
	p1_name: String,
	p2_name: String,
}

impl BetweenRule {
	fn parse(line: &str) -> Self {
		let parts: Vec<&str> = line
			.split(|c: char| c.is_whitespace())
			.filter(|p| !(p.is_empty() || p.contains("is") || p.contains("between") || p.contains("and")))
			.collect();

		return BetweenRule {
			name: parts[0].to_string(),
			p1_name: parts[1].to_string(),
			p2_name: parts[2].to_string(),
		};
	}
}

impl Rule for BetweenRule {
	fn name(&self) -> &str {
		return &self.name;
	}

	fn resolve(&self, points: &mut Points, rules: &Rules) -> Option<Point> {
		debugln!("Resolve {}", self);

		if let Some(&value) = points.get(&self.name) {
			return Some(value);
		}

		let p1 = points
			.get(&self.p1_name)
			.copied()
			.or_else(|| find_rule(&self.p1_name, rules)?.resolve(points, rules))?;

		let p2 = points
			.get(&self.p2_name)
			.copied()
			.or_else(|| find_rule(&self.p2_name, rules)?.resolve(points, rules))?;

		let value = Point {x: (p1.x + p2.x) / 2, y: (p1.y + p2.y) / 2};
		points.insert(self.name.clone(), value);
		return Some(value);
	}
}

impl fmt::Display for BetweenRule {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "BetweenRule: {} = {} + {}", self.name, self.p1_name, self.p2_name)
    }
}

fn parse_rule(line: &str) -> Option<Box<dyn Rule>> {
	match line {
		l if l.contains("between") => { Some(Box::new(BetweenRule::parse(line))) }
		l if l.contains("from") => { Some(Box::new(RelativeRule::parse(line))) }
		l if l.contains("at") => { Some(Box::new(AbsoluteRule::parse(line))) }
		_ => None,
	}
}

fn read_data(filename: &str) -> Rules {
	return fs::read_to_string(filename)
			.expect("Expected input file to exist")
			.lines()
			.filter_map(parse_rule)
			.collect();
}

fn part1(rules: &Rules) -> String {
	let mut points = Points::new();

	let shovel = find_rule("SHOVEL", rules)
				    .expect("Rule SHOVEL not found.")
    				.resolve(&mut points, rules)
    				.expect("Cannot resolve SHOVEL.");

	return format!("{}", shovel);
}

fn part2(rules: &Rules) -> String {
	let mut points = Points::new();

	let shovel = find_rule("X", rules)
				    .expect("Rule X not found.")
    				.resolve(&mut points, rules)
    				.expect("Cannot resolve X.");

	return format!("{}", shovel);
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
