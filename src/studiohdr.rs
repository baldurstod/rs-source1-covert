use crate::read::ReadVec3;
use crate::studiobone::StudioBoneT;
use crate::utils::to_null_terminated;
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::Read;
use std::println;

pub struct StudioHdrT {
	id: i32,        // Model format ID, such as "IDST" (0x49 0x44 0x53 0x54)
	version: i32,   // Format version number, such as 48 (0x30,0x00,0x00,0x00)
	checksum: i32,  // This has to be the same in the phy and vtx files to load!
	name: [u8; 64], // The internal name of the model, padding with null bytes.

	length: i32,

	// A vector is 12 bytes, three 4-byte float-values in a row.
	eyeposition: [f32; 3], // Position of player viewpoint relative to model origin
	illumposition: [f32; 3], // Position (relative to model origin) used to calculate ambient light contribution and cubemap reflections for the entire model.
	hull_min: [f32; 3],      // Corner of model hull box with the least X/Y/Z values
	hull_max: [f32; 3],      // Opposite corner of model hull box
	view_bbmin: [f32; 3],    // Same, but for bounding box,
	view_bbmax: [f32; 3],    // which is used for view culling

	flags: i32, // Data size of MDL file in bytes.
	// ex (0x010000C0) means flags for position 0, 30, and 31 are set.
	// Set model flags section for more information

	/*
	 * After this point, the header contains many references to offsets
	 * within the MDL file and the number of items at those offsets.
	 *
	 * Offsets are from the very beginning of the file.
	 *
	 * Note that indexes/counts are not always paired and ordered consistently.
	 */
	// mstudiobone_t
	pub num_bones: i32,  // Number of data sections (of type mstudiobone_t)
	pub bone_index: i32, // Offset of first data section

	// mstudiobonecontroller_t
	numbonecontrollers: i32,
	bonecontrollerindex: i32,

	// mstudiohitboxset_t
	numhitboxsets: i32,
	hitboxsetindex: i32,

	// mstudioanimdesc_t
	numlocalanim: i32,
	localanimindex: i32,

	// mstudioseqdesc_t
	numlocalseq: i32,
	localseqindex: i32,

	activitylistversion: i32, // initialization flag - have the sequences been indexed?
	eventsindexed: i32,       // ??

	// VMT texture filenames
	// mstudiotexture_t
	numtextures: i32,
	textureindex: i32,

	// raw textures search paths
	// This offset points to a series of ints.
	// Each int value, in turn, is an offset relative to the start of this header/the-file,
	// At which there is a null-terminated string.
	numcdtextures: i32,
	cdtextureindex: i32,

	// Each skin-family assigns a texture-id to a skin location
	numskinref: i32,
	numskinfamilies: i32,
	skinindex: i32,

	// mstudiobodyparts_t
	numbodyparts: i32,
	bodypartindex: i32,

	// Local attachment points
	// mstudioattachment_t
	numlocalattachments: i32,
	localattachmentindex: i32,

	// animation node to animation node transition graph
	// Node values appear to be single bytes, while their names are null-terminated strings.
	numlocalnodes: i32,
	localnodeindex: i32,
	localnodenameindex: i32,

	// mstudioflexdesc_t
	numflexdesc: i32,
	flexdescindex: i32,

	// mstudioflexcontroller_t
	numflexcontrollers: i32,
	flexcontrollerindex: i32,

	// mstudioflexrule_t
	numflexrules: i32,
	flexruleindex: i32,

	// IK refers to inverse kinematics
	// mstudioikchain_t
	numikchains: i32,
	ikchainindex: i32,

	// Information about any "mouth" on the model for speech animation
	// More than one sounds pretty creepy.
	// mstudiomouth_t
	nummouths: i32,
	mouthindex: i32,

	// mstudioposeparamdesc_t
	numlocalposeparameters: i32,
	localposeparamindex: i32,

