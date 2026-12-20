use super::*;

/// Reference shares -> weight mapping used by libcgroups (systemd and v2
/// managers) and runc: https://github.com/opencontainers/cgroups/pull/20
///
/// Copied from libcgroups 0.7 (`convert_shares_to_cgroup2` in
/// src/systemd/cpu.rs and src/v2/cpu.rs), which keeps it private. Re-check
/// it when bumping libcgroups.
fn convert_shares_to_weight(shares: u64) -> u64 {
    if shares <= 2 {
        return 1;
    }
    if shares >= 262_144 {
        return 10_000;
    }
    let l = (shares as f64).log2();
    let exponent = (l * l + 125.0 * l) / 612.0 - 7.0 / 34.0;
    10f64.powf(exponent).ceil() as u64
}

#[test]
fn test_convert_weight_to_shares_roundtrip() {
    for weight in 1..=10_000 {
        let shares = convert_weight_to_shares(weight);
        assert_eq!(
            convert_shares_to_weight(shares),
            weight,
            "weight {weight} -> shares {shares}"
        );
    }
}

#[test]
fn test_convert_weight_to_shares_defaults() {
    assert_eq!(convert_weight_to_shares(100), 1024);
    assert_eq!(convert_weight_to_shares(1), 2);
    assert_eq!(convert_weight_to_shares(10_000), 262_144);
}
