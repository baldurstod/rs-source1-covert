use crate::studiobone::StudioBoneT;
use crate::studiohdr::StudioHdrT;
use crate::utils::SeekRead;
use std::io::{SeekFrom};

pub const BONE_STRUCT_SIZE: u64 = 216;

pub fn read_mdl(mdl: &mut  impl SeekRead) -> Result<(), Box<dyn std::error::Error>> {
	let mut header = StudioHdrT::from_reader(mdl)?;

	if header.num_bones > 0 {
		mdl.seek(SeekFrom::Start(408))?;
	}

	let bone_index: u64;
	let num_bones: u64;

	match u64::try_from(header.bone_index).ok() {
		Some(value) => bone_index = value,
		None => panic!("origin not found!"),
	}

	match u64::try_from(header.num_bones).ok() {
		Some(value) => num_bones = value,
		None => panic!("origin not found!"),
	}

	for n in 0..num_bones {
		mdl.seek(SeekFrom::Start(bone_index + n * BONE_STRUCT_SIZE))?;
		let bone = StudioBoneT::from_reader(mdl)?;
		header.bones.push(bone);
	}

	/*
	if header.studiohdr2index != 0 {
		mdl.seek(SeekFrom::Start(408))?;
		Studiohdr2T::from_reader(&mdl)?;
	}
	*/

	Ok(())
}
