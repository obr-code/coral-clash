use godot::prelude::*;
use godot::builtin::{Array, Vector2i};
use crate::piece::PIECES;


const NORTH: u8 = 0;
const EAST: u8 = 1;
const SOUTH: u8 = 2;
const WEST: u8 = 3;

const EMPTY: u8 = 4;
const PEARL: u8 = 5;
const ROCK: u8 = 6;


#[derive(GodotClass)]
#[class(init)]
pub struct CoralClash {
	states: Vec<State>,
}

#[godot_api]
impl CoralClash {
	#[constant] const NORTH: u8 = 0;
	#[constant] const EAST: u8 = 1;
	#[constant] const SOUTH: u8 = 2;
	#[constant] const WEST: u8 = 3;

	#[constant] const POLYP: u8 = 0;
	#[constant] const BUD: u8 = 1;
	#[constant] const ROD: u8 = 2;
	#[constant] const ELBOW: u8 = 3;
	#[constant] const STAGHORN: u8 = 4;
	#[constant] const HOOK: u8 = 5;
	#[constant] const FAN: u8 = 6;
	#[constant] const WAVE: u8 = 7;
	#[constant] const BOULDER: u8 = 8;
	#[constant] const PLUME: u8 = 9;
	#[constant] const STAR: u8 = 10;

	#[func]
	fn new_game() -> Gd<Self> {
		Gd::from_object(Self {
			states: vec![State::default()],
		})
	}

	#[func]
	fn piece_available(&self, player: u8, piece: u8) -> bool {
		self.states.last()
			.expect("Game has no state")
			.piece_available(player, piece)
	}

	#[func]
	fn board(&self) -> Array<AnyArray> {
		let board = self.states.last()
			.expect("Game has no state")
			.board.clone();

		let mut result = Array::default();
        for i in 0..15 {
            let mut row: Array<u8> = Array::default();
            for j in 0..15 {
                row.push(board[i][j]);
            }
            result.push(row.upcast_any_array());
        }

        result
	}

	#[func]
	fn score(&self, player: u8) -> u8 {
		self.states.last()
			.expect("Game has no state")
			.score[player as usize]
	}

	#[func]
	fn turn(&self) -> u8 {
		self.states.last()
			.expect("Game has no state")
			.turn
	}
	
	#[func]
	fn play(&mut self, pos: Vector2i, piece: u8, orientation: u8, mirrored: bool) -> bool {
		let (x, y) = (pos.x as u8, pos.y as u8);

		let i = piece as usize;
		let j = if mirrored {1} else {0};
		let k = orientation as usize;

		if !self.piece_available(self.turn(), piece) {
			return false;
		}

		godot_print!("{:?}", (x, y));
		if let Some(mut state) = self.states.last()
			.expect("Game has no state")
			.apply(x, y, PIECES[i][j][k])
		{
			state.available[(((state.turn)+3) as usize)%4] &= !(1 << piece);
			self.states.push(state);
			return true;
		} else {
			return false;
		}
	}

	#[func]
	fn prev(&mut self) -> bool {
		if self.states.len() > 1 {
			self.states.pop();
			return true;
		} else {
			return false;
		}
	}
}


#[derive(Clone, GodotClass)]
#[class(init)]
struct State {
	board: [[u8; 15]; 15],
	pub available: [u16; 4],
	score: [u8; 4],
	pub turn: u8,
}


impl State {
	pub const START: [(usize, usize); 4] = [
		(2, 2),
		(12, 2),
		(12, 12),
		(2, 12),
	];

	pub fn default() -> Self {
		Self {
			board: [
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
			available: [0b11111111111; 4],
			score: [0; 4],
			turn: NORTH,
		}
	}

	pub fn piece_available(&self,  player: u8, piece: u8) -> bool {
		self.available[player as usize] & (1 << piece) != 0
	}

	pub fn apply(&self, x: u8, y: u8, tiles: u16) -> Option<Self> {
		let (x, y) = (x as usize, y as usize);
		let mut new = self.clone();
		let mut diagonal_tile = false;

		for bit in 0..16 {
			if ((tiles >> (15-bit)) & 1) == 1 {
				let (i, j) = (x+bit%4, y+bit/4);
				
				if i<15 && j<15 {
					if !diagonal_tile {
						if (i>0&&j>0 && self.board[i-1][j-1] == self.turn)
						|| (i>0&&j<14 && self.board[i-1][j+1] == self.turn)
						|| (i<14&&j>0 && self.board[i+1][j-1] == self.turn)
						|| (i<14&&j<14 && self.board[i+1][j+1] == self.turn)
						|| ((i, j) == State::START[self.turn as usize]) {
							diagonal_tile = true;
						}
					}

					if (i>0 && self.board[i-1][j] == self.turn)
					|| (j>0 && self.board[i][j-1] == self.turn)
					|| (j<14 && self.board[i][j+1] == self.turn)
					|| (i<14 && self.board[i+1][j] == self.turn) {
						return None;
					}
				
					new.score[new.turn as usize] += 1;

					match self.board[i][j] {
						EMPTY => new.board[i][j] = self.turn,
						PEARL => {
							new.board[i][j] = self.turn;
							new.score[self.turn as usize] += 3;
						},
						_ => return None,
					}
				} else {
					return None;
				}
			}
		}

		new.turn = (new.turn + 1) % 4;

		match diagonal_tile {
			true => Some(new),
			false => None,
		}
	}
}