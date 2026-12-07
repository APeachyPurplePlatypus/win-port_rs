//! The rules of *Colonization for Windows* (1995), ported one original routine at a time.
//!
//! Nothing in this crate talks to the operating system. A routine that the original let
//! open a message box or read the clock asks its caller for a trait from [`host`] instead.

pub mod arithmetic;
pub mod army;
pub mod building;
pub mod calendar;
pub mod cargo;
pub mod colonist;
pub mod colony;
pub mod colony_facts;
pub mod colony_people;
pub mod combat_strength;
pub mod current;
pub mod custom_house;
pub mod diplomacy;
pub mod directions;
pub mod docks;
pub mod europe_trade;
pub mod game;
pub mod host;
pub mod icon;
pub mod independence;
pub mod map;
pub mod map_planes;
pub mod market;
pub mod message_arguments;
pub mod music;
pub mod nation;
pub mod nation_words;
pub mod nearest;
pub mod ownership;
pub mod pioneer;
pub mod random;
pub mod ranking;
pub mod record;
pub mod route;
pub mod settlement;
pub mod sighting;
pub mod stack;
pub mod teaching;
pub mod terrain;
pub mod text;
pub mod transit;
pub mod treasury;
pub mod tribe;
pub mod tribe_reach;
pub mod unit;
pub mod unit_chain;
pub mod unit_facts;
pub mod unit_removal;
pub mod unit_table;
pub mod unit_type;
pub mod village;
pub mod woodcut;
