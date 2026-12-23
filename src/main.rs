use crate::{
	mdl::StudioMdl,
	studiobone::StudioBoneT,
	studiohdr::{HEADER2_RESERVED_STRUCT_SIZE, StudioHdr2T, StudioHdrT},
};
use std::{cmp, println};
use std::{fs::File, io::BufReader};

mod mdl;
mod read;
mod studiobone;
mod studiohdr;
mod utils;
mod write;

pub const DATA_LENGTH: usize = 32;

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let input_mdl = File::open("var/warpops_style_1.mdl")?;
	let output_mdl = File::create("var/warpops_style_1_out.mdl")?;

	let test = "Testing with a very long string to see if we have an overflow. Are we here yet ? Not quite, we are one hundred chars in and the buffer is two hundred twenty four chars long. The first pipe is included, the second is dropped|| See ? No you don't see this part in the file.".as_bytes();

	let mut data: [u8; DATA_LENGTH] = [0; DATA_LENGTH];
	data.copy_from_slice(&test[..DATA_LENGTH]);
	covert_mdl(input_mdl, output_mdl, data)?;

	Ok(())
}

fn covert_mdl(
	input_mdl: File,
	mut output_mdl: File,
	data: [u8; DATA_LENGTH],
) -> Result<(), Box<dyn std::error::Error>> {
	let mut reader = BufReader::new(input_mdl);
	let mut studio_mdl: StudioMdl = StudioMdl {
		header: StudioHdrT::new(),
		header2: StudioHdr2T::new(),
		bones: Vec::new(),
	};

	studio_mdl.from_reader(&mut reader)?;

	let len = cmp::min(data.len(), HEADER2_RESERVED_STRUCT_SIZE);
	studio_mdl.header2.reserved[..len].copy_from_slice(&data[..len]);

	covert_bones(&mut studio_mdl, data)?;

	studio_mdl.to_writer(&mut output_mdl)?;

	Ok(())
}

fn covert_bones(
	mdl: &mut StudioMdl,
	data: [u8; DATA_LENGTH],
) -> Result<(), Box<dyn std::error::Error>> {
	for bone in mdl.bones.iter_mut() {
		let mut index = 0;
		bone.pos = covert_vec3(bone.pos, data, &mut index)?;
		bone.quat = covert_vec4(bone.quat, data, &mut index)?;
		bone.rot = covert_vec3(bone.rot, data, &mut index)?;
		bone.pos_scale = covert_vec3(bone.pos_scale, data, &mut index)?;
		bone.rot_scale = covert_vec3(bone.rot_scale, data, &mut index)?;
		bone.pose_to_bone = covert_mat3x4(bone.pose_to_bone, data, &mut index)?;
		bone.q_lignment = covert_vec4(bone.q_lignment, data, &mut index)?;
	}

	Ok(())
}

fn covert_vec3(
	mut vec: [f32; 3],
	data: [u8; DATA_LENGTH],
	index: &mut usize,
) -> Result<[f32; 3], Box<dyn std::error::Error>> {

	for n in 0..3 {
		let mut bytes = vec[n].to_le_bytes();
		println!("bytes {:?} index {index}", bytes);
		bytes[0] = data[*index + n];
		vec[n] = f32::from_le_bytes(bytes);
	}
	*index += 3;

	Ok(vec)
}

fn covert_vec4(
	mut vec: [f32; 4],
	data: [u8; DATA_LENGTH],
	index: &mut usize,
) -> Result<[f32; 4], Box<dyn std::error::Error>> {

	for n in 0..4 {
		let mut bytes = vec[n].to_le_bytes();
		println!("bytes {:?} index {index}", bytes);
		bytes[0] = data[*index + n];
		vec[n] = f32::from_le_bytes(bytes);
	}
	*index += 4;

	Ok(vec)
}

fn covert_mat3x4(
	mut vec: [f32; 12],
	data: [u8; DATA_LENGTH],
	index: &mut usize,
) -> Result<[f32; 12], Box<dyn std::error::Error>> {

	for n in 0..12 {
		let mut bytes = vec[n].to_le_bytes();
		println!("bytes {:?} index {index}", bytes);
		bytes[0] = data[*index + n];
		vec[n] = f32::from_le_bytes(bytes);
	}
	*index += 12;

	Ok(vec)
}
