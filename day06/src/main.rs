use std::env;
use std::fs;
use std::process;
use std::time::{Instant};
use std::collections::{HashMap, HashSet, VecDeque};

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

#[derive(Debug, Clone)]
struct Node {
	id: u64,
	links: HashSet<u64>,
}

impl Node {
	fn new(id: u64) -> Self {
		Node { 
			id: id, 
			links: HashSet::new(),
		}
	}

	fn parse(s: &str) -> Self {
		let parts: Vec<u64> = s.split(['-', ','])
			.map(|n| n.trim().parse().unwrap())
			.collect();

		Node { 
			id: parts[0], 
			links: parts[1..].iter().copied().collect(),
		}
	}

	fn connect(&mut self, other_id: u64) -> bool {
		return self.links.insert(other_id);
	}

	fn is_corner(&self) -> bool {
		return self.links.len() == 2;
	}

	#[allow(unused)]
	fn is_edge(&self) -> bool {
		return self.links.len() == 3 || self.links.len() == 2;
	}
}

#[derive(Debug)]
struct Graph {
	nodes: HashMap<u64, Node>,
}

impl Graph {
	fn from_nodes(nodes_vec: &[Node]) -> Self {
		let mut nodes: HashMap<u64, Node> =
			nodes_vec.iter().map(|n| (n.id, n.clone())).collect();

		for node in nodes_vec {
			for &link in &node.links {
				nodes.entry(link)
					.or_insert_with(|| Node::new(link))
					.connect(node.id);
			}
		}

		return Graph { nodes };
	}

	fn get_corners(&self) -> Vec<u64> {
		return self.nodes.iter()
					.filter(|(_, n)| n.is_corner())
					.map(|(id, _)| id.clone() )
					.collect();
	}

	fn to_matrix(&self, _top_left: u64 , tl_distances: &HashMap<u64, u64>,
						top_right: u64, tr_distances: &HashMap<u64, u64>) -> Vec<Vec<u64>> {

		// let tl_distances = bfs(top_left, self);
		// let tr_distances = bfs(top_right, self);

		let width = tl_distances[&top_right];
		let height = *tl_distances.values().max().unwrap() - width;
		
		// make a fixed size map
		let mut map = vec![vec![0; (height + 1) as usize]; (width + 1) as usize];
		for (&id, &tl_distance) in tl_distances {
			let tr_distance = tr_distances[&id];
			let x = (tl_distance + width - tr_distance) / 2;
			let y = (tl_distance + tr_distance - width) / 2;
			map[y as usize][x as usize] = id;
		}

		return map;
	}

	#[allow(unused)]
	fn show(&self) {
		let mut ids: Vec<&u64> = self.nodes.keys().collect();
		ids.sort();
	
		for id in ids {
			let mut links: Vec<&u64> = self.nodes[id].links.iter().collect();
			links.sort();
			println!("{id:4}: {links:?}");
		}
	}
}

// return distance to all other nodes from node with id
fn bfs(start: u64, graph: &Graph) -> HashMap<u64, u64> {	
	let mut queue = VecDeque::new();
	let mut distances = HashMap::new();

	distances.insert(start, 0);
	queue.push_back((start, 0));

	while let Some((id, distance)) = queue.pop_front() {
		// add result for each button function
		if let Some(node) = graph.nodes.get(&id) {
			for &next in &node.links {
				if !distances.contains_key(&next) {
					distances.insert(next, distance + 1);
					queue.push_back((next, distance + 1));
				}
			}
		}	
	}

	return distances;
}

fn read_data(filename: &str) -> Graph {
	let nodes: Vec<Node> = fs::read_to_string(filename)
		.expect("Expected input file to exist")
		.lines()
		.map(Node::parse)
		.collect();

	return Graph::from_nodes(&nodes);
}

/* Return node id that is in center of graph  */
// 1681 too high
// 1196 -- doh, type in the right thing
fn part1(graph: &Graph) -> u64 {
	// graph.show();
	let corners = graph.get_corners();

	// map corners to hash map of distance to all other nodes
	let distances: Vec<HashMap<u64, u64>> =
			corners.iter().map(|&c| bfs(c, graph)).collect();

	// find node that is equidistant from the corners
	// for each node; find distance to corner 0
	//		return true if distance from all other corners is the same
	return graph.nodes.keys()
					.find(|id| distances.iter()
										.all(|d| d.get(id) == distances[0].get(id)))
					.copied()
					.unwrap() as u64;
}

fn part2(graph: &Graph) -> u64 {

	// let test = vec![(1, 11, 20), (2, 10, 22), (3, 12, 20)];
	// let test_n = 7; // (7, 12, 22);
	let test = vec![(1, 47, 30), (2, 29, 59), (3, 56, 35)];
	let test_n = 2026; // (2026, )

	let corners = graph.get_corners();
	let distances: HashMap<u64, HashMap<u64, u64>> =
			corners.iter()
					.map(|&c| (c, bfs(c, graph)))
					.collect();

	let mut pairs = Vec::new();
	for i in 0..corners.len() {
		for j in 0..corners.len() {
			if i != j {
				let distance = distances[&corners[i]][&corners[j]];
				pairs.push((corners[i], corners[j], distance))
			}
		}
	}

	// find adjacent corners and this all orientations
	let diag = pairs.iter().map(|&(_, _, d)| d).max().unwrap();
	let adjacent: Vec<(u64, u64)> = pairs
		.iter()
		.filter(|&&(_, _, d)| d < diag)
		.map(|&(a, b, _)| (a, b))
		.collect();

	// for each orientation...
	for &(tl, tr) in &adjacent {
		// println!("corner pairs {:?}", adjacent);
		let map = graph.to_matrix(tl, &distances[&tl], tr, &distances[&tr]);

		let first = test[0];
		let second = test[1];
		let third = test[2];

		let check1 = (first.1 as i64 - second.1 as i64, first.2 as i64 - second.2 as i64);
		let check2 = (first.1 as i64 - third.1 as i64, first.2 as i64 - third.2 as i64);

		let a = map.iter().enumerate().find_map(|(y, row)| {
			row.iter().position(|&id| id == first.0).map(|x| (y, x))
		}).unwrap();
		// print!("\ta={:?}", a);

		let b = map.iter().enumerate().find_map(|(y, row)| {
			row.iter().position(|&id| id == second.0).map(|x| (y, x))
		}).unwrap();
		// print!("\tb={:?}", b);

		let c = map.iter().enumerate().find_map(|(y, row)| {
			row.iter().position(|&id| id == third.0).map(|x| (y, x))
		}).unwrap();
		// print!("\tc={:?}", c);

		let ab = (a.0 as i64 - b.0 as i64, a.1 as i64 - b.1 as i64);
		let ac = (a.0 as i64 - c.0 as i64, a.1 as i64 - c.1 as i64);


		if ab == check1 && ac == check2{
			// for row in &map {
			// 	println!("{:?}", row);
			// }

			let goal = map.iter().enumerate().find_map(|(y, row)| {
				row.iter().position(|&id| id == test_n).map(|x| (y, x))
			}).unwrap();
	
			let off = (first.1 as i64 - a.0 as i64, first.2 as i64 - a.1 as i64);
			let fin = (goal.0 as i64 + off.0, goal.1 as i64 + off.1);
			// println!("\ta={:?} goal={:?} : first={:?} + {:?} => {:?}", a, goal, first, off, fin);

			println!("{},{}", fin.0, fin.1);
		}
	}


	// let map = graph.to_matrix();
	// println!("{:?}", map);

	return graph.nodes.len() as u64;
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
