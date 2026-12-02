use std::fs::File;
use std::io::BufReader;
use std::io::Read;

fn main()
{
	let f = File::open("input.txt").unwrap();
	let f = BufReader::new(f);

	let mut sum: u32 = 0;
	let mut prev: i32 = 1;

	for byte in f.bytes()
	{
		let b = byte.unwrap();
		
		let n = match b
		{
			b'r' => 1,
			b'o' => 2,
			b'y' => 3,
			b'g' => 4,
			b'b' => 5,
			b'v' => 6,
			_ => continue,
		};

		let mut steps = (n - prev).rem_euclid(6) as u32;

		if steps == 0
		{
			steps = 6;
		}

		sum += steps;

		prev = n;
	};
	println!("{}", sum);
}