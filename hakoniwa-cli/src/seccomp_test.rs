use super::*;

fn contains_rule(rules: &[Rule], action: Action, sysname: &str) -> bool {
    rules
        .iter()
        .any(|r| r.action == action && r.sysname == sysname)
}

#[test]
fn test_load_audit() {
    let filter = load("audit").unwrap();
    let rules = filter.get_rules();
    assert!(rules.is_empty());
}

#[test]
fn test_load_seccomp() {
    let filter = load("podman").unwrap();
    let rules = filter.get_rules();

    assert!(contains_rule(&rules, Action::Allow, "accept"));
    assert!(contains_rule(&rules, Action::Allow, "brk"));
    assert!(contains_rule(&rules, Action::Allow, "read"));
    assert!(contains_rule(&rules, Action::Errno(1), "vm86"));
    assert!(contains_rule(&rules, Action::Errno(1), "vm86old"));

    #[cfg(target_arch = "x86_64")]
    {
        // includes#arches
        assert!(contains_rule(&rules, Action::Allow, "arch_prctl"));
        assert!(contains_rule(&rules, Action::Allow, "modify_ldt"));

        // includes#arches
        assert!(!contains_rule(&rules, Action::Allow, "s390_pci_mmio_read"));
        assert!(!contains_rule(&rules, Action::Allow, "s390_pci_mmio_write"));
    }

    // includes#caps
    assert!(contains_rule(&rules, Action::Allow, "sethostname"));
    assert!(contains_rule(&rules, Action::Allow, "clock_settime"));

    // excludes#caps
    assert!(!contains_rule(&rules, Action::Errno(1), "sethostname"));
    assert!(!contains_rule(&rules, Action::Errno(1), "clock_settime"));
}

#[test]
fn test_load_default_errno_eperm() {
    assert_eq!(
        translate_action("SCMP_ACT_ERRNO", None).unwrap(),
        Action::Errno(1)
    );
    assert_eq!(
        translate_action("SCMP_ACT_ERRNO", Some(0)).unwrap(),
        Action::Errno(0)
    );
    assert_eq!(
        translate_action("SCMP_ACT_TRACE", None).unwrap(),
        Action::Trace(0)
    );

    let data = r#"{
        "defaultAction": "SCMP_ACT_ERRNO",
        "syscalls": [
            { "names": ["chroot"], "action": "SCMP_ACT_ERRNO" },
            { "names": ["acct"], "action": "SCMP_ACT_ERRNO", "errnoRet": 0 }
        ]
    }"#;
    let filter = load_str(data).unwrap();
    let rules = filter.get_rules();

    assert!(contains_rule(&rules, Action::Errno(1), "chroot"));
    assert!(contains_rule(&rules, Action::Errno(0), "acct"));
}
