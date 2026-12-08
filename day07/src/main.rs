use std::env;
use std::fs;
use std::process;
use std::time::{Instant};
use std::fmt;
use std::collections::{HashMap};
use z3::{Solver, SatResult, ast::{Bool, Real}};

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

// For z3 solver: name: (x, y)
type Vars = HashMap<String, (Real, Real)>;

// get (or create) the z3 variables for a named point
fn z3var(vars: &mut Vars, name: &str) -> (Real, Real) {
	vars.entry(name.to_string())
		.or_insert_with(|| (
			Real::new_const(format!("{name}.x")),
			Real::new_const(format!("{name}.y")),
		))
		.clone()
}

// exact z3 constant
fn real(n: i64) -> Real {
	Real::from_rational(n, 1)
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
	fn constraints(&self, vars: &mut Vars) -> Vec<Bool>;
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

	// N is at C => N = C
	fn constraints(&self, vars: &mut Vars) -> Vec<Bool> {
		let (x, y) = z3var(vars, &self.name);
		vec![x.eq(real(self.p.x)), y.eq(real(self.p.y))]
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

	// N is d from P => N = P + d
	fn constraints(&self, vars: &mut Vars) -> Vec<Bool> {
		let (nx, ny) = z3var(vars, &self.name);
		let (px, py) = z3var(vars, &self.p1_name);
		vec![
			nx.eq(&px + real(self.distance.x)),
			ny.eq(&py + real(self.distance.y)),
		]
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

	// N is between A and B => 2·N = A + B
	fn constraints(&self, vars: &mut Vars) -> Vec<Bool> {
		let (nx, ny) = z3var(vars, &self.name);
		let (ax, ay) = z3var(vars, &self.p1_name);
		let (bx, by) = z3var(vars, &self.p2_name);
		vec![
			(&nx * real(2)).eq(&ax + &bx),
			(&ny * real(2)).eq(&ay + &by),
		]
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

// evaluate a z3 Real in the model as an integer (None if fractional)
fn as_int(model: &z3::Model, v: &Real) -> Option<i64> {
	let (n, d) = model.eval(v, true)?.as_rational()?;
	(d == 1).then_some(n)
}

fn part2(rules: &Rules) -> String {
	let solver = Solver::new();
	let mut vars = Vars::new();

	// every rule becomes z3 constraints on (x, y)
	for c in rules.iter().flat_map(|r| r.constraints(&mut vars)) {
		solver.assert(&c);
	}

	let (x, y) = vars.get("X").expect("Point X not found.").clone();

	//assert_eq!(solver.check(), SatResult::Sat, "Rules conflict (Unsat)");
	solver.check();
	let model = solver.get_model().expect("No model");
	let vx = as_int(&model, &x).expect("X.x is not an integer");
	let vy = as_int(&model, &y).expect("X.y is not an integer");

	// z3 returns *a* solution; make sure X can't be anything else
	//solver.assert(Bool::or(&[x.ne(real(vx)), y.ne(real(vy))]));
	//assert_eq!(solver.check(), SatResult::Unsat, "X is not uniquely determined");

	return format!("({vx},{vy})");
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
