use std::fs::File;
use std::io::{BufRead, BufReader};
use std::cmp::min;

fn main() -> std::io::Result<()>{
	let file = File::open("src/biginput.txt")?;
	let reader = BufReader::new(file);

	let lines: Vec<String> = reader.lines().collect::<Result<_, _>>()?;

	let height = lines.len();
	let width = lines.first().map(|s| s.chars().count()).unwrap_or(0);
	let mut grid: Vec<Vec<i32>> = vec![vec![0; width]; height];

	let mut y = 0;
	for line in lines.iter() {
		let mut x = 0;
		for c in line.chars(){
			if c == '#' {
				grid[y][x] = 1;
			} else {
				grid[y][x] = 0;
			}
			x += 1;
		}
		y += 1;
	}

	let mut count: i64 = 0;
	for y in 0..height-1 {
		println!("{}/{}", y, height);
		for x in 0..width-1 {

			if grid[y][x] == 0 {continue}

			for dx in 1..min(width-x, height-y){
				//const dy: usize = 0;
				for dy in 0..min(height-y-dx, x+1){
					if (grid[y+dy][x+dx] == 1) && (grid[y+dy+dx][x+dx-dy] == 1) && (grid[y+dx][x-dy] == 1){
						count += 1;
					}
				}
			}
		}
	}
	println!("{}", count);
	Ok(())
}