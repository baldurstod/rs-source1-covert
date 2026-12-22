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
mod write;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let input_mdl = File::open("var/warpops_style_1.mdl")?;
	let output_mdl = File::create("var/warpops_style_1_out.mdl")?;

	covert_mdl(input_mdl, output_mdl)?;

	Ok(())
}

fn covert_mdl(input_mdl: File, mut output_mdl: File) -> Result<(), Box<dyn std::error::Error>> {
	let mut reader = BufReader::new(input_mdl);
	let mut studio_mdl: StudioMdl = StudioMdl {
		header: StudioHdrT::new(),
		header2: StudioHdr2T::new(),
		bones: Vec::new(),
	};

	studio_mdl.from_reader(&mut reader)?;
	studio_mdl.to_writer(&mut output_mdl)?;

	Ok(())
}
