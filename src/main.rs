use crate::mdl::read_mdl;
use std::fs::File;

mod mdl;
mod studio;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let f = File::open("var/warpops_style_1.mdl")?;

	covert_mdl(f)?;

	Ok(())
}

fn covert_mdl(mdl: File) -> Result<(), Box<dyn std::error::Error>> {
	read_mdl(mdl)?;

	Ok(())
}
