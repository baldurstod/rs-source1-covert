use crate::mdl::read_mdl;
use std::{fs::File, io::BufReader};

mod mdl;
mod read;
mod studiobone;
mod studiohdr;
mod utils;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let f = File::open("var/warpops_style_1.mdl")?;

	covert_mdl(f)?;

	Ok(())
}

fn covert_mdl(mut mdl: File) -> Result<(), Box<dyn std::error::Error>> {

	let mut reader = BufReader::new(mdl);

	read_mdl(&mut reader)?;

	Ok(())
}
