//! The rules of *Colonization for Windows* (1995), ported one original routine at a time.
//!
//! Nothing in this crate talks to the operating system. A routine that the original let
//! open a message box or read the clock asks its caller for a trait from [`host`] instead.

pub mod arithmetic;
pub mod building;
pub mod cargo;
pub mod colonist;
pub mod colony;
pub mod colony_facts;
pub mod colony_fields;
pub mod colony_people;
pub mod colony_production;
pub mod combat_strength;
pub mod current;
pub mod diplomacy;
pub mod europe_prices;
pub mod expansion;
pub mod game;
pub mod goods;
pub mod host;
pub mod map;
pub mod map_planes;
pub mod message_slots;
pub mod names;
pub mod nation;
pub mod ownership;
pub mod pioneer;
pub mod random;
pub mod record;
pub mod route;
pub mod settlement;
pub mod terrain;
pub mod text;
pub mod treasury;
pub mod tribe;
pub mod tribe_reach;
pub mod unit;
pub mod unit_chain;
pub mod unit_facts;
pub mod unit_lookup;
pub mod unit_table;
pub mod unit_type;
