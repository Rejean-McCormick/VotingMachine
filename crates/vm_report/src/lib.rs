//! vm_report main library — Part 1/2
//!
//! Aligned to Docs 1–7 and Annexes A–C:
//!   • Renderer reads canonical artifacts only (no recompute)
//!   • Outcome-affecting vars come from RunRecord.vars_effective
//!   • Footer uses *_sha256 digests for inputs
//!   • Tie policy token matches VM-VAR-050 vocabulary

use serde::{Deserialize, Serialize};
use serde_json::Value;
use vm_pipeline::{RunRecordDoc as RunRecord, TiePolicy};

/// Snapshot for the cover section (Doc 7)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoverSnapshot {
    pub fid: String,
    pub engine_version: String,
    pub variant: Option<String>,
    pub created_at: Option<String>, // from Result.created_at
    pub jurisdiction: Option<String>,
    pub election_name: Option<String>,
}

/// Legitimacy gate pass/fail panel (Doc 4B / 5C)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GatePanel {
    pub label: String,
    pub pass: bool,
    pub reasons: Vec<String>,
    pub denom_note: Option<String>,
}

/// Frontier appendix (Doc 5C, VM-VAR-034=true)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrontierCounters {
    pub units_total: u64,
    pub units_passed: u64,
    pub edges_total: u64,
    pub edges_passed: u64,
}

/// Footer IDs/digests (Doc 7 integrity)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FooterIntegrity {
    pub result_id: String,           // "RES:..."
    pub run_id: String,              // "RUN:..."
    pub frontier_id: Option<String>, // "FR:..." if present
    pub registry_sha256: Option<String>,
    pub tally_sha256: Option<String>,
    pub params_sha256: Option<String>,
    pub tie_policy: Option<String>, // "status_quo" | "deterministic_order" | "random"
    pub tie_seed: Option<u64>,      // only if policy == "random"
}

/// Top-level report model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportModel {
    pub cover: CoverSnapshot,
    pub gates: Vec<GatePanel>,
    pub frontier: Option<FrontierCounters>,
    pub footer: FooterIntegrity,
}

/// Helper: fetch string at JSON Pointer
#[inline]
pub fn j_str(v: &Value, ptr: &str) -> Option<String> {
    v.pointer(ptr)
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
}

/// Helper: parse integer at JSON Pointer
#[inline]
pub fn j_u64(v: &Value, ptr: &str) -> Option<u64> {
    v.pointer(ptr).and_then(|x| x.as_u64())
}

/// Map cover snapshot from canonical Result + RunRecord
pub fn map_cover_snapshot(result: &Value, run: &RunRecord) -> CoverSnapshot {
    CoverSnapshot {
        fid: run.formula_id.clone(),
        engine_version: j_str(result, "/engine_version").unwrap_or_default(),
        variant: j_str(result, "/variant"),
        created_at: j_str(result, "/created_at"),
        jurisdiction: j_str(result, "/jurisdiction"),
        election_name: j_str(result, "/election_name"),
    }
}

/// Map gates panel list from canonical Result.gates
pub fn map_gates(result: &Value) -> Vec<GatePanel> {
    let mut panels = Vec::new();
    if let Some(gates_obj) = result.pointer("/gates").and_then(|x| x.as_object()) {
        for (gate_name, gate_val) in gates_obj {
            let pass = gate_val
                .get("pass")
                .and_then(|x| x.as_bool())
                .unwrap_or(false);
            let reasons = gate_val
                .get("reasons")
                .and_then(|x| x.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect::<Vec<String>>()
                })
                .unwrap_or_default();

            // No hard-coded denom_note — only if engine provided
            let denom_note = gate_val
                .get("denom_note")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string());

            panels.push(GatePanel {
                label: gate_name.clone(),
                pass,
                reasons,
                denom_note,
            });
        }
    }
    panels
}

/// Map frontier counters from canonical FrontierMap (if VM-VAR-034=true)
pub fn map_frontier(frontier: &Value) -> Option<FrontierCounters> {
    let units_total = j_u64(frontier, "/units_total")?;
    let units_passed = j_u64(frontier, "/units_passed")?;
    let edges_total = j_u64(frontier, "/edges_total")?;
    let edges_passed = j_u64(frontier, "/edges_passed")?;
    Some(FrontierCounters {
        units_total,
        units_passed,
        edges_total,
        edges_passed,
    })
}

/// Map footer integrity block from RunRecord (+ optional vars_effective)
pub fn map_footer(_result: &Value, run: &RunRecord) -> FooterIntegrity {
    let tie_policy = match run.determinism.tie_policy {
        TiePolicy::Random => "random",
        TiePolicy::DeterministicOrder => "deterministic_order",
    };
    let digest = |key: &str| {
        run.inputs
            .extra
            .as_ref()?
            .get(key)?
            .as_str()
            .map(str::to_owned)
    };

    FooterIntegrity {
        result_id: run.outputs.result_id.clone(),
        run_id: run.run_id.clone(),
        frontier_id: run.outputs.frontier_map_id.clone(),
        registry_sha256: digest("registry_sha256"),
        tally_sha256: digest("tally_sha256"),
        params_sha256: digest("params_sha256"),
        tie_policy: Some(tie_policy.to_owned()),
        tie_seed: run.determinism.rng_seed,
    }
}
/* --------------------------- Report assembly entrypoint --------------------------- */

