use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::{HashSet, HashMap};
use std::cmp::max;

const N: usize = 41;

fn main() {
	let file = File::open("src/input.txt").unwrap();
	let reader = BufReader::new(file);

	let mut neighbors: HashMap<usize, HashSet<usize>> = HashMap::new();

	reader.lines()
		.map(|line| line.unwrap())
		.for_each(|line: String| parseline(line, &mut neighbors));

	//neighbors.iter().for_each(|friends| println!("{:?}", friends));

	let corner = neighbors.iter().filter(|(_, x)| x.len() == 2).next().unwrap();
	// TODO 41 should be dynamic and based on the sqrt of neighbors.len but i don't care
	let mut map = [[0; N]; N];
	map[0][0] = *corner.0;
	for sum in 0..(2 * N - 1){
		for x in 0..N{
			if sum < x {continue;}
			let y = sum-x;
			if x == 0 && y == 0 {continue;}
			if y >= N {continue;}
			populate_square(x, y, &mut neighbors, &mut map);
		}
	}
	println!("Center Tile: {}", map[20][20]);

	let mut onepos : (usize, usize) = (0, 0);
	let mut twopos : (usize, usize) = (0, 0);
	let mut threepos : (usize, usize) = (0, 0);
	let mut anspos : (usize, usize) = (0, 0);

	for x in 0..N{
		for y in 0..N{
			if map[y][x] == 1{
				onepos = (x, y);
			}
			if map[y][x] == 2{
				twopos = (x, y);
			}
			if map[y][x] == 3{
				threepos = (x, y);
			}
			if map[y][x] == 2026{
				anspos = (x, y);
			}
		}
	}

	println!("pos of 1: {:?}", onepos);
	println!("pos of 2: {:?}", twopos);
	println!("pos of 3: {:?}", threepos);
	println!("pos of 2026: {:?}", anspos);
	// and then i used this desmos graph to solve for it
	// https://www.desmos.com/calculator/rh4okwhrqo
}

fn print_map(map: &mut [[usize; N]; N]){
	for row in map{
		println!("{:?}", row);
	}
}

fn populate_square(x: usize, y: usize, neighbors: &mut HashMap<usize, HashSet<usize>>, map: &mut [[usize; N]; N]){
	if x == 0 && y == 0 {
		panic!();
	} else if x == 0 {
		let candidates = neighbors.get(&map[y-1][x]).unwrap();
		// should only have two options please (or one)
		if (candidates.len() == 1) {
			map[y][x] = *(candidates.iter().next().unwrap());
		} else {
			map[y][x] =
				if y == 1 {
					// randomly choose one of the options available
					*(candidates.iter().next().unwrap())
				} else {
					let bad_list = neighbors.get(&map[y-2][x+1]).unwrap();
					*(candidates.iter().filter(|x| !bad_list.contains(x)).next().unwrap())
				};
		}
		neighbors.get_mut(&map[y][x]).unwrap().remove(&map[y-1][x]);
		neighbors.get_mut(&map[y-1][x]).unwrap().remove(&map[y][x]);
	} else if y == 0 {
		let candidates = neighbors.get(&map[y][x-1]).unwrap();
		if (candidates.len() == 1) {
			map[y][x] = *(candidates.iter().next().unwrap());
		} else {
			// should only have two options please
			map[y][x] =
				if x == 1 {
					// randomly choose one of the options available
					*(candidates.iter().next().unwrap())
				} else {
					let bad_list = neighbors.get(&map[y+1][x-2]).unwrap();
					*(candidates.iter().filter(|x| !bad_list.contains(x)).next().unwrap())
				};
		}
		neighbors.get_mut(&map[y][x]).unwrap().remove(&map[y][x-1]);
		neighbors.get_mut(&map[y][x-1]).unwrap().remove(&map[y][x]);
	} else {
		let bottom_candidates = neighbors.get(&map[y-1][x]).unwrap();
		let left_candidates = neighbors.get(&map[y][x-1]).unwrap();
		let me = *((left_candidates & bottom_candidates).iter().next().unwrap());
		map[y][x] = me;
		// remove done connections
		neighbors.get_mut(&map[y][x]).unwrap().remove(&map[y-1][x]);
		neighbors.get_mut(&map[y][x]).unwrap().remove(&map[y][x-1]);
		neighbors.get_mut(&map[y-1][x]).unwrap().remove(&map[y][x]);
		neighbors.get_mut(&map[y][x-1]).unwrap().remove(&map[y][x]);
	}


}

fn parseline(line: String, neighbors: &mut HashMap<usize, HashSet<usize>>) {
	if let Some((index, rightmess)) = line.split_once("-") {
		let left_index: usize = index.parse().unwrap();
		rightmess.split(",")
			.map(|right| right.parse::<usize>().unwrap())
			.for_each(|right_index| {
				// theres probably a better way to do this but whatever
				if neighbors.contains_key(&left_index) {
					neighbors.get_mut(&left_index).unwrap().insert(right_index);
				} else {
					neighbors.insert(left_index, HashSet::from([right_index]));
				}
				if neighbors.contains_key(&right_index) {
					neighbors.get_mut(&right_index).unwrap().insert(left_index);
				} else {
					neighbors.insert(right_index, HashSet::from([left_index]));
				}
			}
		);
	} else {
		panic!();
	}
}