use crate::read::ReadVec3;
use crate::write::WriteVec3;
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::io::{Read, Write};

pub struct StudioController {
	//mstudiobonecontroller_t
	bone: i32,  // -1 == 0
	type_: i32, // X, Y, Z, XR, YR, ZR, M
	start: f32,
	end: f32,
	rest: i32,       // byte index value at rest
	inputfield: i32, // 0-3 user set controller, 4 mouth
	unused: [i32; 8],
}

impl StudioController {
	pub fn from_reader(rdr: &mut impl Read) -> Result<Self, Box<dyn std::error::Error>> {
		let bone = rdr.read_i32::<LittleEndian>()?;
		let type_ = rdr.read_i32::<LittleEndian>()?;
		let start = rdr.read_f32::<LittleEndian>()?;
		let end = rdr.read_f32::<LittleEndian>()?;
		let rest = rdr.read_i32::<LittleEndian>()?;
		let inputfield = rdr.read_i32::<LittleEndian>()?;

		let mut unused: [i32; 8] = [0; 8];

		for n in 0..8 {
			unused[n] = rdr.read_i32::<LittleEndian>()?;
		}

		Ok(StudioController {
			bone,
			type_,
			start,
			end,
			rest,
			inputfield,
			unused,
		})
	}

	pub fn to_writer(&mut self, writer: &mut impl Write) -> Result<(), Box<dyn std::error::Error>> {
		writer.write_i32::<LittleEndian>(self.bone)?;
		writer.write_i32::<LittleEndian>(self.type_)?;
		writer.write_f32::<LittleEndian>(self.start)?;
		writer.write_f32::<LittleEndian>(self.end)?;
		writer.write_i32::<LittleEndian>(self.rest)?;
		writer.write_i32::<LittleEndian>(self.inputfield)?;

		for n in 0..8 {
			writer.write_i32::<LittleEndian>(self.unused[n])?;
		}

		Ok(())
	}
}
