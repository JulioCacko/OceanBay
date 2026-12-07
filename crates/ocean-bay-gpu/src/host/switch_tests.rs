/// Set in the process [`child`] starts, to what that process expects
/// the switches to read as: `on` or `off`.
const EXPECT: &str = "OCEAN_BAY_SWITCH_TEST_EXPECT";

/// The switches under test: read once per process, so each value is
/// tried in a process of its own.
const SWITCHES: [&str; 2] = ["OCEAN_BAY_D3D12_DRED", "OCEAN_BAY_NAME_OBJECTS"];

/// Starts this test binary again for this test, with every switch set to
/// `value`, and returns what it printed if it passed.
fn child(value: &str, expect: &str) -> Result<(), String> {
    let mut command =
        std::process::Command::new(std::env::current_exe().expect("this test binary"));
    command
        .args([
            "--exact",
            "host::switch_tests::set_switches_read_by_their_words",
            "--test-threads=1",
        ])
        .env(EXPECT, expect);
    for name in SWITCHES {
        command.env(name, value);
    }
    let out = command.output().expect("the test binary started again");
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

/// `=0`, `off`, `false`, `no` and an empty value leave the switches
/// off, as unset does, where they once turned them on for any value;
/// `=1` and `on` turn them on.
#[test]
fn set_switches_read_by_their_words() {
    match std::env::var(EXPECT).as_deref() {
        Ok("on") => {
            assert!(super::dred_on(), "OCEAN_BAY_D3D12_DRED");
            assert!(super::names_on(), "OCEAN_BAY_NAME_OBJECTS");
        }
        Ok("off") => {
            assert!(!super::dred_on(), "OCEAN_BAY_D3D12_DRED");
            assert!(!super::names_on(), "OCEAN_BAY_NAME_OBJECTS");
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
