use std::io::{Seek, SeekFrom};
use std::{
	fs::File,
};

use crate::studio::{Studiohdr2T, StudiohdrT};

const BONE_STRUCT_SIZE: u32 = 216;

pub fn read_mdl(mut mdl: File) -> Result<(), Box<dyn std::error::Error>> {
	let header = StudiohdrT::from_reader(&mdl)?;

	if header.studiohdr2index != 0 {
		mdl.seek(SeekFrom::Start(408))?;
		Studiohdr2T::from_reader(&mdl)?;
	}

	Ok(())
}
