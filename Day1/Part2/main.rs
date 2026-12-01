use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;

fn main()
{
	// Find 3 most common int in a list and multiply them together
	
	// FIRST SOLUTION:
		// Iteratre through the list and count the occurrences of each int
	
	let f = File::open("input.txt").unwrap();
	let f = BufReader::new(f);

	let mut containers: HashMap<i64, usize> = HashMap::new();

	for line in f.lines() {
		let num: i64 = line.unwrap().parse().unwrap();
		*containers.entry(num).or_insert(0) += 1;
	}

	let mut v: Vec<(&i64, &usize)> = containers.iter().collect();
	// Part 2 is just changing the sorting order by changing 1 variable ;(
	v.sort_unstable_by(|a, b| a.1.cmp(&b.1));
	v.truncate(3);

	println!("top 3: {:?}", v);
    let product: i64 = v.iter().map(|&(val, _)| val).product();
    println!("answer: {}", product);
}
