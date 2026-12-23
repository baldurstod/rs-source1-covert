use crate::read::ReadVec3;
use crate::write::WriteVec3;
use byteorder::{LittleEndian, ReadBytesExt, WriteBytesExt};
use std::io::{Read, Write};

pub struct StudioHdrT {
	pub id: i32,        // Model format ID, such as "IDST" (0x49 0x44 0x53 0x54)
	pub version: i32,   // Format version number, such as 48 (0x30,0x00,0x00,0x00)
	pub checksum: i32,  // This has to be the same in the phy and vtx files to load!
	pub name: [u8; 64], // The internal name of the model, padding with null bytes.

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
	pub num_bone_controllers: i32,
	pub bone_controller_index: i32,

	// mstudiohitboxset_t
	pub num_hitbox_sets: i32,
	pub hitbox_set_index: i32,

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

	p_vertex_base: i32, // Placeholder for void*
	p_index_base: i32,  // Placeholder for void*

	// Used with $constantdirectionallight from the QC
	// Model should have flag #13 set if enabled
	constdirectionallightdot: u8, // dot product

	// set during load of mdl data to track *desired* lod configuration (not actual)
	root_lod: u8,

	// set in the mdl data to specify that lod configuration should only allow first numAllowRootLODs
	// to be set as root LOD:
	// numAllowedRootLODs = 0 means no restriction, any lod can be set as root lod.
	// numAllowedRootLODs = N means that lod0 -> lod(N-1) can be set as root lod, but not lodN or lower.
	num_allowed_root_lods: u8,

	unused: u8,
	unused4: i32, // zero out if version < 47

	// mstudioflexcontrollerui_t
	numflexcontrollerui: i32,
	flexcontrolleruiindex: i32,

	fl_vert_anim_fixed_point_scale: f32, // ??
	unused3: i32,

