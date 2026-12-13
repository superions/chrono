use std::fs;
use windows_bindgen::bindgen;

#[test]
fn gen_bindings() {
    let existing = fs::read_to_string(BINDINGS).unwrap();

    bindgen([
        "--out",
        BINDINGS,
        "--flat",
        "--no-comment",
        "--no-deps",
        "--sys",
        "--filter",
        "GetTimeZoneInformationForYear",
        "SystemTimeToFileTime",
        "SystemTimeToTzSpecificLocalTime",
        "TzSpecificLocalTimeToSystemTime",
    ])
    .unwrap();

    // Check the output is the same as before.
    // Ignore line endings chosen by the checkout.
    let new = fs::read_to_string(BINDINGS).unwrap();
    if !new.lines().eq(existing.lines()) {
        panic!("generated file `{BINDINGS}` is changed.");
    }
}

const BINDINGS: &str = "src/offset/local/win_bindings.rs";
