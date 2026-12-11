// SPDX-FileCopyrightText: 2026 Strike Group Co., Ltd.
//
// SPDX-License-Identifier: Apache-2.0

use std::process::Command;

#[test]
fn validates_deal_id_before_resolving_credentials() {
    for id in [
        None,
        Some("0"),
        Some("-1"),
        Some("123/456"),
        Some("9223372036854775808"),
    ] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_maonline"));
        command.args(["deal", "--key", " "]);
        if let Some(id) = id {
            command.arg(id);
        }
        let output = command.output().unwrap();
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{id:?}");
        assert!(output.stdout.is_empty(), "{id:?}");
        assert!(error.starts_with("error:"), "{id:?}: {error}");
    }

    let output = Command::new(env!("CARGO_BIN_EXE_maonline"))
        .args(["deal", "9223372036854775807", "--key", " "])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("api key must not be empty"));
}
