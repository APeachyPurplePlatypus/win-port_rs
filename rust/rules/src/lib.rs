//! The rules of *Colonization for Windows* (1995), ported one original routine at a time.
//!
//! Nothing in this crate talks to the operating system. A routine that the original let
//! open a message box asks its caller for a [`host::MessageBoard`] instead.

pub mod host;
pub mod nation;
pub mod ownership;
pub mod pioneer;
pub mod unit;
pub mod unit_table;
