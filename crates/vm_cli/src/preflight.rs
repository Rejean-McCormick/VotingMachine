//! Manifest preflight. The full runner in main.rs requires the unfinished tally pipeline.
mod args;

use std::process::ExitCode;
use vm_io::manifest::{load_and_resolve_manifest, verify_digests, ManifestError};

fn main() -> ExitCode {
    let args = match args::parse_and_validate() {
        Ok(args) => args,
        Err(error) => {
            eprintln!("vm: {error}");
            return ExitCode::from(2);
        }
    };
    if !args.check_manifest {
        eprintln!("vm: full input validation and tabulation are unavailable. Use --check-manifest for preflight.");
        return ExitCode::from(5);
    }
    let Some(path) = args.manifest else {
        eprintln!("vm: --check-manifest requires --manifest");
        return ExitCode::from(2);
    };
    let checked = load_and_resolve_manifest(&path).and_then(|manifest| {
        verify_digests(&manifest)?;
        Ok(manifest)
    });
    match checked {
        Ok(manifest) => {
            if !args.quiet {
                eprintln!("Manifest paths and supplied input digests verified.");
                if manifest.expect.is_some() {
                    eprintln!("Engine and formula expectations require a full run.");
                }
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("vm: {error}");
            match error {
                ManifestError::Io("parse", _) => ExitCode::from(2),
                ManifestError::Io(..) | ManifestError::NotAFile(..) => ExitCode::from(4),
                _ => ExitCode::from(2),
            }
        }
    }
}
