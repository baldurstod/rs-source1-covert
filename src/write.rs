use byteorder::{ByteOrder, WriteBytesExt};
use std::io::{self};

pub trait WriteVec3: io::Write {
	#[inline]
	fn write_vec3<T: ByteOrder>(&mut self, vec: [f32; 3]) -> io::Result<()> {
		self.write_f32::<T>(vec[0])?;
		self.write_f32::<T>(vec[1])?;
		self.write_f32::<T>(vec[2])?;

		Ok(())
	}

	fn write_vec4<T: ByteOrder>(&mut self, vec: [f32; 4]) -> io::Result<()> {
		self.write_f32::<T>(vec[0])?;
		self.write_f32::<T>(vec[1])?;
		self.write_f32::<T>(vec[2])?;
		self.write_f32::<T>(vec[3])?;

		Ok(())
	}

	fn write_mat3x4<T: ByteOrder>(&mut self, mat: [f32; 12]) -> io::Result<()> {
		for n in 0..12 {
			//mat[n] = self.read_f32::<T>()?;
			self.write_f32::<T>(mat[n])?;
		}

		Ok(())
	}
}

/// All types that implement `Write` get methods defined in `WriteVec3`
/// for free.
impl<R: io::Write + ?Sized> WriteVec3 for R {}