	/**
	 * Offset for additional header information.
	 * May be zero if not present, or also 408 if it immediately
	 * follows this studiohdr_t
	 */
	// studiohdr2_t
	pub studio_hdr2_index: i32,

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
			num_bone_controllers: 0,
			bone_controller_index: 0,
			num_hitbox_sets: 0,
			hitbox_set_index: 0,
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
			p_vertex_base: 0,
			p_index_base: 0,
			constdirectionallightdot: 0,
			root_lod: 0,
			num_allowed_root_lods: 0,
			unused: 0,
			unused4: 0,
			numflexcontrollerui: 0,
			flexcontrolleruiindex: 0,
			fl_vert_anim_fixed_point_scale: 0.0,
			unused3: 0,
			studio_hdr2_index: 0,
			unused2: 0,
		}
	}

	pub fn from_reader(&mut self, rdr: &mut impl Read) -> Result<(), Box<dyn std::error::Error>> {
		self.id = rdr.read_i32::<LittleEndian>()?;
		self.version = rdr.read_i32::<LittleEndian>()?;
		self.checksum = rdr.read_i32::<LittleEndian>()?;
		rdr.read_exact(&mut self.name)?;
		self.length = rdr.read_i32::<LittleEndian>()?;

		self.eyeposition = rdr.read_vec3::<LittleEndian>()?;
		self.illumposition = rdr.read_vec3::<LittleEndian>()?;
		self.hull_min = rdr.read_vec3::<LittleEndian>()?;
		self.hull_max = rdr.read_vec3::<LittleEndian>()?;
		self.view_bbmin = rdr.read_vec3::<LittleEndian>()?;
		self.view_bbmax = rdr.read_vec3::<LittleEndian>()?;

		self.flags = rdr.read_i32::<LittleEndian>()?;

		self.num_bones = rdr.read_i32::<LittleEndian>()?;
		self.bone_index = rdr.read_i32::<LittleEndian>()?;
		self.num_bone_controllers = rdr.read_i32::<LittleEndian>()?;
		self.bone_controller_index = rdr.read_i32::<LittleEndian>()?;
		self.num_hitbox_sets = rdr.read_i32::<LittleEndian>()?;
		self.hitbox_set_index = rdr.read_i32::<LittleEndian>()?;
		self.numlocalanim = rdr.read_i32::<LittleEndian>()?;
		self.localanimindex = rdr.read_i32::<LittleEndian>()?;
		self.numlocalseq = rdr.read_i32::<LittleEndian>()?;
		self.localseqindex = rdr.read_i32::<LittleEndian>()?;
		self.activitylistversion = rdr.read_i32::<LittleEndian>()?;
		self.eventsindexed = rdr.read_i32::<LittleEndian>()?;
		self.numtextures = rdr.read_i32::<LittleEndian>()?;
		self.textureindex = rdr.read_i32::<LittleEndian>()?;
		self.numcdtextures = rdr.read_i32::<LittleEndian>()?;
		self.cdtextureindex = rdr.read_i32::<LittleEndian>()?;
		self.numskinref = rdr.read_i32::<LittleEndian>()?;
		self.numskinfamilies = rdr.read_i32::<LittleEndian>()?;
		self.skinindex = rdr.read_i32::<LittleEndian>()?;
		self.numbodyparts = rdr.read_i32::<LittleEndian>()?;
		self.bodypartindex = rdr.read_i32::<LittleEndian>()?;
		self.numlocalattachments = rdr.read_i32::<LittleEndian>()?;
		self.localattachmentindex = rdr.read_i32::<LittleEndian>()?;
		self.numlocalnodes = rdr.read_i32::<LittleEndian>()?;
		self.localnodeindex = rdr.read_i32::<LittleEndian>()?;
		self.localnodenameindex = rdr.read_i32::<LittleEndian>()?;
		self.numflexdesc = rdr.read_i32::<LittleEndian>()?;
		self.flexdescindex = rdr.read_i32::<LittleEndian>()?;
		self.numflexcontrollers = rdr.read_i32::<LittleEndian>()?;
		self.flexcontrollerindex = rdr.read_i32::<LittleEndian>()?;
		self.numflexrules = rdr.read_i32::<LittleEndian>()?;
		self.flexruleindex = rdr.read_i32::<LittleEndian>()?;

		self.numikchains = rdr.read_i32::<LittleEndian>()?;
		self.ikchainindex = rdr.read_i32::<LittleEndian>()?;
		self.nummouths = rdr.read_i32::<LittleEndian>()?;
		self.mouthindex = rdr.read_i32::<LittleEndian>()?;
		self.numlocalposeparameters = rdr.read_i32::<LittleEndian>()?;
		self.localposeparamindex = rdr.read_i32::<LittleEndian>()?;
		self.surfacepropindex = rdr.read_i32::<LittleEndian>()?;
		self.keyvalueindex = rdr.read_i32::<LittleEndian>()?;
		self.keyvaluesize = rdr.read_i32::<LittleEndian>()?;
		self.numlocalikautoplaylocks = rdr.read_i32::<LittleEndian>()?;
		self.localikautoplaylockindex = rdr.read_i32::<LittleEndian>()?;
		self.mass = rdr.read_f32::<LittleEndian>()?;
		self.contents = rdr.read_i32::<LittleEndian>()?;
		self.numincludemodels = rdr.read_i32::<LittleEndian>()?;
		self.includemodelindex = rdr.read_i32::<LittleEndian>()?;
		self.virtual_model = rdr.read_i32::<LittleEndian>()?;
		self.szanimblocknameindex = rdr.read_i32::<LittleEndian>()?;
		self.numanimblocks = rdr.read_i32::<LittleEndian>()?;
		self.animblockindex = rdr.read_i32::<LittleEndian>()?;
		self.anim_block_model = rdr.read_i32::<LittleEndian>()?;
		self.bonetablebynameindex = rdr.read_i32::<LittleEndian>()?;
		self.p_vertex_base = rdr.read_i32::<LittleEndian>()?;
		self.p_index_base = rdr.read_i32::<LittleEndian>()?;
		self.constdirectionallightdot = rdr.read_u8()?;
		self.root_lod = rdr.read_u8()?;
		self.num_allowed_root_lods = rdr.read_u8()?;
		self.unused = rdr.read_u8()?;
		self.unused4 = rdr.read_i32::<LittleEndian>()?;
		self.numflexcontrollerui = rdr.read_i32::<LittleEndian>()?;
		self.flexcontrolleruiindex = rdr.read_i32::<LittleEndian>()?;
		self.fl_vert_anim_fixed_point_scale = rdr.read_f32::<LittleEndian>()?;
		self.unused3 = rdr.read_i32::<LittleEndian>()?;
		self.studio_hdr2_index = rdr.read_i32::<LittleEndian>()?;
		self.unused2 = rdr.read_i32::<LittleEndian>()?;

		Ok(())
	}

	pub fn to_writer(&mut self, writer: &mut impl Write) -> Result<(), Box<dyn std::error::Error>> {
		writer.write_i32::<LittleEndian>(self.id)?;
		writer.write_i32::<LittleEndian>(self.version)?;
		writer.write_i32::<LittleEndian>(self.checksum)?;
		writer.write_all(&self.name)?;
		writer.write_i32::<LittleEndian>(self.length)?;
		writer.write_vec3::<LittleEndian>(self.eyeposition)?;
		writer.write_vec3::<LittleEndian>(self.illumposition)?;
		writer.write_vec3::<LittleEndian>(self.hull_min)?;
		writer.write_vec3::<LittleEndian>(self.hull_max)?;
		writer.write_vec3::<LittleEndian>(self.view_bbmin)?;
		writer.write_vec3::<LittleEndian>(self.view_bbmax)?;
		writer.write_i32::<LittleEndian>(self.flags)?;
		writer.write_i32::<LittleEndian>(self.num_bones)?;
		writer.write_i32::<LittleEndian>(self.bone_index)?;
		writer.write_i32::<LittleEndian>(self.num_bone_controllers)?;
		writer.write_i32::<LittleEndian>(self.bone_controller_index)?;
		writer.write_i32::<LittleEndian>(self.num_hitbox_sets)?;
		writer.write_i32::<LittleEndian>(self.hitbox_set_index)?;
		writer.write_i32::<LittleEndian>(self.numlocalanim)?;
		writer.write_i32::<LittleEndian>(self.localanimindex)?;
		writer.write_i32::<LittleEndian>(self.numlocalseq)?;
		writer.write_i32::<LittleEndian>(self.localseqindex)?;
		writer.write_i32::<LittleEndian>(self.activitylistversion)?;
		writer.write_i32::<LittleEndian>(self.eventsindexed)?;
		writer.write_i32::<LittleEndian>(self.numtextures)?;
		writer.write_i32::<LittleEndian>(self.textureindex)?;
		writer.write_i32::<LittleEndian>(self.numcdtextures)?;
		writer.write_i32::<LittleEndian>(self.cdtextureindex)?;
		writer.write_i32::<LittleEndian>(self.numskinref)?;
		writer.write_i32::<LittleEndian>(self.numskinfamilies)?;
		writer.write_i32::<LittleEndian>(self.skinindex)?;
		writer.write_i32::<LittleEndian>(self.numbodyparts)?;
		writer.write_i32::<LittleEndian>(self.bodypartindex)?;
		writer.write_i32::<LittleEndian>(self.numlocalattachments)?;
		writer.write_i32::<LittleEndian>(self.localattachmentindex)?;
		writer.write_i32::<LittleEndian>(self.numlocalnodes)?;
		writer.write_i32::<LittleEndian>(self.localnodeindex)?;
		writer.write_i32::<LittleEndian>(self.localnodenameindex)?;
		writer.write_i32::<LittleEndian>(self.numflexdesc)?;
		writer.write_i32::<LittleEndian>(self.flexdescindex)?;
		writer.write_i32::<LittleEndian>(self.numflexcontrollers)?;
		writer.write_i32::<LittleEndian>(self.flexcontrollerindex)?;
		writer.write_i32::<LittleEndian>(self.numflexrules)?;
		writer.write_i32::<LittleEndian>(self.flexruleindex)?;
		writer.write_i32::<LittleEndian>(self.numikchains)?;
		writer.write_i32::<LittleEndian>(self.ikchainindex)?;
		writer.write_i32::<LittleEndian>(self.nummouths)?;
		writer.write_i32::<LittleEndian>(self.mouthindex)?;
		writer.write_i32::<LittleEndian>(self.numlocalposeparameters)?;
		writer.write_i32::<LittleEndian>(self.localposeparamindex)?;
		writer.write_i32::<LittleEndian>(self.surfacepropindex)?;
		writer.write_i32::<LittleEndian>(self.keyvalueindex)?;
		writer.write_i32::<LittleEndian>(self.keyvaluesize)?;
		writer.write_i32::<LittleEndian>(self.numlocalikautoplaylocks)?;
		writer.write_i32::<LittleEndian>(self.localikautoplaylockindex)?;
		writer.write_f32::<LittleEndian>(self.mass)?;
		writer.write_i32::<LittleEndian>(self.contents)?;
		writer.write_i32::<LittleEndian>(self.numincludemodels)?;
		writer.write_i32::<LittleEndian>(self.includemodelindex)?;
		writer.write_i32::<LittleEndian>(self.virtual_model)?;
		writer.write_i32::<LittleEndian>(self.szanimblocknameindex)?;
		writer.write_i32::<LittleEndian>(self.numanimblocks)?;
		writer.write_i32::<LittleEndian>(self.animblockindex)?;
		writer.write_i32::<LittleEndian>(self.anim_block_model)?;
		writer.write_i32::<LittleEndian>(self.bonetablebynameindex)?;
		writer.write_i32::<LittleEndian>(self.p_vertex_base)?;
		writer.write_i32::<LittleEndian>(self.p_index_base)?;
		writer.write_u8(self.constdirectionallightdot)?;
		writer.write_u8(self.root_lod)?;
		writer.write_u8(self.num_allowed_root_lods)?;
		writer.write_u8(self.unused)?;
		writer.write_i32::<LittleEndian>(self.unused4)?;
		writer.write_i32::<LittleEndian>(self.numflexcontrollerui)?;
		writer.write_i32::<LittleEndian>(self.flexcontrolleruiindex)?;
		writer.write_f32::<LittleEndian>(self.fl_vert_anim_fixed_point_scale)?;
		writer.write_i32::<LittleEndian>(self.unused3)?;
		writer.write_i32::<LittleEndian>(self.studio_hdr2_index)?;
		writer.write_i32::<LittleEndian>(self.unused2)?;

		Ok(())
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

	pub reserved: [u8; HEADER2_RESERVED_STRUCT_SIZE],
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

	pub fn from_reader(&mut self, rdr: &mut impl Read) -> Result<(), Box<dyn std::error::Error>> {
		self.srcbonetransform_count = rdr.read_i32::<LittleEndian>()?;
		self.srcbonetransform_index = rdr.read_i32::<LittleEndian>()?;
		self.illumpositionattachmentindex = rdr.read_i32::<LittleEndian>()?;
		self.fl_max_eye_deflection = rdr.read_f32::<LittleEndian>()?;
		self.linearbone_index = rdr.read_i32::<LittleEndian>()?;
		self.sznameindex = rdr.read_i32::<LittleEndian>()?;
		self.m_n_bone_flex_driver_count = rdr.read_i32::<LittleEndian>()?;
		self.m_n_bone_flex_driver_index = rdr.read_i32::<LittleEndian>()?;
		rdr.read_exact(&mut self.reserved)?;

		Ok(())
	}

	pub fn to_writer(&mut self, writer: &mut impl Write) -> Result<(), Box<dyn std::error::Error>> {
		writer.write_i32::<LittleEndian>(self.srcbonetransform_count)?;
		writer.write_i32::<LittleEndian>(self.srcbonetransform_index)?;
		writer.write_i32::<LittleEndian>(self.illumpositionattachmentindex)?;
		writer.write_f32::<LittleEndian>(self.fl_max_eye_deflection)?;
		writer.write_i32::<LittleEndian>(self.linearbone_index)?;
		writer.write_i32::<LittleEndian>(self.sznameindex)?;
		writer.write_i32::<LittleEndian>(self.m_n_bone_flex_driver_count)?;
		writer.write_i32::<LittleEndian>(self.m_n_bone_flex_driver_index)?;
		writer.write_all(&self.reserved)?;

		Ok(())
	}
}