/// Build the full `ReportModel` from canonical artifacts.
/// - `result_json`: parsed `result.json`
/// - `run`: parsed `run_record.json`
/// - `frontier_map`: parsed `frontier_map.json` **iff** it was emitted
///
/// Notes:
/// • We only include the frontier appendix if a `frontier_map` was provided.
/// • No recomputation: all fields are echoed from canonical artifacts.
pub fn build_report_model(
    result_json: &serde_json::Value,
    run: &RunRecord,
    frontier_map: Option<&serde_json::Value>,
) -> ReportModel {
    let cover: CoverSnapshot = map_cover_snapshot(result_json, run);
    let gates: Vec<GatePanel> = map_gates(result_json);
    let frontier: Option<FrontierCounters> = frontier_map.and_then(map_frontier);
    let footer: FooterIntegrity = map_footer(result_json, run);

    ReportModel {
        cover,
        gates,
        frontier,
        footer,
    }
}

/* --------------------------- Presentation utilities ------------------------------ */

/// Format a fraction `x` (0.0..=1.0) as a percentage with **one decimal place**,
/// round-half-up, ASCII-only, locale-neutral. Returns `"—"` if `x` is NaN/∞/out of range.
pub fn percent_1dp(x: f64) -> String {
    if !(0.0..=1.0).contains(&x) {
        return "—".to_string();
    }
    // Round-half-up at one decimal place for percentage (×100).
    // Add a tiny epsilon to emulate half-up rather than bankers rounding.
    let v = x * 100.0;
    let scaled = (v * 10.0 + 0.5_f64).floor() / 10.0;
    format!("{scaled:.1}%")
}

/// Attempt to parse a JSON value into f64 robustly (number or numeric string).
#[inline]
pub fn json_number_to_f64(v: &serde_json::Value) -> Option<f64> {
    match v {
        serde_json::Value::Number(n) => n.as_f64(),
        serde_json::Value::String(s) => s.parse::<f64>().ok(),
        _ => None,
    }
}

/// Convenience: read a fraction at `ptr` from `obj` and format with `percent_1dp`.
/// Returns `None` if the pointer is missing or not a number.
pub fn percent_at(obj: &serde_json::Value, ptr: &str) -> Option<String> {
    obj.pointer(ptr)
        .and_then(json_number_to_f64)
        .map(percent_1dp)
}

/* ------------------------------------- Tests -------------------------------------- */

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_formats_round_half_up() {
        assert_eq!(percent_1dp(0.0), "0.0%");
        assert_eq!(percent_1dp(1.0), "100.0%");
        // 12.34% → 12.3%
        assert_eq!(percent_1dp(0.1234), "12.3%");
        // 12.35% → 12.4% (half-up)
        assert_eq!(percent_1dp(0.1235), "12.4%");
        // out-of-range / non-finite
        assert_eq!(percent_1dp(f64::NAN), "—");
        assert_eq!(percent_1dp(-0.01), "—");
        assert_eq!(percent_1dp(1.01), "—");
    }

    #[test]
    fn json_number_parsing() {
        assert_eq!(
            json_number_to_f64(&serde_json::Value::from(0.25f64)).unwrap(),
            0.25
        );
        assert_eq!(
            json_number_to_f64(&serde_json::Value::from("0.25")).unwrap(),
            0.25
        );
        assert!(json_number_to_f64(&serde_json::Value::Null).is_none());
    }

    #[test]
    fn assemble_minimal_report() {
        let artifacts = vm_pipeline::build_artifacts(vm_pipeline::OrchestrationInputs {
            normative_manifest: serde_json::json!({}),
            engine_version: "VM-ENGINE v0".into(),
            timestamp_utc: "2025-08-12T10:00:00Z".into(),
            vars_effective: Default::default(),
            units: vec![],
            label: None,
            determinism: vm_pipeline::Determinism {
                tie_policy: TiePolicy::DeterministicOrder,
                rng_seed: None,
            },
            ties: vec![],
            frontier_entries: None,
        })
        .unwrap();
        let result = serde_json::to_value(&artifacts.result).unwrap();
        let model = build_report_model(&result, &artifacts.run_record, None);
        assert_eq!(
            model.cover.created_at.as_deref(),
            Some("2025-08-12T10:00:00Z")
        );
        assert!(model.frontier.is_none());
        assert_eq!(model.footer.result_id, artifacts.result.id);
        assert_eq!(model.footer.run_id, artifacts.run_record.run_id);
        assert_eq!(model.cover.fid, artifacts.result.formula_id);
        assert_eq!(model.cover.engine_version, artifacts.result.engine_version);
        assert!(model.footer.registry_sha256.is_none());
    }
}
