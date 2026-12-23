use crate::read::ReadVec3;
use crate::write::WriteVec3;
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::io::{Read, Write};

pub struct StudioBoneT {
	// mstudiobone_t
	sz_name_index: i32,
	parent: i32,               // parent bone
	bone_controller: [i32; 6], // bone controller index, -1 == none

	// default values
	pub pos: [f32; 3],
	pub quat: [f32; 4],
	pub rot: [f32; 3],
	// compression scale
	pub pos_scale: [f32; 3],
	pub rot_scale: [f32; 3],

	pub pose_to_bone: [f32; 12],
	pub q_lignment: [f32; 4],
	flags: i32,
	proctype: i32,
	procindex: i32,      // procedural rule
	physicsbone: i32,    // index into physically simulated bone
	surfacepropidx: i32, // index into string tablefor property name
	contents: i32,       // See BSPFlags.h for the contents flags

	unused: [i32; 8], // remove as appropriate
}

impl StudioBoneT {
	pub fn from_reader(rdr: &mut impl Read) -> Result<Self, Box<dyn std::error::Error>> {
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

	pub fn to_writer(&mut self, writer: &mut impl Write) -> Result<(), Box<dyn std::error::Error>> {
		writer.write_i32::<LittleEndian>(self.sz_name_index)?;
		writer.write_i32::<LittleEndian>(self.parent)?;

		for n in 0..6 {
			writer.write_i32::<LittleEndian>(self.bone_controller[n])?;
		}

		writer.write_vec3::<LittleEndian>(self.pos)?;
		writer.write_vec4::<LittleEndian>(self.quat)?;
		writer.write_vec3::<LittleEndian>(self.rot)?;
		writer.write_vec3::<LittleEndian>(self.pos_scale)?;
		writer.write_vec3::<LittleEndian>(self.rot_scale)?;
		writer.write_mat3x4::<LittleEndian>(self.pose_to_bone)?;
		writer.write_vec4::<LittleEndian>(self.q_lignment)?;
		writer.write_i32::<LittleEndian>(self.flags)?;
		writer.write_i32::<LittleEndian>(self.proctype)?;
		writer.write_i32::<LittleEndian>(self.procindex)?;
		writer.write_i32::<LittleEndian>(self.physicsbone)?;
		writer.write_i32::<LittleEndian>(self.surfacepropidx)?;
		writer.write_i32::<LittleEndian>(self.contents)?;

		for n in 0..8 {
			writer.write_i32::<LittleEndian>(self.unused[n])?;
		}

		Ok(())
	}
}
