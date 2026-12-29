//! Firmware update checking and notification
//!
//! Handles checking for available firmware updates using the
//! fwupd daemon (`fwupdmgr`). Refreshes the firmware metadata cache
//! and queries for available updates, then sends notifications with the results.

use crate::common::{App, NotificationType, notify, notify_error};
use regex::Regex;
use std::process::Command;

/// Matches `'Device ID: <id>'` lines in fwupdmgr output, which indicate
/// devices with available updates.
fn get_device_id_pattern() -> Regex {
    Regex::new(r"'Device ID:\s+\w+'").unwrap()
}

/// Counts devices with available firmware updates in fwupdmgr output.
///
/// # Examples
///
/// ```
/// # use aptupdatechecker::fw_update::count_firmware_updates;
/// let output = "'Device ID: 12345'\n'Device ID: 67890'";
/// assert_eq!(count_firmware_updates(output), 2);
/// ```
pub fn count_firmware_updates(output: &str) -> usize {
    let pattern = get_device_id_pattern();
    pattern.find_iter(output).count()
}

/// Formats a firmware update message with the count and installation instructions.
///
/// # Examples
///
/// ```
/// # use aptupdatechecker::fw_update::format_firmware_message;
/// assert_eq!(
///     format_firmware_message(2),
///     "2 firmware updates are available.\nRun 'fwupdmgr update' to install them."
/// );
/// ```
pub fn format_firmware_message(count: usize) -> String {
    format!(
        "{} firmware updates are available.\nRun 'fwupdmgr update' to install them.",
        count
    )
}

/// Refreshes firmware metadata and checks for available updates.
///
/// Requires `fwupdmgr` to be installed and accessible in the system PATH.
pub fn update_and_check() {
    if update_fw_update_cache() {
        check_for_fw_updates();
    }
}

/// Refreshes the firmware update metadata cache via `fwupdmgr refresh --force`.
///
/// The `--force` flag ensures the cache refreshes regardless of last update time.
///
/// # Panics
///
/// Panics if `fwupdmgr` is not installed or not in PATH.
fn update_fw_update_cache() -> bool {
    let output = Command::new("fwupdmgr")
        .arg("refresh")
        .arg("--force")
        .output()
        .expect("Failed to execute fwupdmgr refresh command");

    if output.status.success() {
        true
    } else {
        let error_message = String::from_utf8_lossy(&output.stderr);
        notify_error(
            App::Fwupd,
            "Firmware Update Cache Refresh Failed",
            &format!("Failed to refresh firmware update cache: {}", error_message),
        );
        false
    }
}

