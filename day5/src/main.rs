use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashSet;

fn main() {
	const PART2: bool = true;

	let file = File::open("src/input.txt").unwrap();
	let reader = BufReader::new(file);

	let input = reader.lines().next().unwrap().unwrap();
	let buttons: Vec<Box<dyn Fn(&i32) -> i32>> = input.split(" ").map(|but| button(but.to_string())).collect();

	let mut nums = HashSet::from([0_i32]);

	for i in 0.. {
		let mut newnums:HashSet<i32> = HashSet::new();

		for num in &nums {
			for button in &buttons{
				let newnum = button(num);
				if newnum < 10_000_i32 {newnums.insert(newnum);}
			}
		}

		println!("\n{}", i);
		newnums.iter().filter(|x| !nums.contains(x)).for_each(|x| print!("{}, ",x));

		let size = nums.len();
		nums.extend(newnums);

		if PART2 {
			// if we didn't add anything we can stop
			if size == nums.len() {break}
		} else {
			if i == 2 {break}
		}
	}

	let mut sum = 0;
	for num in nums{
		sum += num;
	}

	println!("\n{}", sum);
}

fn button(mut button: String) -> Box<dyn Fn(&i32) -> i32> {
	button = button[1..(button.len()-1)].to_string();
	match &button[0..1] {
		"*" => Box::new(button_mult(button[1..].parse().unwrap())),
		"/" => Box::new(button_div(button[1..].parse().unwrap())),
		"o" => Box::new(oct),
		"b" => Box::new(bksp),
		_ => {
			if let Some((lhs, rhs)) = button.split_once("->") {
				Box::new(
					button_replace(
						lhs.to_string(),
						rhs.to_string()
					)
				)
			} else {
				Box::new(button_append(button.parse().unwrap()))
			}
		}
	}
}
fn button_append(x: i32) -> impl Fn(&i32) -> i32 {
	// calculates the correct shift for a certain number. 1 digit-long numbers yield 10, 2 digit-long numbers yield 100...
	let shift = 10_i32.pow(x.checked_ilog10().unwrap_or(0) + 1);

	move |screen: &i32| screen * shift + x
}
fn button_mult(x: i32) -> impl Fn(&i32) -> i32 {
	move |screen: &i32| screen * x
}
fn button_div(x: i32) -> impl Fn(&i32) -> i32 {
	move |screen: &i32| screen / x
}
fn button_replace(from: String, to: String) -> impl Fn(&i32) -> i32 {
	move |screen: &i32| screen.to_string().replace(from.as_str(), to.as_str()).parse().unwrap()
}
fn oct(screen: &i32) -> i32 {
	format!("{:o}", screen).parse().unwrap()
}
fn bksp(screen: &i32) -> i32{
	screen / 10
}