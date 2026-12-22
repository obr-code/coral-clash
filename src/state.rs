

pub mod tile {
	pub const NORTH: u8 = 0;
	pub const EAST: u8 = 1;
	pub const SOUTH: u8 = 2;
	pub const WEST: u8 = 3;
	pub const EMPTY: u8 = 4;
	pub const PEARL: u8 = 5;
	pub const ROCK: u8 = 6;
}

#[derive(Clone)]
pub struct State {
	grid: [[u8; 15]; 15],
	pieces_availables: [u16; 4],
	scores: [u8; 4],
	turn: u8,
	turn_number: u8,
}

impl Default for State {
	fn default() -> Self {
		Self {
			grid:  [
				[6,6,6,6,6,4,4,4,4,4,6,6,6,6,6],
				[6,6,6,4,4,4,4,6,4,4,4,4,6,6,6],
				[6,6,4,4,4,4,4,6,4,4,4,4,4,6,6],
				[6,4,4,4,4,4,4,4,4,4,4,4,4,4,6],
				[6,4,4,4,6,4,4,5,4,4,6,4,4,4,6],
				[4,4,4,4,4,4,5,4,5,4,4,4,4,4,4],
				[4,4,4,4,4,5,4,6,4,5,4,4,4,4,4],
				[4,6,6,4,5,4,6,6,6,4,5,4,6,6,4],
				[4,4,4,4,4,5,4,6,4,5,4,4,4,4,4],
				[4,4,4,4,4,4,5,4,5,4,4,4,4,4,4],
				[6,4,4,4,6,4,4,5,4,4,6,4,4,4,6],
				[6,4,4,4,4,4,4,4,4,4,4,4,4,4,6],
				[6,6,4,4,4,4,4,6,4,4,4,4,4,6,6],
				[6,6,6,4,4,4,4,6,4,4,4,4,6,6,6],
				[6,6,6,6,6,4,4,4,4,4,6,6,6,6,6],
			],
			pieces_availables: [u16::MAX; 4],
			scores: [0; 4],
			turn: tile::NORTH,
			turn_number: 0,
		}
	}
}
	
impl State {
	pub fn get_tile(&self, x: usize, y: usize) -> u8 {
		if x>0 && x<15 && y>0 && y<15 {
			self.grid[x][y]
		} else {
			tile::ROCK
		}
	}
	pub fn set_tile(&mut self, x: usize, y: usize, tile: u8) {
		self.grid[x][y] = tile;
	}

	pub fn piece_available(&self, player: u8, piece: u8) -> bool {
		(self.pieces_availables[player as usize] >> piece) & 1 == 1
	}
	pub fn set_piece_available(&mut self, player: u8, piece: u8, available: bool) {
		if available {
			self.pieces_availables[player as usize] |= 1 << piece;
		} else {
			self.pieces_availables[player as usize] &= !(1 << piece);
		}
	}

	pub fn score(&self, player: u8) -> u8 {
		self.scores[player as usize]
	}
	pub fn score_set(&mut self, player: u8, x: u8) {
		self.scores[player as usize] = x;
	}
	pub fn score_add(&mut self, player: u8, x: u8) {
		self.scores[player as usize] += x;
	}
	pub fn score_sub(&mut self, player: u8, x: u8) {
		self.scores[player as usize] -= x;
	}
	
	pub fn turn(&self) -> u8 { self.turn }
	pub fn next_turn(&mut self) {
		self.turn = (self.turn+1) % 4;
		if self.turn == tile::NORTH {
			self.turn_number += 1;
		}
	}
	pub fn prev_turn(&mut self) {
		self.turn = (self.turn+3) % 4;
		if self.turn == tile::WEST {
			self.turn_number -= 1;
		}
	}

	pub fn turn_number(&self) -> u8 { self.turn_number }
	pub fn set_turn_number(&mut self, number: u8) {
		self.turn_number = number;
	}
}