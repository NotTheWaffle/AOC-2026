use std::fs::File;
use std::io::{BufRead, BufReader};
use std::time::Instant;

fn main() -> std::io::Result<()>{
	let start = Instant::now();
	let mut count = 0;
	// input1 for p1, input2 for p2
	let file = File::open("src/input2.txt")?;
	let reader = BufReader::new(file);

	for line in reader.lines() {
		let pattern: String = line?;
		// finds the first i such that pattern matches
		count += (1..).find(|&i| matches(&pattern, i)).unwrap();
	}
	println!("{}", count);

	let elapsed = start.elapsed();
	println!("Took: {:?}", elapsed);
	Ok(())
}

fn matches(pattern: &String, period: usize) -> bool{
	let mut key = vec!['?'; period];

	for (i, contents) in pattern.chars().enumerate(){
		if contents == '?' {continue;}
		if key[i % period] == '?' {
			key[i % period] = contents
		} else if contents != key[i % period] {
			return false;
		}
	}
	return true;
}