/// Queries `fwupdmgr get-updates` and notifies when updates exist.
///
/// Parses "Device ID:" lines via regex because `fwupdmgr` does not
/// provide machine-readable output.
///
/// # Panics
///
/// Panics if `fwupdmgr` is not installed or not in PATH.
fn check_for_fw_updates() {
    let output = Command::new("fwupdmgr")
        .arg("get-updates")
        .output()
        .expect("Failed to execute fwupdmgr get-updates command");

    // fwupdmgr exits with code 0 when updates are available, code 2 when no updates available
    let exit_code = output.status.code().unwrap_or(1);

    if output.status.success() || exit_code == 2 {
        let stdout = String::from_utf8_lossy(&output.stdout);
        let match_count = count_firmware_updates(&stdout);
        if match_count > 0 {
            let message = format_firmware_message(match_count);
            notify(
                NotificationType::Info,
                App::Fwupd,
                "Firmware Updates Available",
                &message,
            );
        } else {
            println!("No firmware updates available.");
        }
    } else {
        let error_message = String::from_utf8_lossy(&output.stderr);
        notify_error(
            App::Fwupd,
            "Firmware Update Check Failed",
            &format!("Failed to check for firmware updates: {}", error_message),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn test_count_firmware_updates_none() {
        let output = "No updates available";
        assert_eq!(count_firmware_updates(output), 0);
    }

    #[test]
    fn test_count_firmware_updates_single() {
        let output = "Some text\n'Device ID: abc123'\nMore text";
        assert_eq!(count_firmware_updates(output), 1);
    }

    #[test]
    fn test_count_firmware_updates_multiple() {
        let output = "'Device ID: abc123'\n'Device ID: def456'\n'Device ID: ghi789'";
        assert_eq!(count_firmware_updates(output), 3);
    }

    #[test]
    fn test_count_firmware_updates_empty() {
        let output = "";
        assert_eq!(count_firmware_updates(output), 0);
    }

    #[test]
    fn test_count_firmware_updates_with_whitespace() {
        let output = "'Device ID:   xyz999'";
        assert_eq!(count_firmware_updates(output), 1);
    }

    #[test]
    fn test_count_firmware_updates_mixed_content() {
        let output = r#"
            Firmware updates available:
            'Device ID: device1'
            Some other text
            'Device ID: device2'
            Random content
        "#;
        assert_eq!(count_firmware_updates(output), 2);
    }

    #[test]
    fn test_count_firmware_updates_malformed_device_id() {
        // Missing closing quote
        assert_eq!(count_firmware_updates("'Device ID: abc123"), 0);
        // No ID after colon
        assert_eq!(count_firmware_updates("'Device ID:  '"), 0);
        // Missing opening quote
        assert_eq!(count_firmware_updates("Device ID: abc123'"), 0);
        // Extra text inside quotes
        assert_eq!(count_firmware_updates("'Device ID: abc 123'"), 0);
    }

    #[test]
    fn test_count_firmware_updates_partial_matches() {
        // One valid, one malformed — should count only the valid one
        let output = "'Device ID: valid1'\n'Device ID: '\nDevice ID: noquotes";
        assert_eq!(count_firmware_updates(output), 1);
    }

    #[test]
    fn test_format_firmware_message_single() {
        let msg = format_firmware_message(1);
        assert_eq!(
            msg,
            "1 firmware updates are available.\nRun 'fwupdmgr update' to install them."
        );
    }

    #[test]
    fn test_format_firmware_message_multiple() {
        let msg = format_firmware_message(5);
        assert_eq!(
            msg,
            "5 firmware updates are available.\nRun 'fwupdmgr update' to install them."
        );
        assert!(msg.contains("5"));
    }

    #[test]
    fn test_format_firmware_message_zero() {
        let msg = format_firmware_message(0);
        assert_eq!(
            msg,
            "0 firmware updates are available.\nRun 'fwupdmgr update' to install them."
        );
    }

    #[test]
    fn test_format_firmware_message_contains_instruction() {
        for count in [0, 1, 5, 100] {
            let msg = format_firmware_message(count);
            assert!(msg.contains("Run 'fwupdmgr update' to install them."));
        }
    }

    #[test]
    fn test_format_firmware_message_multiline() {
        let msg = format_firmware_message(3);
        assert!(msg.contains('\n'));
        let lines: Vec<&str> = msg.lines().collect();
        assert_eq!(lines.len(), 2);
    }

    #[test]
    fn test_format_firmware_message_count_in_message() {
        for count in [1, 2, 10, 50] {
            let msg = format_firmware_message(count);
            assert!(msg.contains(&count.to_string()));
        }
    }

    #[test]
    fn test_get_device_id_pattern_valid() {
        let pattern = get_device_id_pattern();
        assert!(pattern.is_match("'Device ID: abc123'"));
        assert!(pattern.is_match("'Device ID:   xyz'"));
    }

    #[test]
    fn test_get_device_id_pattern_invalid() {
        let pattern = get_device_id_pattern();
        assert!(!pattern.is_match("Device ID: abc123")); // Missing quotes
        assert!(!pattern.is_match("'Device ID: '")); // Missing identifier
        assert!(!pattern.is_match("Random text"));
    }

    #[test]
    fn test_device_id_pattern_consistency() {
        // The pattern should match the same format used in real fwupdmgr output
        let sample_output = "'Device ID: 12a3b4c5'";
        assert_eq!(count_firmware_updates(sample_output), 1);
    }

    // Property-based tests

    /// Generates one line of output and whether it counts as an update.
    ///
    /// Each malformed line has a single defect. A line with two defects can join
    /// with the next line to form a valid match, because `\s` matches newlines.
    fn output_line() -> impl Strategy<Value = (String, bool)> {
        prop_oneof![
            "'Device ID: {1,4}[A-Za-z0-9_]{1,40}'".prop_map(|line| (line, true)),
            "Device ID: {1,4}[A-Za-z0-9_]{1,40}'".prop_map(|line| (line, false)),
            "'Device ID: {1,4}[A-Za-z0-9_]{1,40}".prop_map(|line| (line, false)),
            "'Device ID: {1,4}'".prop_map(|line| (line, false)),
            "[^'\n]*".prop_map(|line| (line, false)),
        ]
    }

    /// Generates pieces of device ID lines that join into near-valid output.
    fn output_fragment() -> impl Strategy<Value = String> {
        prop_oneof![
            Just("'Device ID:".to_string()),
            Just("Device ID:".to_string()),
            Just("'".to_string()),
            "[ \t\n]{1,3}",
            "[ \t\n]{1,3}[A-Za-z0-9_]{1,8}'",
            "[A-Za-z0-9_]{1,8}",
            any::<String>(),
        ]
    }

    proptest! {
        #[test]
        fn count_firmware_updates_matches_number_of_valid_lines(
            lines in prop::collection::vec(output_line(), 0..=30),
        ) {
            let expected = lines.iter().filter(|(_, is_update)| *is_update).count();
            let text: Vec<&str> = lines.iter().map(|(line, _)| line.as_str()).collect();
            prop_assert_eq!(count_firmware_updates(&text.join("\n")), expected);
        }

        #[test]
        fn count_firmware_updates_never_exceeds_device_id_prefixes(
            fragments in prop::collection::vec(output_fragment(), 0..=8),
        ) {
            let output = fragments.concat();
            let prefixes = output.matches("'Device ID:").count();
            prop_assert!(count_firmware_updates(&output) <= prefixes);
        }
    }
}
