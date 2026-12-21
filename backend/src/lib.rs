//! luckyhomenumber: check whether a home address number is lucky.

pub mod api;
pub mod homenumber;

pub use homenumber::{calc_num, check, Reading, Verdict};
