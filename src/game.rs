use godot::prelude::*;
use godot::classes::Node2D;
use crate::board::Board;
use crate::selector::Selector;
use crate::state::State;
use crate::state::tile;


#[derive(GodotClass)]
#[class(init, base=Node2D)]
pub struct Game {
	board: OnEditor<Gd<Board>>,
	selector: OnEditor<Gd<Selector>>,
	states: Vec<State>,
	base: Base<Node2D>,
}

#[godot_api]
impl Game {
	#[func]
	pub fn refresh(&mut self) {
		let state = self.state().expect("Game has no state").clone();
		
		for x in 0..15 {
			for y in 0..15 {
				self.board.bind_mut().set_tile(
					Vector2i::new(x as i32, y as i32),
					state.get_tile(x, y),
				)
			}
		}
	}

	#[func]
	pub fn play(&mut self, pos: Vector2i) {
		let x = pos.x as usize;
		let y = pos.y as usize;
		let tiles = self.selector.bind().tiles();
		self.apply_tiles(x, y, tiles);
		self.refresh();
	}
	#[func]
	pub fn unplay(&mut self) {
		if self.states.len() > 1 {
			self.states.pop();
		}
	}

	pub fn state(&self) -> Option<&State> {
		self.states.last()
	}

	fn apply_tiles(&mut self, x: usize, y: usize, tiles: u16) {
		let mut state = self.state().expect("Game has no state").clone();
		let mut valid = false;

		for shift in 0..16 {
			if (tiles >> shift) & 1 == 1 {
				let (i, j) = ((shift%4) as usize, (shift/4) as usize);

				match state.get_tile(x+i, y+i) {
					tile::EMPTY => state.score_add(state.turn(), 1),
					tile::PEARL => state.score_add(state.turn(), 4),
					_ => return,
				}

				if state.get_tile(x+i-1, y+j) == state.turn()
				|| state.get_tile(x+i, y+j-1) == state.turn()
				|| state.get_tile(x+i, y+j+1) == state.turn()
				|| state.get_tile(x+i+1, y+j) == state.turn() {
					return;
				}

				if valid
				|| state.get_tile(x+i-1, y+j-1) == state.turn()
				|| state.get_tile(x+i-1, y+j+1) == state.turn()
				|| state.get_tile(x+i+1, y+j-1) == state.turn()
				|| state.get_tile(x+i+1, y+j+1) == state.turn() {
					valid = true;
				}
			}
		}

		if valid {
			self.states.push(state);
		}
	}
}