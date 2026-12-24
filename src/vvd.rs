use crate::utils::SeekRead;
use crate::vertexfileheader::VertexFileHeader;

pub const VERTEX_STRUCT_SIZE: u64 = 48;
pub const TANGENT_STRUCT_SIZE: u64 = 16; // 4 * f32

pub struct VvdFile {
	pub header: VertexFileHeader,
}

impl VvdFile {
	pub fn new() -> Self {
		Self {
			header: VertexFileHeader::new(),
		}
	}

	pub fn from_reader(
		&mut self,
		rdr: &mut impl SeekRead,
	) -> Result<(), Box<dyn std::error::Error>> {
		self.header.from_reader(rdr)?;

		Ok(())
	}

	pub fn get_vertex_count(&mut self) -> Result<u64, Box<dyn std::error::Error>> {
		let vertex_count: u64;

		match u64::try_from(self.header.num_lod_vertexes[0]).ok() {
			Some(value) => vertex_count = value,
			None => return Err(Box::from("unable to convert vertex count")),
		}

		Ok(vertex_count)
	}

	pub fn get_vertex_offset(&mut self, id: u64) -> Result<u64, Box<dyn std::error::Error>> {
		let vertex_data_start: u64;

		match u64::try_from(self.header.vertex_data_start).ok() {
			Some(value) => vertex_data_start = value,
			None => return Err(Box::from("unable to convert vertex data start")),
		}

		Ok(vertex_data_start + id * VERTEX_STRUCT_SIZE)
	}

	pub fn get_tangent_offset(&mut self, id: u64) -> Result<u64, Box<dyn std::error::Error>> {
		let tangent_data_start: u64;

		match u64::try_from(self.header.tangent_data_start).ok() {
			Some(value) => tangent_data_start = value,
			None => return Err(Box::from("unable to convert tangent data start")),
		}

		Ok(tangent_data_start + id * TANGENT_STRUCT_SIZE)
	}
}
