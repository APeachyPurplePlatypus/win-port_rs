//! The rules of *Colonization for Windows* (1995), ported one original routine at a time.
//!
//! Nothing in this crate talks to the operating system. A routine that the original let
//! open a message box or read the clock asks its caller for a trait from [`host`] instead.

pub mod host;
pub mod map;
pub mod nation;
pub mod ownership;
pub mod pioneer;
pub mod random;
pub mod unit;
pub mod unit_chain;
pub mod unit_table;
