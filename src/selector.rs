use godot::prelude::*;
use godot::classes::{Node, INode};
use crate::piece::Piece;

#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct Selector {
	selected: Piece,
	base: Base<Node>,
}

#[godot_api]
impl Selector {
	#[func]
	pub fn piece(&self) -> u8 { self.selected.piece() }
	#[func]
	pub fn orientation(&self) -> u8 { self.selected.orientation() }
	#[func]
	pub fn tiles(&self) -> u16 { self.selected.tiles() }
	
	#[func]
	pub fn set_piece(&mut self, piece: u8) { self.selected.set_piece(piece) }
	#[func]
	pub fn next_piece(&mut self) { self.selected.next_piece() }
	#[func]
	pub fn prev_piece(&mut self) { self.selected.prev_piece() }

	#[func]
	pub fn set_orientation(&mut self, orientation: u8) { self.selected.set_orientation(orientation) }
	#[func]
	pub fn next_orientation(&mut self) { self.selected.next_orientation() }
	#[func]
	pub fn prev_orientation(&mut self) { self.selected.prev_orientation() }

	#[func]
	pub fn set_mirrored(&mut self, mirrored: bool) { self.selected.set_mirrored(mirrored) }
	#[func]
	pub fn switch_mirrored(&mut self) { self.selected.switch_mirrored() }
}