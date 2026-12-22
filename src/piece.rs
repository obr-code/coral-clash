pub use crate::utils::cardinal::*;


#[derive(Copy, Clone, Default)]
pub struct Piece {
	piece: u8,
	orientation: u8,
	mirrored: bool,
}
impl Piece {
	pub const fn new(piece: u8, orientation: u8, mirrored: bool) -> Self {
		Piece { piece, orientation, mirrored }
	}
	pub const fn piece(&self) -> u8 { self.piece }
	pub const fn orientation(&self) -> u8 { self.orientation }
	pub const fn tiles(&self) -> u16 {
		let i = self.piece as usize;
		let j = if self.mirrored {1} else {0} as usize;
		let k = self.orientation as usize;
		_PIECES[i][j][k]
	}

	pub const fn set_piece(&mut self, piece: u8) {
		self.piece = piece;
	}
	pub const fn next_piece(&mut self) {
		self.piece = (self.piece+1) % 11;
	}
	pub const fn prev_piece(&mut self) {
		self.piece = (self.piece+10) % 11;
	}

	pub const fn set_orientation(&mut self, orientation: u8) {
		self.orientation = orientation;
	}
	pub const fn next_orientation(&mut self) {
		self.orientation = (self.orientation+1) % 4;
	}
	pub const fn prev_orientation(&mut self) {
		self.orientation = (self.orientation+3) % 4;
	}

	pub const fn set_mirrored(&mut self, mirrored: bool) {
		self.mirrored = mirrored;
	}
	pub const fn switch_mirrored(&mut self) {
		self.mirrored = !self.mirrored;
	}
}

pub const POLYP: u8 = 0;
pub const BUD: u8 = 1;
pub const ROD: u8 = 2;
pub const ELBOW: u8 = 3;
pub const STAGHORN: u8 = 4;
pub const HOOK: u8 = 5;
pub const FAN: u8 = 6;
pub const WAVE: u8 = 7;
pub const BOULDER: u8 = 8;
pub const PLUME: u8 = 9;
pub const STAR: u8 = 10;

/// * - - -
/// - - - -
/// - - - -
/// - - - -
const _POLYP: [[u16; 4]; 2] = [[
		0b1000_0000_0000_0000,
		0b1000_0000_0000_0000,
		0b1000_0000_0000_0000,
		0b1000_0000_0000_0000,
	],[
		0b1000_0000_0000_0000,
		0b1000_0000_0000_0000,
		0b1000_0000_0000_0000,
		0b1000_0000_0000_0000,
	],
];

/// * * - -
/// - - - -
/// - - - -
/// - - - -
const _BUD: [[u16; 4]; 2] = [[
		0b1100_0000_0000_0000,
		0b1000_1000_0000_0000,
		0b1100_0000_0000_0000,
		0b1000_1000_0000_0000,
	],[
		0b1100_0000_0000_0000,
		0b1000_1000_0000_0000,
		0b1100_0000_0000_0000,
		0b1000_1000_0000_0000,
	],
];

/// * * * -
/// - - - -
/// - - - -
/// - - - -
const _ROD: [[u16; 4]; 2] = [[
		0b1110_0000_0000_0000,
		0b1000_1000_1000_0000,
		0b1110_0000_0000_0000,
		0b1000_1000_1000_0000,
	],[

		0b1110_0000_0000_0000,
		0b1000_1000_1000_0000,
		0b1110_0000_0000_0000,
		0b1000_1000_1000_0000,
	],
];

/// * - - -
/// * * - -
/// - - - -
/// - - - -
const _ELBOW: [[u16; 4]; 2] = [[
		0b1000_1100_0000_0000,
		0b1100_1000_0000_0000,
		0b1100_0100_0000_0000,
		0b0100_1100_0000_0000,
	],[
		0b0100_1100_0000_0000,
		0b1100_0100_0000_0000,
		0b1100_1000_0000_0000,
		0b1000_1100_0000_0000,
	],
];

/// * * * *
/// - - - -
/// - - - -
/// - - - -
const _STAGHORN: [[u16; 4]; 2] = [[
		0b1111_0000_0000_0000,
		0b1000_1000_1000_1000,
		0b1111_0000_0000_0000,
		0b1000_1000_1000_1000,
	],[
		0b1111_0000_0000_0000,
		0b1000_1000_1000_1000,
		0b1111_0000_0000_0000,
		0b1000_1000_1000_1000,
	],
];

/// * - - -
/// * - - -
/// * * - -
/// - - - -
const _HOOK: [[u16; 4]; 2] = [[
		0b1000_1000_1100_0000,
		0b1110_1000_0000_0000,
		0b1100_0100_0100_0000,
		0b0010_1110_0000_0000,
	],[
		0b0100_0100_1100_0000,
		0b1110_0010_0000_0000,
		0b1100_1000_1000_0000,
		0b1000_1110_0000_0000,
	],
];

/// * * * -
/// - * - -
/// - - - -
/// - - - -
const _FAN: [[u16; 4]; 2] = [[
		0b1110_0100_0000_0000,
		0b0100_1100_0100_0000,
		0b0100_1110_0000_0000,
		0b1000_1100_1000_0000,
	],[
		0b0100_1110_0000_0000,
		0b1000_1100_1000_0000,
		0b1110_0100_0000_0000,
		0b0100_1100_0100_0000,
	],
];

/// - * * -
/// * * - -
/// - - - -
/// - - - -
const _WAVE: [[u16; 4]; 2] = [[
		0b0110_1100_0000_0000,
		0b1000_1100_0100_0000,
		0b0110_1100_0000_0000,
		0b1000_1100_0100_0000,
	],[
		0b1100_0110_0000_0000,
		0b0100_1100_1000_0000,
		0b1100_0110_0000_0000,
		0b0100_1100_1000_0000,
	],
];

/// * * - -
/// * * - -
/// - - - -
/// - - - -
const _BOULDER: [[u16; 4]; 2] = [[
		0b1100_1100_0000_0000,
		0b1100_1100_0000_0000,
		0b1100_1100_0000_0000,
		0b1100_1100_0000_0000,
	],[
		0b1100_1100_0000_0000,
		0b1100_1100_0000_0000,
		0b1100_1100_0000_0000,
		0b1100_1100_0000_0000,
	],
];


/// * * - -
/// * * - -
/// * - - -
/// - - - -
const _PLUME: [[u16; 4]; 2] = [[
		0b1100_1100_1000_0000,
		0b1110_0110_0000_0000,
		0b0100_1100_1100_0000,
		0b1100_1110_0000_0000,
	],[
		0b1100_1100_0100_0000,
		0b1110_1100_0000_0000,
		0b1000_1100_1100_0000,
		0b1110_1100_0000_0000,
	],
];

/// - * - -
/// * * * -
/// - * - -
/// - - - -
const _STAR: [[u16; 4]; 2] = [[
		0b0100_1110_0100_0000,
		0b0100_1110_0100_0000,
		0b0100_1110_0100_0000,
		0b0100_1110_0100_0000,
	],[
		0b0100_1110_0100_0000,
		0b0100_1110_0100_0000,
		0b0100_1110_0100_0000,
		0b0100_1110_0100_0000,
	],
];

const _PIECES: [[[u16; 4]; 2]; 11] = [
	_POLYP,
	_BUD,
	_ROD,
	_ELBOW,
	_STAGHORN,
	_HOOK,
	_FAN,
	_WAVE,
	_BOULDER,
	_PLUME,
	_STAR,
];