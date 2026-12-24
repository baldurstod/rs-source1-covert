use crate::read::ReadVec3;
use crate::write::WriteVec3;
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::io::{Read, Write};

const MAX_NUM_LODS: usize = 8;

pub struct VertexFileHeader {
	//vertexFileHeader_t
	pub id: i32,                               // MODEL_VERTEX_FILE_ID
	pub version: i32,                          // MODEL_VERTEX_FILE_VERSION
	pub checksum: i32, // same as studiohdr_t, ensures sync      ( Note: maybe long instead of int in versions other than 4. )
	pub num_lods: i32, // num of valid lods
	pub num_lod_vertexes: [i32; MAX_NUM_LODS], // num verts for desired root lod
	pub num_fixups: i32, // num of vertexFileFixup_t
	pub fixup_table_start: i32, // offset from base to fixup table
	pub vertex_data_start: i32, // offset from base to vertex block
	pub tangent_data_start: i32, // offset from base to tangent block
}

impl VertexFileHeader {
	pub fn new() -> Self {
		Self {
			id: 0,
			version: 0,
			checksum: 0,
			num_lods: 0,
			num_lod_vertexes: [0; MAX_NUM_LODS],
			num_fixups: 0,
			fixup_table_start: 0,
			vertex_data_start: 0,
			tangent_data_start: 0,
		}
	}

	pub fn from_reader(&mut self, rdr: &mut impl Read) -> Result<(), Box<dyn std::error::Error>> {
		self.id = rdr.read_i32::<LittleEndian>()?;
		self.version = rdr.read_i32::<LittleEndian>()?;
		self.checksum = rdr.read_i32::<LittleEndian>()?;
		self.num_lods = rdr.read_i32::<LittleEndian>()?;

		for n in 0..MAX_NUM_LODS {
			self.num_lod_vertexes[n] = rdr.read_i32::<LittleEndian>()?;
		}

		self.num_fixups = rdr.read_i32::<LittleEndian>()?;
		self.fixup_table_start = rdr.read_i32::<LittleEndian>()?;
		self.vertex_data_start = rdr.read_i32::<LittleEndian>()?;
		self.tangent_data_start = rdr.read_i32::<LittleEndian>()?;

		Ok(())
	}
}
