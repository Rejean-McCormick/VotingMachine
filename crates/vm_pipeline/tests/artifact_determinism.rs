use serde_json::json;
use vm_pipeline::{
    build_artifacts, write_artifacts, Determinism, OrchestrationInputs, TieEvent, TiePolicy,
    UnitResult,
};

fn inputs() -> OrchestrationInputs {
    OrchestrationInputs {
        normative_manifest: json!({"method": "plurality", "tie_policy": "random"}),
        engine_version: "VM-ENGINE v0".into(),
        timestamp_utc: "2026-01-01T00:00:00Z".into(),
        vars_effective: Default::default(),
        units: vec![UnitResult {
            unit_id: "U:01".into(),
            assigned_to: Some("OPT:A".into()),
            score: None,
        }],
        label: None,
        determinism: Determinism {
            tie_policy: TiePolicy::Random,
            rng_seed: Some(42),
        },
        ties: vec![TieEvent {
            unit_id: "U:01".into(),
            note: None,
        }],
        frontier_entries: None,
    }
}

#[test]
fn identical_inputs_produce_identical_artifacts() {
    let dir = std::env::temp_dir().join(format!("vm-artifacts-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let first = build_artifacts(inputs()).unwrap();
    let mut reordered = inputs();
    reordered.normative_manifest = json!({"tie_policy": "random", "method": "plurality"});
    let second = build_artifacts(reordered).unwrap();
    write_artifacts(&dir.join("a"), &first).unwrap();
    write_artifacts(&dir.join("b"), &second).unwrap();
    for name in ["result.json", "run_record.json"] {
        let bytes = std::fs::read(dir.join("a").join(name)).unwrap();
        assert_eq!(bytes, std::fs::read(dir.join("b").join(name)).unwrap());
        assert!(bytes.ends_with(b"\n"));
        assert!(!bytes.contains(&b'\r'));
    }
    assert_eq!(first.run_record.outputs.result_id, first.result.id);
    assert_eq!(first.run_record.determinism.rng_seed, Some(42));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn seed_is_recorded_only_for_a_random_tie() {
    let mut input = inputs();
    input.ties.clear();
    assert_eq!(
        build_artifacts(input)
            .unwrap()
            .run_record
            .determinism
            .rng_seed,
        None
    );
    let mut input = inputs();
    input.determinism.rng_seed = None;
    assert!(build_artifacts(input).is_err());
}
