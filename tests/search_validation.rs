// SPDX-FileCopyrightText: 2026 Strike Group Co., Ltd.
//
// SPDX-License-Identifier: Apache-2.0

use std::process::Command;

#[test]
fn rejects_invalid_search_inputs_before_resolving_credentials() {
    let cases = [
        (vec!["deals", "--company", "  "], "value must not be empty"),
        (vec!["deals", "--scheme", "  "], "invalid value"),
        (vec!["deals", "--deal-direction", "  "], "invalid value"),
        (vec!["deals", "--area", "  "], "value must not be empty"),
        (
            vec![
                "deals",
                "--min-acquisition-price-jpy",
                "2",
                "--max-acquisition-price-jpy",
                "1",
            ],
            "minimum acquisition price must not exceed",
        ),
    ];
    for (args, message) in cases {
        let output = Command::new(env!("CARGO_BIN_EXE_maonline"))
            .env("MAONLINE_API_KEY", "")
            .args(&args)
            .output()
            .unwrap();
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(message), "{args:?}: {stderr}");
    }
}

#[test]
fn rejects_invalid_pagination_on_deals() {
    for (options, message) in [
        (vec!["--page", "0"], "invalid value"),
        (vec!["--per-page", "201"], "invalid value"),
        (vec!["--per-page", "0"], "invalid value"),
        (
            vec!["--per-page", "200", "--page", "9223372036854775807"],
            "too large",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_maonline"))
            .arg("deals")
            .args(&options)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(stderr.contains(message), "{options:?}: {stderr}");
    }
}

#[test]
fn rejects_legacy_interface_and_out_of_range_prices() {
    for args in [
        vec!["ma-data"],
        vec!["m"],
        vec!["deals", "--limit", "0"],
        vec!["deals", "--min-price", "1"],
        vec!["deals", "--inout", "IN-IN"],
        vec!["deals", "--scheme", "4"],
        vec!["deals", "--min-acquisition-price-jpy", "-1"],
        vec![
            "deals",
            "--max-acquisition-price-jpy",
            "9223372036854775808",
        ],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_maonline"))
            .args(&args)
            .output()
            .unwrap();
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!stderr.contains("failed to resolve"), "{args:?}: {stderr}");
    }
}

#[test]
fn rejects_new_invalid_filters_before_resolving_credentials() {
    for args in [
        vec!["--buyer", " "],
        vec!["--target", " "],
        vec!["--seller", " "],
        vec!["--keyword", " "],
        vec!["--industry", " "],
        vec!["--disclosed-from", "2026-02-29"],
        vec!["--disclosed-to", "2026-1-01"],
        vec![
            "--disclosed-from",
            "2026-12-31",
            "--disclosed-to",
            "2026-01-01",
        ],
        vec!["--disclosed-month", "0"],
        vec!["--disclosed-month", "13"],
        vec!["--min-transaction-value-jpy", "-1"],
        vec!["--max-transaction-value-jpy", "9223372036854775808"],
        vec![
            "--min-transaction-value-jpy",
            "2",
            "--max-transaction-value-jpy",
            "1",
        ],
        vec!["--party-role", "買い手"],
        vec!["--party-role", "対象企業", "--area", "東京都"],
        vec!["--sub-scheme", "TOB", "--no-sub-schemes"],
        vec!["--sub-scheme", "ＴＯＢ"],
        vec!["--scheme", "合併,事業譲渡"],
        vec!["--industry-relationship", "1"],
        vec!["--deal-direction", "IN-IN"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_maonline"))
            .env("MAONLINE_API_KEY", "")
            .arg("deals")
            .args(&args)
            .output()
            .unwrap();
        assert!(!output.status.success(), "{args:?}");
        assert!(output.stdout.is_empty(), "{args:?}");
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(!stderr.contains("failed to resolve"), "{args:?}: {stderr}");
        assert!(
            !stderr.contains("API request started"),
            "{args:?}: {stderr}"
        );
    }
}
