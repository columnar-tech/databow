---
icon: lucide/download
---

<!--
Copyright 2026 Columnar Technologies Inc.
SPDX-License-Identifier: Apache-2.0
-->

# Installation

## PyPI

### uv

Install with [uv](https://docs.astral.sh/uv/):

```sh
uv tool install databow
```

### pipx

Install with [pipx](https://pipx.pypa.io/stable/):

```sh
pipx install databow
```

### pip

Install with [pip](https://pip.pypa.io/en/stable/):

```sh
pip install databow
```

## crates.io

Install from [crates.io](https://crates.io/crates/databow):

```sh
cargo install databow
```

## Homebrew

Install with [Homebrew](https://brew.sh/):

```sh
brew install columnar-tech/tap/databow
```

## Source

Install from source:

```sh
git clone https://github.com/columnar-tech/databow.git
cargo install --path databow
```

## PRQL

Support for writing queries in [PRQL](https://prql-lang.org) with [`--prql`](reference.md#-prql) is an optional feature. Enable it when installing from crates.io or source:

```sh
cargo install databow --features prql
```
