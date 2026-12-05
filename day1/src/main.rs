use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> std::io::Result<()>{
	let file = File::open("src/input.txt")?;
	let reader = BufReader::new(file);
	let mut data = [0; 1000];

	for line in reader.lines() {
		let num: usize = (line?).parse().unwrap();
		data[num] += 1;
	}
	let mut max1: i32 = 2000;
	let mut max2: i32 = 2000;
	let mut max3: i32 = 2000;
	let mut max1i: usize = 0;
	let mut max2i: usize = 0;
	let mut max3i: usize = 0;
	for (i, d) in data.iter().enumerate(){
		if *d == 0 {
			continue;
		}
		if *d < max3{
			if *d < max2{
				max3 = max2;
				max3i = max2i;
				if *d < max1{
					max2 = max1;
					max1 = *d;
					max2i = max1i;
					max1i = i;
				} else {
					max2 = *d;
					max2i = i;
				}
			} else {
				max3 = *d;
				max3i = i;
			}
		}
	}
	println!("{}", max1i * max2i * max3i);
	Ok(())
}