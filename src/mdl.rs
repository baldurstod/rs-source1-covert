use crate::studiobone::StudioBoneT;
use crate::studiohdr::StudioHdr2T;
use crate::studiohdr::StudioHdrT;
use crate::utils::SeekRead;
use std::io::SeekFrom;

pub const BONE_STRUCT_SIZE: u64 = 216;

pub struct StudioMdl {
	pub header: StudioHdrT,
	pub header2: StudioHdr2T,
	pub bones: Vec<StudioBoneT>,
}

impl StudioMdl {
	pub fn from_reader(
		mut self,
		rdr: &mut impl SeekRead,
	) -> Result<(), Box<dyn std::error::Error>> {
		self.header.from_reader(rdr)?;

		if self.header.studiohdr2index > 0 {
			self.header2.from_reader(rdr)?;
		}

		let bone_index: u64;
		let num_bones: u64;

		match u64::try_from(self.header.bone_index).ok() {
			Some(value) => bone_index = value,
			None => return Err(Box::from("unable to convert bone index")),
		}

		match u64::try_from(self.header.num_bones).ok() {
			Some(value) => num_bones = value,
			None => return Err(Box::from("unable to convert num bone")),
		}

		for n in 0..num_bones {
			rdr.seek(SeekFrom::Start(bone_index + n * BONE_STRUCT_SIZE))?;
			let bone = StudioBoneT::from_reader(rdr)?;
			self.bones.push(bone);
		}

		Ok(())
	}
}
