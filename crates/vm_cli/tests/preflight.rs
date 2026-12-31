use std::fs;
use std::process::Command;

#[test]
fn preflight_checks_digests_and_refuses_tabulation() {
    let directory = std::env::temp_dir().join(format!("vm-preflight-{}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    for file in ["registry.json", "params.json", "tally.json"] {
        fs::write(directory.join(file), "{}").unwrap();
    }
    let manifest = serde_json::json!({
        "reg_path": "registry.json",
        "params_path": "params.json",
        "ballot_tally_path": "tally.json",
        "inputs_sha256": { "reg_path": vm_io::hasher::sha256_hex(b"{}") }
    });
    let path = directory.join("manifest.json");
    fs::write(&path, manifest.to_string()).unwrap();
    let invoke = |flag: &str| {
        Command::new(env!("CARGO_BIN_EXE_vm"))
            .arg("--manifest")
            .arg(&path)
            .arg(flag)
            .output()
            .unwrap()
    };
    assert!(invoke("--check-manifest").status.success());
    assert_eq!(invoke("--validate-only").status.code(), Some(5));
    fs::write(directory.join("registry.json"), "{\"changed\":true}").unwrap();
    assert_eq!(invoke("--check-manifest").status.code(), Some(2));
    fs::remove_dir_all(directory).unwrap();
}
