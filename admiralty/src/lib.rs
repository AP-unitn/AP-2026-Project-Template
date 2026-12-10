//! - [`protocol`]: messages and the `Chart` interface (provisional, see there);
//! - [`conflict_order`]: the order of a round (WG decision #63);
//! - [`engine`]: every rule of the Admiralty, pure and deterministic;
//! - [`record`]: the typed game record and its replay.

pub mod conflict_order;
pub mod engine;
pub mod protocol;
pub mod record;
