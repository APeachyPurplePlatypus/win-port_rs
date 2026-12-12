//! The drawing library of *Colonization for Windows* (1995): the original's own routines that
//! fill, copy and draw pixels, ported one at a time.
//!
//! Nothing in this crate talks to the operating system. The window that shows what is drawn
//! is the program's own, outside this crate.

pub mod blitters;
pub mod color_tables;
pub mod library_fields;
pub mod memory;
pub mod picture_decoding;
pub mod picture_loading;
pub mod ports;
pub mod resource_library;
pub mod resources;
pub mod sprite_drawing;
pub mod sprite_extraction;
pub mod sprite_loading;
pub mod sprite_scale;
pub mod surfaces;
