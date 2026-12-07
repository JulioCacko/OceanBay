/// Set in the process [`child`] starts, to what that process expects
/// `OCEAN_BAY_GPU_TIMING` to read as: `on` or `off`.
const EXPECT: &str = "OCEAN_BAY_SWITCH_TEST_EXPECT";

/// Starts this test binary again for this test, with `OCEAN_BAY_GPU_TIMING`
/// set to `value` (the switch is read once per process, so each value is
/// tried in a process of its own), and returns what it printed if it
/// did not pass.
fn child(value: &str, expect: &str) -> Result<(), String> {
    let out = std::process::Command::new(std::env::current_exe().expect("this test binary"))
        .args([
            "--exact",
            "host::timing_switch_tests::timing_reads_its_words",
            "--test-threads=1",
        ])
        .env(EXPECT, expect)
        .env("OCEAN_BAY_GPU_TIMING", value)
        .output()
        .expect("the test binary started again");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    // One test run: a name that matches none passes with 0.
    if out.status.success() && said.contains("1 passed;") {
        Ok(())
    } else {
        Err(said)
    }
}

/// `OCEAN_BAY_GPU_TIMING=0`, `off`, `false`, `no` and an empty value leave
/// late submission on, as unset does, where they once turned it off in
/// every build; `1` and `on` turn it off.
#[test]
fn timing_reads_its_words() {
    match std::env::var(EXPECT).as_deref() {
        Ok("on") => {
            assert!(super::timing_on(), "timing_on");
            assert!(!super::late(), "late");
        }
        Ok("off") => {
            assert!(!super::timing_on(), "timing_on");
            assert!(super::late(), "late");
        }
        Ok(other) => panic!("{EXPECT} is {other:?}"),
        Err(_) => {
            for value in ["0", "off", "false", "no", ""] {
                child(value, "off")
                    .unwrap_or_else(|said| panic!("{value:?} did not read as off:\n{said}"));
            }
            for value in ["1", "on"] {
                child(value, "on")
                    .unwrap_or_else(|said| panic!("{value:?} did not read as on:\n{said}"));
            }
        }
    }
}
