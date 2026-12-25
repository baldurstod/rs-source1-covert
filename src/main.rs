use crate::vvd::VvdFile;
use crate::{mdl::StudioMdl, studiohdr::HEADER2_RESERVED_STRUCT_SIZE, utils::SeekWrite};
use byteorder::WriteBytesExt;
use clap::Parser;
use regex::Regex;
use std::ffi::OsStr;
use std::{
	cmp,
	io::{BufWriter, Read, Seek, SeekFrom, Write},
	path::Path,
	println,
};
use std::{fs::File, io::BufReader};

mod mdl;
mod read;
mod studiobone;
mod studiocontroller;
mod studiohdr;
mod studiohitboxset;
mod utils;
mod vertexfileheader;
mod vvd;
mod write;

// Length of data hidden in model datas
pub const DATA_LENGTH: usize = 32;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
	#[arg(short, long)]
	input: String,

	#[arg(short, long)]
	output: String,

	#[arg(short, long)]
	user: u64,

	#[arg(long)]
	item: u64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
	let args = Args::parse();

	let input_path = args.input;
	let output_path = args.output;

	let input_file = File::open(&input_path)?;
	let output_file = File::create(output_path)?;

	let user_id = args.user;
	let item_id = args.item;

	let user_id_bytes = &user_id.to_le_bytes();
	let item_id_bytes = &item_id.to_le_bytes();

	//let test = "Testing with a very long string to see if we have an overflow. Are we here yet ? Not quite, we are one hundred chars in and the buffer is two hundred twenty four chars long. The first pipe is included, the second is dropped|| See ? No you don't see this part in the file.".as_bytes();

	let result = format!(
		"This item was originally posted on https://workshop.tf by user https://steamcommunity.com/profiles/{} item https://steamcommunity.com/sharedfiles/filedetails/?id={}",
		user_id, item_id
	);
	let long_string = result.as_bytes();

	// Copy short data
	let mut short_data = [0; DATA_LENGTH];
	short_data[0..8].copy_from_slice(&user_id_bytes[0..8]);
	short_data[8..16].copy_from_slice(&item_id_bytes[0..8]);

	// Copy long data
	let long_len = cmp::min(long_string.len(), HEADER2_RESERVED_STRUCT_SIZE);
	let mut long_data = [0; HEADER2_RESERVED_STRUCT_SIZE];
	long_data[..long_len].copy_from_slice(&long_string[..long_len]);

	let re = Regex::new(r".bak$").unwrap();
	let result = re.replace_all(&input_path, "");

	match Path::new(result.as_ref())
		.extension()
		.and_then(OsStr::to_str)
		.map(|ext| ext.to_lowercase())
	{
		Some(ext) => {
			match ext.as_str() {
				"mdl" => covert_mdl(input_file, output_file, short_data, long_data)?,
				"vvd" => covert_vvd(input_file, output_file, short_data)?,
				_ => (), //TODO: error,
			}
		}
		_ => (), //TODO: error,
	};

	Ok(())
}

fn covert_mdl(
	input_mdl: File,
	output_mdl: File,
	short_data: [u8; DATA_LENGTH],
	long_data: [u8; HEADER2_RESERVED_STRUCT_SIZE],
) -> Result<(), Box<dyn std::error::Error>> {
	let mut reader = BufReader::new(input_mdl);
	let mut writer = BufWriter::new(output_mdl);
	let mut studio_mdl: StudioMdl = StudioMdl::new();

	// Write everything from input to output
	let mut buf: Vec<u8> = Vec::new();
	reader.read_to_end(&mut buf)?;
	writer.write_all(&buf)?;

	// Reset reader and writer cursor
	reader.seek(SeekFrom::Start(0))?;
	writer.seek(SeekFrom::Start(0))?;

	studio_mdl.from_reader(&mut reader)?;

	// Write data in the reserved part of the mdl header 2
	let offset = studio_mdl.get_header2_reserved_offset()?;
	writer.seek(SeekFrom::Start(offset))?;
	writer.write_all(&long_data[..HEADER2_RESERVED_STRUCT_SIZE])?;

	covert_mdl_bones(&mut studio_mdl, short_data, &mut writer)?;

	Ok(())
}

fn covert_mdl_bones(
	studio_mdl: &mut StudioMdl,
	short_data: [u8; DATA_LENGTH],
	writer: &mut impl SeekWrite,
) -> Result<(), Box<dyn std::error::Error>> {
	for i in 0..studio_mdl.bones.len() {
		// Get the bone offset
		let mut offset = studio_mdl.get_bone_offset(i as u64)?;

		// Skip to the first floating point value
		offset += 8 * 4;
		writer.seek(SeekFrom::Start(offset))?;

		// pos, quat, rot, pos_scale, rot_scale, pose_to_bone, q_lignment are 32 contiguous floats
		for n in 0..32 {
			writer.write_u8(short_data[n])?;
			writer.seek_relative(3)?;
		}
	}

	Ok(())
}

fn covert_vvd(
	input_vvd: File,
	output_vvd: File,
	short_data: [u8; DATA_LENGTH],
) -> Result<(), Box<dyn std::error::Error>> {
	let mut reader = BufReader::new(input_vvd);
	let mut writer = BufWriter::new(output_vvd);
	let mut vvd_file: VvdFile = VvdFile::new();

	// Write everything from input to output
	let mut buf: Vec<u8> = Vec::new();
	reader.read_to_end(&mut buf)?;
	writer.write_all(&buf)?;

	// Reset reader and writer cursor
	reader.seek(SeekFrom::Start(0))?;
	writer.seek(SeekFrom::Start(0))?;

	vvd_file.from_reader(&mut reader)?;

	let vertex_count = vvd_file.get_vertex_count()?;

	let mut data_vertex_index = 0;
	let mut data_tangent_index = 0;
	for i in 0..vertex_count {
		let vertex_offset = vvd_file.get_vertex_offset(i)? + 16/* position, normal tex coord start at offset 16 */;
		writer.seek(SeekFrom::Start(vertex_offset))?;

		for _ in 0..8
		// we have 8 contiguous floats for vertex: position, normal, tex coord
		{
			writer.write_u8(short_data[data_vertex_index])?;
			// Move to the next f32
			writer.seek_relative(3)?;
			data_vertex_index = (data_vertex_index + 1) % DATA_LENGTH;
		}

		let tangent_offset = vvd_file.get_tangent_offset(i)?;
		writer.seek(SeekFrom::Start(tangent_offset))?;

		for _ in 0..4
		// tangents are 4 floats
		{
			writer.write_u8(short_data[data_tangent_index])?;
			// Move to the next f32
			writer.seek_relative(3)?;
			data_tangent_index = (data_tangent_index + 1) % DATA_LENGTH;
		}
	}

	Ok(())
}

fn _covert_vec3(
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

fn _covert_vec4(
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

fn _covert_mat3x4(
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
