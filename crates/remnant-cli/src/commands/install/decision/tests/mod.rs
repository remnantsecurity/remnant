use super::*;

#[test]
fn proceeds_when_all_verdicts_are_admitted() {
    let verdicts = vec![package_verdict(VerdictCategory::Admitted)];

    assert_eq!(decide(&verdicts), InstallDecision::Proceed);
}

#[test]
fn aborts_when_any_verdict_is_not_admitted() {
    for category in [
        VerdictCategory::BlockedIntegrity,
        VerdictCategory::BlockedPolicy,
        VerdictCategory::BlockedParse,
        VerdictCategory::Error,
    ] {
        let verdicts = vec![
            package_verdict(VerdictCategory::Admitted),
            package_verdict(category),
        ];

        assert_eq!(
            decide(&verdicts),
            InstallDecision::Abort,
            "{category:?} alongside an admitted verdict should abort"
        );
    }
}

#[test]
fn returns_none_for_admitted_verdict_line() {
    assert_eq!(
        format_verdict_line(&package_verdict(VerdictCategory::Admitted), false),
        None
    );
}

#[test]
fn formats_enforced_block_line() {
    let verdict = policy_blocked_verdict();

    assert_eq!(
        format_verdict_line(&verdict, false),
        Some(String::from(
            "remnant: blocked example@1.0.0: blocked_policy [install-scripts-disallowed]"
        ))
    );
}

#[test]
fn formats_multiple_finding_ids_with_comma_space_separator() {
    let verdict = PackageVerdict {
        finding_ids: vec![
            String::from("install-scripts-disallowed"),
            String::from("suspicious-file-detected"),
        ],
        ..package_verdict(VerdictCategory::BlockedPolicy)
    };

    assert_eq!(
        format_verdict_line(&verdict, false),
        Some(String::from(
            "remnant: blocked example@1.0.0: blocked_policy [install-scripts-disallowed, suspicious-file-detected]"
        ))
    );
}

#[test]
fn formats_dry_run_flagged_line() {
    let verdict = policy_blocked_verdict();

    assert_eq!(
        format_verdict_line(&verdict, true),
        Some(String::from(
            "remnant: flagged example@1.0.0: blocked_policy [install-scripts-disallowed]"
        ))
    );
}

#[test]
fn summarizes_all_admitted_packages() {
    let verdicts = vec![
        package_verdict(VerdictCategory::Admitted),
        package_verdict(VerdictCategory::Admitted),
    ];

    assert_eq!(
        format_summary_line(&verdicts, false),
        "remnant: analyzed 2 package(s), 2 admitted, 0 blocked"
    );
}

#[test]
fn summarizes_blocked_packages_outside_dry_run() {
    let verdicts = vec![
        package_verdict(VerdictCategory::Admitted),
        package_verdict(VerdictCategory::BlockedPolicy),
    ];

    assert_eq!(
        format_summary_line(&verdicts, false),
        "remnant: analyzed 2 package(s), 1 admitted, 1 blocked"
    );
}

#[test]
fn summarizes_flagged_packages_in_dry_run() {
    let verdicts = vec![
        package_verdict(VerdictCategory::Admitted),
        package_verdict(VerdictCategory::BlockedPolicy),
    ];

    assert_eq!(
        format_summary_line(&verdicts, true),
        "remnant: analyzed 2 package(s), 1 admitted, 1 flagged"
    );
}

#[test]
fn escapes_control_characters_in_verdict_fields() {
    let verdict = PackageVerdict {
        name: String::from("example\npackage"),
        version: String::from("1.0.0"),
        category: VerdictCategory::BlockedPolicy,
        finding_ids: vec![String::from("install\tscripts")],
        detail: String::new(),
    };

    let line = format_verdict_line(&verdict, false).expect("blocked verdict should format");

    assert!(line.contains(r"example\npackage"));
    assert!(line.contains(r"install\tscripts"));
}

fn package_verdict(category: VerdictCategory) -> PackageVerdict {
    PackageVerdict {
        name: String::from("example"),
        version: String::from("1.0.0"),
        category,
        finding_ids: Vec::new(),
        detail: String::new(),
    }
}

fn policy_blocked_verdict() -> PackageVerdict {
    PackageVerdict {
        finding_ids: vec![String::from("install-scripts-disallowed")],
        ..package_verdict(VerdictCategory::BlockedPolicy)
    }
}
