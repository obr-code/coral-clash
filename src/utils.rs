pub mod cardinal {
	pub const NORTH: u8 = 0;
	pub const EAST: u8 = 1;
	pub const SOUTH: u8 = 2;
	pub const WEST: u8 = 3;
} 

// use bnum::types::U256;

// use std::arch::x86_64::_pdep_u64;

// /// Spread 128 bits → 256 bits : bit i → position 2i
// #[target_feature(enable = "bmi2")]
// unsafe fn spread_128_to_256(x: u128) -> U256 {
// 	const M: u64 = 0x5555_5555_5555_5555; // 32 bits à 1 → 64 positions
//     let b0 = x as u32 as u64;              // bits  0..31
//     let b1 = ((x >> 32) as u32) as u64;    // bits 32..63
//     let b2 = ((x >> 64) as u32) as u64;    // bits 64..95
//     let b3 = ((x >> 96) as u32) as u64;    // bits 96..127

// 	(U256::from(_pdep_u64(b0, M)) << 000) | // → bits  0..63   de la sortie
//     (U256::from(_pdep_u64(b1, M)) << 064) | // → bits 64..127  de la sortie
//     (U256::from(_pdep_u64(b2, M)) << 128) | // → bits 128..191 de la sortie
// 	(U256::from(_pdep_u64(b3, M)) << 192) // → bits 192..255 de la sortie
// }

// #[macro_export]
// macro_rules! bits {
//     ($bits_per_row:literal, $($row:literal),*) => {{
//         let mut result: u128 = 0;
//         $(
//             result = (result << $bits_per_row) | ($row as u128);
//         )*
//         result
//     }};
// }
// pub(crate) use bits;