use byteorder::{ByteOrder, ReadBytesExt};
use std::io::{self};

pub trait ReadVec3: io::Read {
	#[inline]
	fn read_vec3<T: ByteOrder>(&mut self) -> io::Result<[f32; 3]> {
		let x = self.read_f32::<T>()?;
		let y = self.read_f32::<T>()?;
		let z = self.read_f32::<T>()?;

		Ok([x, y, z])
	}

	fn read_vec4<T: ByteOrder>(&mut self) -> io::Result<[f32; 4]> {
		let x = self.read_f32::<T>()?;
		let y = self.read_f32::<T>()?;
		let z = self.read_f32::<T>()?;
		let w = self.read_f32::<T>()?;

		Ok([x, y, z, w])
	}

	fn read_mat3x4<T: ByteOrder>(&mut self) -> io::Result<[f32; 12]> {
		let mut mat: [f32; 12] = [0.0; 12];

		for n in 0..12 {
			mat[n] = self.read_f32::<T>()?;
		}

		Ok(mat)
	}
}

/// All types that implement `Read` get methods defined in `ReadVec3`
/// for free.
impl<R: io::Read + ?Sized> ReadVec3 for R {}
