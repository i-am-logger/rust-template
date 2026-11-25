//! Every input kept for the `machine` fuzz target, its seeds (`fuzz/corpus/machine`)
//! and the inputs it once failed on (`fuzz/regressions/machine`), run through the
//! target's own body on the workspace's toolchain, so a fixed failure stays fixed
//! with no fuzz build.

use std::fs;
use std::path::Path;

#[path = "../../../fuzz/bodies/machine.rs"]
mod machine;

#[test]
fn every_kept_input_of_the_machine_fuzz_target_passes() {
    let fuzz = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../fuzz"));
    let mut kept = 0_usize;
    for folder in ["corpus/machine", "regressions/machine"] {
        let Ok(entries) = fs::read_dir(fuzz.join(folder)) else {
            continue;
        };
        for entry in entries {
            let path = entry.expect("a folder entry").path();
            machine::check(&fs::read(&path).expect("a kept input"));
            kept = kept.saturating_add(1);
        }
    }
    assert!(
        kept > 0,
        "no kept input under fuzz/corpus/machine or fuzz/regressions/machine"
    );
}
