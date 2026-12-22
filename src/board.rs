use godot::prelude::*;
use godot::builtin::Vector2i;
use godot::classes::TileMapLayer;
use crate::game::Game;


#[derive(GodotClass)]
#[class(init, base=TileMapLayer)]
pub struct Board {
	#[export]
	game: OnEditor<Gd<Game>>,
	base: Base<TileMapLayer>,
}

#[godot_api]
impl Board {
	#[func]
	pub fn set_tile(&mut self, cell: Vector2i, tile: u8) {
		self.base_mut().set_cell_ex(cell)
			.source_id(0)
			.atlas_coords(Vector2i::new(tile as i32, 0))
			.done();
	}
	#[func]
	fn refresh(&mut self) {
		for x in 0..15 {
			for y in 0..15 {
				let tile = self.game.bind().state()
					.expect("Game has no state")
					.get_tile(x, y);
				self.base_mut().set_cell_ex(Vector2i::new(x as i32, y as i32))
					.source_id(0)
					.atlas_coords(Vector2i::new(tile as i32, 0))
					.done();
			}
		}
	}
	#[func]
	fn play(&mut self, cell: Vector2i) {
		self.game.bind_mut().play(cell);
	}
}
