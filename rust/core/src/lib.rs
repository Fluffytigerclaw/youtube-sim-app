//! YouTube Sim core: pure game logic, no UI. Ported from www/index.html (v2.3.0).
pub mod comm;
pub mod data;
pub mod dev;
pub mod extra;
pub mod meta;
pub mod rng;
pub mod save;
pub mod sim;
pub mod state;
pub use state::{Fmt, State, Video};
