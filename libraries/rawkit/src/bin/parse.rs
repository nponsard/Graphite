use std::{env::Args, fs::File, io::Read};

pub fn main() {
	env_logger::init();

	let args: Vec<String> = std::env::args().collect();

	let file = args.get(1).unwrap();

	let mut file = File::open(file).unwrap();
	// let mut buf = Vec::new();
	// file.read_to_end(&mut buf).unwrap();

	let res = rawkit::RawImage::decode(file).unwrap();
}
