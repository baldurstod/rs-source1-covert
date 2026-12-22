use crate::{
	mdl::StudioMdl,
	studiohdr::{StudioHdr2T, StudioHdrT},
};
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

fn covert_mdl(mdl: File) -> Result<(), Box<dyn std::error::Error>> {
	let mut reader = BufReader::new(mdl);
	let studio_mdl = StudioMdl {
		header: StudioHdrT::new(),
		header2: StudioHdr2T::new(),
		bones: Vec::new(),
	};

	studio_mdl.from_reader(&mut reader)?;

	Ok(())
}
