// Copyright 2026 Columnar Technologies Inc.
// SPDX-License-Identifier: Apache-2.0

fn main() {
    println!("cargo:rerun-if-changed=syntaxes/");
    println!("cargo:rerun-if-changed=themes/");
}
