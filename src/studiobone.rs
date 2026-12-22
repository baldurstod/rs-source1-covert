use crate::read::ReadVec3;
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Read;

pub struct StudioBoneT {
	// mstudiobone_t
	sz_name_index: i32,
	parent: i32,               // parent bone
	bone_controller: [i32; 6], // bone controller index, -1 == none

	// default values
	pos: [f32; 3],
	quat: [f32; 4],
	rot: [f32; 3],
	// compression scale
	pos_scale: [f32; 3],
	rot_scale: [f32; 3],

	pose_to_bone: [f32; 12],
	q_lignment: [f32; 4],
	flags: i32,
	proctype: i32,
	procindex: i32,      // procedural rule
	physicsbone: i32,    // index into physically simulated bone
	surfacepropidx: i32, // index into string tablefor property name
	contents: i32,       // See BSPFlags.h for the contents flags

	unused: [i32; 8], // remove as appropriate
}

impl StudioBoneT {
	pub fn from_reader(rdr:&mut  impl Read) -> Result<Self, Box<dyn std::error::Error>> {
		let sz_name_index = rdr.read_i32::<LittleEndian>()?;
		let parent = rdr.read_i32::<LittleEndian>()?;
		let mut bone_controller: [i32; 6] = [0; 6];

		for n in 0..6 {
			bone_controller[n] = rdr.read_i32::<LittleEndian>()?;
		}

		let pos: [f32; 3] = rdr.read_vec3::<LittleEndian>()?;
		let quat: [f32; 4] = rdr.read_vec4::<LittleEndian>()?;
		let rot: [f32; 3] = rdr.read_vec3::<LittleEndian>()?;
		let pos_scale: [f32; 3] = rdr.read_vec3::<LittleEndian>()?;
		let rot_scale: [f32; 3] = rdr.read_vec3::<LittleEndian>()?;
		let pose_to_bone: [f32; 12] = rdr.read_mat3x4::<LittleEndian>()?;
		let q_lignment: [f32; 4] = rdr.read_vec4::<LittleEndian>()?;
		let flags = rdr.read_i32::<LittleEndian>()?;
		let proctype = rdr.read_i32::<LittleEndian>()?;
		let procindex = rdr.read_i32::<LittleEndian>()?;
		let physicsbone = rdr.read_i32::<LittleEndian>()?;
		let surfacepropidx = rdr.read_i32::<LittleEndian>()?;
		let contents = rdr.read_i32::<LittleEndian>()?;

		let mut unused: [i32; 8] = [0; 8];

		for n in 0..8 {
			unused[n] = rdr.read_i32::<LittleEndian>()?;
		}

		Ok(StudioBoneT {
			sz_name_index,
			parent,
			bone_controller,
			pos,
			quat,
			rot,
			pos_scale,
			rot_scale,
			pose_to_bone,
			q_lignment,
			flags,
			proctype,
			procindex,
			physicsbone,
			surfacepropidx,
			contents,
			unused,
		})
	}
}