	/*
	 * For anyone trying to follow along, as of this writing,
	 * the next "surfacepropindex" value is at position 0x0134 (308)
	 * from the start of the file.
	 */
	// Surface property value (single null-terminated string)
	surfacepropindex: i32,

	// Unusual: In this one index comes first, then array size.
	// Key-value data is a series of strings. If you can't find
	// what you're interested in, check the associated PHY file as well.
	keyvalueindex: i32,
	keyvaluesize: i32,

	// More inverse-kinematics
	// mstudioiklock_t
	numlocalikautoplaylocks: i32,
	localikautoplaylockindex: i32,

	mass: f32, // Mass of object (4-bytes) in kilograms

	contents: i32, // contents flag, as defined in bspflags.h
	// not all content types are valid; see
	// documentation on $contents QC command

	// Other models can be referenced for re-used sequences and animations
	// (See also: The $includemodel QC option.)
	// mstudiomodelgroup_t
	numincludemodels: i32,
	includemodelindex: i32,

	virtual_model: i32, // Placeholder for mutable-void*
	// Note that the SDK only compiles as 32-bit, so an int and a pointer are the same size (4 bytes)

	// for demand loaded animation blocks

	// mstudioanimblock_t
	szanimblocknameindex: i32,
	numanimblocks: i32,
	animblockindex: i32,

	anim_block_model: i32, // Placeholder for mutable-void*

	// Points to a series of bytes?
	bonetablebynameindex: i32,

	pVertexBase: i32, // Placeholder for void*
	pIndexBase: i32,  // Placeholder for void*

	// Used with $constantdirectionallight from the QC
	// Model should have flag #13 set if enabled
	constdirectionallightdot: u8, // dot product

	// set during load of mdl data to track *desired* lod configuration (not actual)
	rootLOD: u8,

	// set in the mdl data to specify that lod configuration should only allow first numAllowRootLODs
	// to be set as root LOD:
	// numAllowedRootLODs = 0 means no restriction, any lod can be set as root lod.
	// numAllowedRootLODs = N means that lod0 -> lod(N-1) can be set as root lod, but not lodN or lower.
	numAllowedRootLODs: u8,

	unused: u8,
	unused4: i32, // zero out if version < 47

	// mstudioflexcontrollerui_t
	numflexcontrollerui: i32,
	flexcontrolleruiindex: i32,

	flVertAnimFixedPointScale: f32, // ??
	unused3: i32,

	/**
	 * Offset for additional header information.
	 * May be zero if not present, or also 408 if it immediately
	 * follows this studiohdr_t
	 */
	// studiohdr2_t
	pub studiohdr2index: i32,

	unused2: i32,
	/* *
	 * As of this writing, the header is 408 bytes long in total
	 */
}

