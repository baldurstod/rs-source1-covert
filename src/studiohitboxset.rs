use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::io::{Read, Write};

pub struct StudioHitboxSet {
	//mstudiohitboxset_t
	sznameindex: i32,
	numhitboxes: i32,
	hitboxindex: i32,
}

impl StudioHitboxSet {
	pub fn from_reader(rdr: &mut impl Read) -> Result<Self, Box<dyn std::error::Error>> {
		let sznameindex = rdr.read_i32::<LittleEndian>()?;
		let numhitboxes = rdr.read_i32::<LittleEndian>()?;
		let hitboxindex = rdr.read_i32::<LittleEndian>()?;

		Ok(StudioHitboxSet {
			sznameindex,
			numhitboxes,
			hitboxindex,
		})
	}

	pub fn to_writer(&mut self, writer: &mut impl Write) -> Result<(), Box<dyn std::error::Error>> {
		writer.write_i32::<LittleEndian>(self.sznameindex)?;
		writer.write_i32::<LittleEndian>(self.numhitboxes)?;
		writer.write_i32::<LittleEndian>(self.hitboxindex)?;

		Ok(())
	}
}
