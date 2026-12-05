fn main() {
	// roygbvroygbvroygbvroygbv
	let mut input = "obovrbrrorbybvborbybobrrbyoryyorbboyrybyyryvbyvoryyboyrbrvoobyrbroryoyobvvyooybbyvorvryvroororoooobbyvyryvboryyvbyvvorrbbryobooovvvyrvbobryyvbrobrrybbryrovbvoorooyrrborbrobrrbyvrryyrooborvrvrvrrrbryroybbrybyorbvyrrrybybrroyborryoyrboobbyybbyyvooryrrbvvborybyrororovyvvroyboybvovovvbrvvvoybbrrryoryrbyrbroboyorboyvvyrvbrvyrorryoovyrbrrobrrooobybbbbbbyoyorryrrovbyybbbyroobbyryroorvbvrrbboyyyrvbobybvybyyrrorbyyyyboyyybvryvoobvybovobrrrovbovrvoyrvvbyobbyorbbrybbyryyvovobororyrvyrrroyyvbyyorrrrrbyyryyoovvrrovobovoyyrobboyobybvryybyybyrbovooyyvrrrbrrybooybrvyyoryyoroyybvyvorvvbyyoyvovbbyrvbovrbyvoyrvbvvooyoryyrrbbbyobovrvvyoyrrbyyrvvbybvyobovbyyvorobrybbrorrbbbrvorvoyyybryrrrrbrobyyyrbbryvvobbbvybvvbrrbbrrrorrvyrbbrrbrrrbvbvbrbbbyvrorvoyovroyyryyvbbyybvoyybbyrobyobrbvbyybyyryrvbyrbrbrbyorybyyorryybrrbrbvyyvbbvyybvyoobyrvbovborbbyoybrrvyyvbyvrborvrbbbryvyryyoyvrvyrvyyrrybrorovovbvvvobooyvrvbyyoyrybrrobbvybvvvbryobboyrbrbyoyvvvboybrbrbbobybyyrbroyvbyvovrvbvbooovovbryobovrrryoryrybrybbvrvyrbvybrbrobobbyovrbbrrbbbryyorrbbvbyyorvvrrbbbborbovvrovvorooorro".to_string();
	//let mut input: String = "roygbvroygbvroygbv".to_string();
	let mut pos = 0;
	let mut dist = 0;

	let part2 = true;
	if (part2){
		let mut occ = [0; 6];
		for c in input.chars(){
			let nextpos = match c{
				'r' => 0,
				'o' => 1,
				'y' => 2,
				'g' => 3,
				'b' => 4,
				'v' => 5,
				_ => 6
			};
			occ[nextpos] += 1;
		}
		let mut input1 = String::new();
		input1.push_str(&"r".repeat(occ[0]));
		input1.push_str(&"v".repeat(occ[5]));
		input1.push_str(&"b".repeat(occ[4]));
		input1.push_str(&"g".repeat(occ[3]));
		input1.push_str(&"y".repeat(occ[2]));
		input1.push_str(&"o".repeat(occ[1]));
		input = input1.clone();
	}

	for c in input.chars(){
		let nextpos = match c{
			'r' => 0,
			'o' => 1,
			'y' => 2,
			'g' => 3,
			'b' => 4,
			'v' => 5,
			_ => 6
		};

		dist += (nextpos - pos + 5) % 6 + 1;
		pos = nextpos;
	}

	println!("{}",dist);
}
