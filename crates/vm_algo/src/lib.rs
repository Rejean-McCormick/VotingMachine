// crates/vm_algo/src/lib.rs
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

use alloc::collections::BTreeMap;

// Core IDs and basic tallies
pub use vm_core::{
    entities::TallyTotals as Turnout,
    ids::{OptionId, UnitId},
};

// ----------------------------- Canonical per-unit scores -----------------------------

/// Raw scores per unit (plurality votes, approvals, score sums, or ranked outputs).
/// Downstream emission must follow registry order; keep scores keyed by OptionId.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitScores {
    pub unit_id: UnitId,
    pub turnout: Turnout,
    pub scores: BTreeMap<OptionId, u64>,
}

/// Allocation bundle (used by WTA or when a per-unit seat vector is needed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allocation {
    pub unit_id: UnitId,
    /// Seats (PR) or 1 for the winner in WTA.
    pub seats_or_power: BTreeMap<OptionId, u32>,
    /// True iff a last seat/winner involved a tie break.
    pub last_seat_tie: bool,
}

// ----------------------------- Tabulation (public surface) ---------------------------

pub mod tabulation {
    // File modules (actual implementations)
    pub mod approval;
    pub mod plurality;
    pub mod ranked_condorcet;
    pub mod ranked_irv;
    pub mod score;

    // Re-export entry points and errors (simple tabulators are fallible).
    pub use crate::errors::TabError as PluralityError;
    pub use approval::{tabulate_approval, TabError as ApprovalError};
    pub use plurality::tabulate_plurality;
    pub use score::{tabulate_score, TabError as ScoreError};

    // Ranked tabulators + their audit types are exposed from their modules.
    pub use ranked_condorcet::{tabulate_ranked_condorcet, CondorcetResult, Pairwise};
    pub use ranked_irv::{tabulate_ranked_irv, RankedBallot};
}

pub use tabulation::{Pairwise, RankedBallot};

/// Shared errors for plurality and instant-runoff tabulation.
pub mod errors {
    use vm_core::ids::{OptionId, UnitId};

    #[derive(Debug)]
    pub enum TabError {
        UnknownOption {
            unit_id: UnitId,
            option_id: OptionId,
        },
        MissingOption {
            unit_id: UnitId,
            option_id: OptionId,
        },
        DuplicateOptionInRegistry {
            unit_id: UnitId,
            option_id: OptionId,
        },
        OptionVotesExceedValid {
            unit_id: UnitId,
            option_id: OptionId,
            count: u64,
            valid_ballots: u64,
        },
        TallyExceedsValid {
            unit_id: UnitId,
            sum_votes: u64,
            valid_ballots: u64,
        },
        ArithmeticOverflow {
            unit_id: UnitId,
            context: &'static str,
        },
        NoOptions {
            unit_id: UnitId,
        },
        NoEliminationCandidate {
            unit_id: UnitId,
        },
    }
}

// ----------------------------- Allocation (public surface) ---------------------------

pub mod allocation {
    // File modules (actual implementations)
    pub mod dhondt;
    pub mod largest_remainder;
    pub mod sainte_lague;
    pub mod wta;

    // Name aliases to match caller expectations:
    //  - keep the module definitions (allocate_*) as-is,
    //  - export pipeline-friendly names (dhondt_allocate, …) as plain aliases.
    pub use dhondt::allocate_dhondt as dhondt_allocate;
    pub use largest_remainder::allocate_largest_remainder as largest_remainder_allocate;
    pub use sainte_lague::allocate_sainte_lague as sainte_lague_allocate;
    pub use wta::allocate_wta;

    // Error type aliases for ergonomic matching in callers.
    pub type DhondtError = dhondt::AllocError;
    pub type SainteLagueError = sainte_lague::AllocError;
    pub type LrError = largest_remainder::AllocError;
    pub type WtaError = wta::AllocError;

    // Quota kind is needed by callers; re-export here and via `enums` shim below.
    pub use largest_remainder::QuotaKind;
}

// ----------------------------- Enums shim (caller ergonomics) ------------------------

/// Shims to keep external imports stable, e.g. `use vm_algo::enums::{LrQuotaKind, TiePolicy}`.
pub mod enums {
    pub use crate::allocation::QuotaKind as LrQuotaKind;
    pub use vm_core::variables::TiePolicy;
}

// ----------------------------- MMP & Gates/Frontier ---------------------------------

// File modules
pub mod gates_frontier;
pub mod mmp;

// Tight, explicit re-exports (avoid wildcard export drift).
pub use gates_frontier::{
    apply_decision_gates, map_frontier, FrontierEdge, FrontierFlags, FrontierInputs, FrontierOut,
    FrontierSummary, FrontierUnit, GateInputs, GateResult, GatesFrontierParamView,
};

// Re-export MMP outcome type and helpers
pub use mmp::{
    apportion_targets, compute_topups_and_apply_overhang, compute_total_from_share, MmpOutcome,
};
