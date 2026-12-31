//! vm_core — Core types, domains, ordering helpers, and deterministic RNG.
//!
//! This crate is **I/O-free**. It defines stable types/APIs used across the
//! engine (`vm_io`, `vm_algo`, `vm_pipeline`, `vm_report`, `vm_cli`).
//!
//! - Output IDs: `RES:`, `RUN:`, `FR:`
//! - Registry tokens: `UnitId`, `OptionId`
//! - VM-VAR domains: `TiePolicy` (050), `AlgorithmVariant` (073), `Params`
//! - Deterministic ordering helpers
//! - Integer-first numerics & ratio helpers
//! - Seedable RNG (ChaCha20) for **ties only**
//!
//! Serialization derives are gated behind `serde` feature.

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod errors {
    use core::fmt;

    /// Minimal error set for core-domain validation & parsing.
    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    pub enum CoreError {
        InvalidId,
        InvalidToken,
        InvalidHex,
        InvalidTimestamp,
        InvalidRatio,
        DomainOutOfRange(&'static str),
        EmptyChoiceSet,
    }

    impl fmt::Display for CoreError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                CoreError::InvalidId => write!(f, "invalid id"),
                CoreError::InvalidToken => write!(f, "invalid token"),
                CoreError::InvalidHex => write!(f, "invalid hex"),
                CoreError::InvalidTimestamp => write!(f, "invalid timestamp"),
                CoreError::InvalidRatio => write!(f, "invalid ratio"),
                CoreError::DomainOutOfRange(k) => write!(f, "domain out of range: {k}"),
                CoreError::EmptyChoiceSet => write!(f, "empty choice set"),
            }
        }
    }
}

pub mod determinism;
pub mod entities;
pub mod ids;
pub mod rng;
pub mod rounding;
pub mod variables;

pub mod tokens {
    pub use crate::ids::{OptionId, UnitId};
}

pub mod models {
    pub use crate::entities::TallyTotals as Turnout;
}
