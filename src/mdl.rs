use crate::studiobone::StudioBoneT;
use crate::studiocontroller::StudioController;
use crate::studiohdr::StudioHdr2T;
use crate::studiohdr::StudioHdrT;
use crate::studiohitboxset::StudioHitboxSet;
use crate::utils::SeekRead;
use crate::utils::SeekWrite;
use std::io::SeekFrom;
use std::println;

pub const BONE_STRUCT_SIZE: u64 = 216;
pub const CONTROLLER_STRUCT_SIZE: u64 = 14 * 4;
pub const HITBOX_SET_STRUCT_SIZE: u64 = 12;

pub struct StudioMdl {
	pub header: StudioHdrT,
	pub header2: StudioHdr2T,
	pub bones: Vec<StudioBoneT>,
	pub controllers: Vec<StudioController>,
	pub hitbox_sets: Vec<StudioHitboxSet>,
}

impl StudioMdl {
	pub fn new() -> Self {
		Self {
			header: StudioHdrT::new(),
			header2: StudioHdr2T::new(),
			bones: Vec::new(),
			controllers: Vec::new(),
			hitbox_sets: Vec::new(),
		}
	}

	pub fn from_reader(
		&mut self,
		rdr: &mut impl SeekRead,
	) -> Result<(), Box<dyn std::error::Error>> {
		self.header.from_reader(rdr)?;

		if self.header.studio_hdr2_index > 0 {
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

		let num_bone_controllers: u64;
		let bone_controller_index: u64;

		match u64::try_from(self.header.bone_controller_index).ok() {
			Some(value) => bone_controller_index = value,
			None => return Err(Box::from("unable to convert controller index")),
		}

		match u64::try_from(self.header.num_bone_controllers).ok() {
			Some(value) => num_bone_controllers = value,
			None => return Err(Box::from("unable to convert controller bone")),
		}

		for n in 0..num_bone_controllers {
			rdr.seek(SeekFrom::Start(
				bone_controller_index + n * CONTROLLER_STRUCT_SIZE,
			))?;
			let controller = StudioController::from_reader(rdr)?;
			self.controllers.push(controller);
		}

		let num_hitbox_sets: u64;
		let hitbox_set_index: u64;

		match u64::try_from(self.header.num_hitbox_sets).ok() {
			Some(value) => num_hitbox_sets = value,
			None => return Err(Box::from("unable to convert hitbox set count")),
		}

		match u64::try_from(self.header.hitbox_set_index).ok() {
			Some(value) => hitbox_set_index = value,
			None => return Err(Box::from("unable to convert hitbox set index")),
		}

		for n in 0..num_hitbox_sets {
			rdr.seek(SeekFrom::Start(
				hitbox_set_index + n * HITBOX_SET_STRUCT_SIZE,
			))?;
			let hitbox_set = StudioHitboxSet::from_reader(rdr)?;
			self.hitbox_sets.push(hitbox_set);
		}

		Ok(())
	}

	pub fn to_writer(
		&mut self,
		writer: &mut impl SeekWrite,
	) -> Result<(), Box<dyn std::error::Error>> {
		self.header.to_writer(writer)?;

		if self.header.studio_hdr2_index > 0 {
			self.header2.to_writer(writer)?;
		}

		let bone_index: u64;

		match u64::try_from(self.header.bone_index).ok() {
			Some(value) => bone_index = value,
			None => return Err(Box::from("unable to convert bone index")),
		}

		for (pos, bone) in self.bones.iter_mut().enumerate() {
			writer.seek(SeekFrom::Start(
				bone_index + (pos as u64) * BONE_STRUCT_SIZE,
			))?;

			bone.to_writer(writer)?;
		}

		let bone_controller_index: u64;

		match u64::try_from(self.header.bone_controller_index).ok() {
			Some(value) => bone_controller_index = value,
			None => return Err(Box::from("unable to convert controller index")),
		}

		for (pos, controller) in self.controllers.iter_mut().enumerate() {
			writer.seek(SeekFrom::Start(
				bone_controller_index + (pos as u64) * CONTROLLER_STRUCT_SIZE,
			))?;

			controller.to_writer(writer)?;
		}

		Ok(())
	}

	pub fn get_bone_offset(&mut self, id: u64) -> Result<u64, Box<dyn std::error::Error>> {
		let bone_index: u64;

		match u64::try_from(self.header.bone_index).ok() {
			Some(value) => bone_index = value,
			None => return Err(Box::from("unable to convert bone index")),
		}

		Ok(bone_index + id * BONE_STRUCT_SIZE)
	}

	pub fn get_header2_reserved_offset(&mut self) -> Result<u64, Box<dyn std::error::Error>> {
		let studio_hdr2_index: u64;

		match u64::try_from(self.header.studio_hdr2_index).ok() {
			Some(value) => studio_hdr2_index = value,
			None => return Err(Box::from("unable to convert header2 index")),
		}

		if studio_hdr2_index == 0 {
			return Ok(0);
		} else {
			return Ok(studio_hdr2_index + 8 * 4);
		}
	}
}