impl StudioHdrT {
	pub fn new() -> Self {
		Self {
			id: 0,
			version: 0,
			checksum: 0,
			name: [0; 64],
			length: 0,
			eyeposition: [0.0; 3],
			illumposition: [0.0; 3],
			hull_min: [0.0; 3],
			hull_max: [0.0; 3],
			view_bbmin: [0.0; 3],
			view_bbmax: [0.0; 3],
			flags: 0,
			num_bones: 0,
			bone_index: 0,
			numbonecontrollers: 0,
			bonecontrollerindex: 0,
			numhitboxsets: 0,
			hitboxsetindex: 0,
			numlocalanim: 0,
			localanimindex: 0,
			numlocalseq: 0,
			localseqindex: 0,
			activitylistversion: 0,
			eventsindexed: 0,
			numtextures: 0,
			textureindex: 0,
			numcdtextures: 0,
			cdtextureindex: 0,
			numskinref: 0,
			numskinfamilies: 0,
			skinindex: 0,
			numbodyparts: 0,
			bodypartindex: 0,
			numlocalattachments: 0,
			localattachmentindex: 0,
			numlocalnodes: 0,
			localnodeindex: 0,
			localnodenameindex: 0,
			numflexdesc: 0,
			flexdescindex: 0,
			numflexcontrollers: 0,
			flexcontrollerindex: 0,
			numflexrules: 0,
			flexruleindex: 0,
			numikchains: 0,
			ikchainindex: 0,
			nummouths: 0,
			mouthindex: 0,
			numlocalposeparameters: 0,
			localposeparamindex: 0,
			surfacepropindex: 0,
			keyvalueindex: 0,
			keyvaluesize: 0,
			numlocalikautoplaylocks: 0,
			localikautoplaylockindex: 0,
			mass: 0.0,
			contents: 0,
			numincludemodels: 0,
			includemodelindex: 0,
			virtual_model: 0,
			szanimblocknameindex: 0,
			numanimblocks: 0,
			animblockindex: 0,
			anim_block_model: 0,
			bonetablebynameindex: 0,
			pVertexBase: 0,
			pIndexBase: 0,
			constdirectionallightdot: 0,
			rootLOD: 0,
			numAllowedRootLODs: 0,
			unused: 0,
			unused4: 0,
			numflexcontrollerui: 0,
			flexcontrolleruiindex: 0,
			flVertAnimFixedPointScale: 0.0,
			unused3: 0,
			studiohdr2index: 0,
			unused2: 0,
		}
	}

