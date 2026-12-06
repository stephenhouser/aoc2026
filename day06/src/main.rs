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

// Position of `target` in the matrix as (row, col).
fn find_map(map: &[Vec<u64>], target: u64) -> (i64, i64) {
	return map.iter().enumerate().find_map(|(r, row)| {
    	row.iter()
            .position(|&id| id == target)
            .map(|c| (r as i64, c as i64))
    	})
		.unwrap();
}

// All 8 orientations: each corner paired with each of its two adjacent corners.
fn orientations(corners: &[u64], distances: &HashMap<u64, HashMap<u64, u64>>) -> Vec<(u64, u64)> {
    let mut pairs = Vec::new();
    for &a in corners {
        let mut others: Vec<u64> = corners.iter().copied().filter(|&c| c != a).collect();
        others.sort_by_key(|c| distances[&a][c]);   // two nearest are adjacent, last is diagonal
        pairs.push((a, others[0]));
        pairs.push((a, others[1]));
    }
    
	return pairs;
}

// Find where `target` sits, given known (id, row, col) positions of other nodes.
fn find_goal(graph: &Graph, landmarks: &[(u64, i64, i64)], target: u64) -> (i64, i64) {
    let corners = graph.get_corners();
    let distances: HashMap<u64, HashMap<u64, u64>> =
        corners.iter().map(|&c| (c, bfs(c, graph))).collect();

    let (id0, r0, c0) = landmarks[0];

    for (tl, tr) in orientations(&corners, &distances) {
        let map = graph.to_matrix(tl, &distances[&tl], tr, &distances[&tr]);

        // shift from map coords to known coords, anchored on the first known point
        let (r, c) = find_map(&map, id0);
        let off = (r0 - r, c0 - c);

        // right orientation if every known point lands where expected
        let fits = landmarks
            .iter()
            .all(|&(id, kr, kc)| find_map(&map, id) == (kr - off.0, kc - off.1));

        if fits {
            let (r, c) = find_map(&map, target);
            return (r + off.0, c + off.1);
        }
    }

    return (0, 0);
}

fn part2(graph: &Graph) -> String {
	let landmarks = if graph.nodes.len() <= 10 {
		// test input
		[(1, 11, 20), (2, 10, 22), (3, 12, 20)]
	} else {
		// live input
		[(1, 47, 30), (2, 29, 59), (3, 56, 35)]
	};

	let goal = if graph.nodes.len() <= 10 { 7 } else { 2026 };

	let (r, c) = find_goal(graph, &landmarks, goal);
	return format!("{r},{c}");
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
