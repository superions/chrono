use std::fs;
use std::process::Command;
use windows_bindgen::bindgen;

#[test]
fn gen_bindings() {
    let existing = fs::read_to_string(BINDINGS).unwrap();
    let out = std::env::temp_dir().join(format!("chrono-win-bindings-{}.rs", std::process::id()));
    let _ = fs::remove_file(&out);

    bindgen([
        "--out",
        out.to_str().unwrap(),
        "--sys",
        "--filter",
        "GetTimeZoneInformationForYear",
        "SystemTimeToFileTime",
        "SystemTimeToTzSpecificLocalTime",
        "TzSpecificLocalTimeToSystemTime",
    ]);

    let new = fs::read_to_string(&out).unwrap();
    let _ = fs::remove_file(&out);

    let has_rustfmt =
        Command::new("rustfmt").arg("--version").output().is_ok_and(|o| o.status.success());
    if has_rustfmt {
        // Check the formatted output is identical to the committed file.
        // Ignore line endings chosen by the checkout.
        assert!(new.lines().eq(existing.lines()), "generated file `{BINDINGS}` is changed.");
    } else {
        // Without rustfmt in the active toolchain, windows-bindgen emits raw tokens; verify
        // that all non-whitespace tokens still match the committed bindings verbatim.
        let strip_ws = |s: &str| s.bytes().filter(|b| !b.is_ascii_whitespace()).collect::<Vec<_>>();
        assert_eq!(strip_ws(&new), strip_ws(&existing), "generated file `{BINDINGS}` is changed.");
    }
}

const BINDINGS: &str = "src/offset/local/win_bindings.rs";
