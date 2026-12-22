use std::io::{Read, Seek, Write};

/**
 * Convert an u8 array to a string. Remove the null terminator if exist
 */
pub fn to_null_terminated(buf: &mut [u8]) -> Result<&str, Box<dyn std::error::Error>> {
	// Convert the string
	let s = str::from_utf8(buf)?;

	// Find the first \0
	let s1 = match s.find('\0') {
		// None found: return the string as is
		None => s,
		// Return the string up until the null terminator
		Some(pos) => {
			let (s1, _) = s.split_at(pos);
			s1
		}
	};

	Ok(s1)
}

pub trait SeekRead: Seek + Read {}
impl<T: Seek + Read> SeekRead for T {}
pub trait SeekWrite: Seek + Write {}
impl<T: Seek + Write> SeekWrite for T {}