	pub fn from_reader(rdr: &mut impl Read) -> Result<Self, Box<dyn std::error::Error>> {
		let mut name: [u8; 64] = [0; 64];

		let id = rdr.read_i32::<LittleEndian>()?;
		let version = rdr.read_i32::<LittleEndian>()?;
		let checksum = rdr.read_i32::<LittleEndian>()?;
		rdr.read_exact(&mut name)?;
		let length = rdr.read_i32::<LittleEndian>()?;

		let eyeposition = rdr.read_vec3::<LittleEndian>()?;
		let illumposition = rdr.read_vec3::<LittleEndian>()?;
		let hull_min = rdr.read_vec3::<LittleEndian>()?;
		let hull_max = rdr.read_vec3::<LittleEndian>()?;
		let view_bbmin = rdr.read_vec3::<LittleEndian>()?;
		let view_bbmax = rdr.read_vec3::<LittleEndian>()?;

		let flags = rdr.read_i32::<LittleEndian>()?;

		let num_bones = rdr.read_i32::<LittleEndian>()?;
		let bone_index = rdr.read_i32::<LittleEndian>()?;
		let numbonecontrollers = rdr.read_i32::<LittleEndian>()?;
		let bonecontrollerindex = rdr.read_i32::<LittleEndian>()?;
		let numhitboxsets = rdr.read_i32::<LittleEndian>()?;
		let hitboxsetindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let numlocalanim = rdr.read_i32::<LittleEndian>()?;
		let localanimindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let numlocalseq = rdr.read_i32::<LittleEndian>()?;
		let localseqindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let activitylistversion = rdr.read_i32::<LittleEndian>()?;
		let eventsindexed: i32 = rdr.read_i32::<LittleEndian>()?;
		let numtextures = rdr.read_i32::<LittleEndian>()?;
		let textureindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let numcdtextures = rdr.read_i32::<LittleEndian>()?;
		let cdtextureindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let numskinref: i32 = rdr.read_i32::<LittleEndian>()?;
		let numskinfamilies: i32 = rdr.read_i32::<LittleEndian>()?;
		let skinindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let numbodyparts: i32 = rdr.read_i32::<LittleEndian>()?;
		let bodypartindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let numlocalattachments: i32 = rdr.read_i32::<LittleEndian>()?;
		let localattachmentindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let numlocalnodes: i32 = rdr.read_i32::<LittleEndian>()?;
		let localnodeindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let localnodenameindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let numflexdesc: i32 = rdr.read_i32::<LittleEndian>()?;
		let flexdescindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let numflexcontrollers: i32 = rdr.read_i32::<LittleEndian>()?;
		let flexcontrollerindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let numflexrules: i32 = rdr.read_i32::<LittleEndian>()?;
		let flexruleindex: i32 = rdr.read_i32::<LittleEndian>()?;

		let numikchains: i32 = rdr.read_i32::<LittleEndian>()?;
		let ikchainindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let nummouths: i32 = rdr.read_i32::<LittleEndian>()?;
		let mouthindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let numlocalposeparameters: i32 = rdr.read_i32::<LittleEndian>()?;
		let localposeparamindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let surfacepropindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let keyvalueindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let keyvaluesize: i32 = rdr.read_i32::<LittleEndian>()?;
		let numlocalikautoplaylocks: i32 = rdr.read_i32::<LittleEndian>()?;
		let localikautoplaylockindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let mass: f32 = rdr.read_f32::<LittleEndian>()?;
		let contents: i32 = rdr.read_i32::<LittleEndian>()?;
		let numincludemodels: i32 = rdr.read_i32::<LittleEndian>()?;
		let includemodelindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let virtual_model: i32 = rdr.read_i32::<LittleEndian>()?;
		let szanimblocknameindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let numanimblocks: i32 = rdr.read_i32::<LittleEndian>()?;
		let animblockindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let anim_block_model: i32 = rdr.read_i32::<LittleEndian>()?;
		let bonetablebynameindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let pVertexBase: i32 = rdr.read_i32::<LittleEndian>()?;
		let pIndexBase: i32 = rdr.read_i32::<LittleEndian>()?;
		let constdirectionallightdot: u8 = rdr.read_u8()?;
		let rootLOD: u8 = rdr.read_u8()?;
		let numAllowedRootLODs: u8 = rdr.read_u8()?;
		let unused: u8 = rdr.read_u8()?;
		let unused4: i32 = rdr.read_i32::<LittleEndian>()?;
		let numflexcontrollerui: i32 = rdr.read_i32::<LittleEndian>()?;
		let flexcontrolleruiindex: i32 = rdr.read_i32::<LittleEndian>()?;
		let flVertAnimFixedPointScale: f32 = rdr.read_f32::<LittleEndian>()?;
		let unused3: i32 = rdr.read_i32::<LittleEndian>()?;
		let studiohdr2index: i32 = rdr.read_i32::<LittleEndian>()?;
		let unused2: i32 = rdr.read_i32::<LittleEndian>()?;

		println!("id: {id}");
		println!("version: {version}");
		println!("checksum: {checksum}");
		let s = to_null_terminated(&mut name)?;
		println!("name {:?}", s);
		println!("length: {length}");
		println!("eyeposition: {:?}", eyeposition);
		println!("illumposition: {:?}", illumposition);
		println!("hull_min: {:?}", hull_min);
		println!("hull_max: {:?}", hull_max);
		println!("view_bbmin: {:?}", view_bbmin);
		println!("view_bbmax: {:?}", view_bbmax);
		println!("flags: {flags}");
		println!("numbones: {num_bones}");
		println!("boneindex: {bone_index}");
		println!("numbonecontrollers: {numbonecontrollers}");
		println!("bonecontrollerindex: {bonecontrollerindex}");
		println!("numhitboxsets: {numhitboxsets}");
		println!("hitboxsetindex: {hitboxsetindex}");
		println!("numlocalanim: {numlocalanim}");
		println!("localanimindex: {localanimindex}");
		println!("numlocalseq: {numlocalseq}");
		println!("localseqindex: {localseqindex}");
		println!("activitylistversion: {activitylistversion}");
		println!("eventsindexed: {eventsindexed}");
		println!("numtextures: {numtextures}");
		println!("textureindex: {textureindex}");
		println!("numcdtextures: {numcdtextures}");
		println!("cdtextureindex: {cdtextureindex}");
		println!("numskinref: {numskinref}");
		println!("numskinfamilies: {numskinfamilies}");
		println!("skinindex: {skinindex}");
		println!("numbodyparts: {numbodyparts}");
		println!("bodypartindex: {bodypartindex}");
		println!("numlocalattachments: {numlocalattachments}");
		println!("localattachmentindex: {localattachmentindex}");
		println!("numlocalnodes: {numlocalnodes}");
		println!("localnodeindex: {localnodeindex}");
		println!("localnodenameindex: {localnodenameindex}");
		println!("numflexdesc: {numflexdesc}");
		println!("flexdescindex: {flexdescindex}");
		println!("numflexcontrollers: {numflexcontrollers}");
		println!("flexcontrollerindex: {flexcontrollerindex}");
		println!("numflexrules: {numflexrules}");
		println!("flexruleindex: {flexruleindex}");
		println!("cdtextureindex: {cdtextureindex}");
		println!("numikchains: {numikchains}");
		println!("ikchainindex: {ikchainindex}");
		println!("nummouths: {nummouths}");
		println!("mouthindex: {mouthindex}");
		println!("numlocalposeparameters: {numlocalposeparameters}");
		println!("localposeparamindex: {localposeparamindex}");
		println!("surfacepropindex: {surfacepropindex}");
		println!("keyvalueindex: {keyvalueindex}");
		println!("keyvaluesize: {keyvaluesize}");
		println!("numlocalikautoplaylocks: {numlocalikautoplaylocks}");
		println!("localikautoplaylockindex: {localikautoplaylockindex}");
		println!("mass: {mass}");
		println!("contents: {contents}");
		println!("numincludemodels: {numincludemodels}");
		println!("includemodelindex: {includemodelindex}");
		println!("virtual_model: {virtual_model}");
		println!("szanimblocknameindex: {szanimblocknameindex}");
		println!("numanimblocks: {numanimblocks}");
		println!("animblockindex: {animblockindex}");
		println!("anim_block_model: {anim_block_model}");
		println!("bonetablebynameindex: {bonetablebynameindex}");
		println!("pVertexBase: {pVertexBase}");
		println!("pIndexBase: {pIndexBase}");
		println!("constdirectionallightdot: {constdirectionallightdot}");
		println!("rootLOD: {rootLOD}");
		println!("numAllowedRootLODs: {numAllowedRootLODs}");
		println!("unused: {unused}");
		println!("unused4: {unused4}");
		println!("numflexcontrollerui: {numflexcontrollerui}");
		println!("flexcontrolleruiindex: {flexcontrolleruiindex}");
		println!("flVertAnimFixedPointScale: {flVertAnimFixedPointScale}");
		println!("unused3: {unused3}");
		println!("studiohdr2index: {studiohdr2index}");
		println!("unused2: {unused2}");

		Ok(StudioHdrT {
			id,
			version,
			checksum,
			name,
			length,
			eyeposition,
			illumposition,
			hull_min,
			hull_max,
			view_bbmin,
			view_bbmax,
			flags,
			num_bones,
			bone_index,
			numbonecontrollers,
			bonecontrollerindex,
			numhitboxsets,
			hitboxsetindex,
			numlocalanim,
			localanimindex,
			numlocalseq,
			localseqindex,
			activitylistversion,
			eventsindexed,
			numtextures,
			textureindex,
			numcdtextures,
			cdtextureindex,
			numskinref,
			numskinfamilies,
			skinindex,
			numbodyparts,
			bodypartindex,
			numlocalattachments,
			localattachmentindex,
			numlocalnodes,
			localnodeindex,
			localnodenameindex,
			numflexdesc,
			flexdescindex,
			numflexcontrollers,
			flexcontrollerindex,
			numflexrules,
			flexruleindex,
			numikchains,
			ikchainindex,
			nummouths,
			mouthindex,
			numlocalposeparameters,
			localposeparamindex,
			surfacepropindex,
			keyvalueindex,
			keyvaluesize,
			numlocalikautoplaylocks,
			localikautoplaylockindex,
			mass,
			contents,
			numincludemodels,
			includemodelindex,
			virtual_model,
			szanimblocknameindex,
			numanimblocks,
			animblockindex,
			anim_block_model,
			bonetablebynameindex,
			pVertexBase,
			pIndexBase,
			constdirectionallightdot,
			rootLOD,
			numAllowedRootLODs,
			unused,
			unused4,
			numflexcontrollerui,
			flexcontrolleruiindex,
			flVertAnimFixedPointScale,
			unused3,
			studiohdr2index,
			unused2,
		})
	}
}

pub const HEADER2_RESERVED_STRUCT_SIZE: usize = 56 * 4;

pub struct StudioHdr2T {
	// ??
	srcbonetransform_count: i32,
	srcbonetransform_index: i32,

	illumpositionattachmentindex: i32,

	fl_max_eye_deflection: f32, //  If set to 0, then equivalent to cos(30)

	// mstudiolinearbone_t
	linearbone_index: i32,

	sznameindex: i32,

	m_n_bone_flex_driver_count: i32,
	m_n_bone_flex_driver_index: i32,

	reserved: [u8; HEADER2_RESERVED_STRUCT_SIZE],
}

impl StudioHdr2T {
	pub fn new() -> Self {
		Self {
			srcbonetransform_count: 0,
			srcbonetransform_index: 0,
			illumpositionattachmentindex: 0,
			fl_max_eye_deflection: 0.0,
			linearbone_index: 0,
			sznameindex: 0,
			m_n_bone_flex_driver_count: 0,
			m_n_bone_flex_driver_index: 0,
			reserved: [0; HEADER2_RESERVED_STRUCT_SIZE],
		}
	}

	pub fn from_reader(mut rdr: impl Read) -> Result<Self, Box<dyn std::error::Error>> {
		let srcbonetransform_count = rdr.read_i32::<LittleEndian>()?;
		let srcbonetransform_index = rdr.read_i32::<LittleEndian>()?;
		let illumpositionattachmentindex = rdr.read_i32::<LittleEndian>()?;
		let fl_max_eye_deflection = rdr.read_f32::<LittleEndian>()?;
		let linearbone_index = rdr.read_i32::<LittleEndian>()?;
		let sznameindex = rdr.read_i32::<LittleEndian>()?;
		let m_n_bone_flex_driver_count = rdr.read_i32::<LittleEndian>()?;
		let m_n_bone_flex_driver_index = rdr.read_i32::<LittleEndian>()?;
		let mut reserved: [u8; HEADER2_RESERVED_STRUCT_SIZE] = [0; HEADER2_RESERVED_STRUCT_SIZE];
		rdr.read_exact(&mut reserved)?;

		println!("srcbonetransform_count: {srcbonetransform_count}");
		println!("srcbonetransform_index: {srcbonetransform_index}");
		println!("illumpositionattachmentindex: {illumpositionattachmentindex}");
		println!("fl_max_eye_deflection: {fl_max_eye_deflection}");
		println!("linearbone_index: {linearbone_index}");
		println!("m_n_bone_fsznameindex: {sznameindex}");
		println!("m_n_bone_flex_driver_count: {m_n_bone_flex_driver_count}");
		println!("m_n_bone_flex_driver_index: {m_n_bone_flex_driver_index}");
		println!("unknown_buffer: {:?}", reserved);

		Ok(StudioHdr2T {
			srcbonetransform_count,
			srcbonetransform_index,
			illumpositionattachmentindex,
			fl_max_eye_deflection,
			linearbone_index,
			sznameindex,
			m_n_bone_flex_driver_count,
			m_n_bone_flex_driver_index,
			reserved,
		})
	}
}
