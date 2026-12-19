# Instructions for agents

This repository is the Rust port of symfony/maker-bundle (https://github.com/symfony/maker-bundle), pinned in `parity/packages.tsv`. zenstruck/foundry's makers (php2rust/zenstruck--foundry-rs) use it. It ports the parts that user needs and grows only when a user needs more. It holds that one Composer package: match upstream's repository and package boundaries, and organise the code inside the crate the Rust way; every module names the upstream files it ports in its `//! Upstream:` line. The console, container and kernel come from php2rust/symfony--symfony-rs, as pinned git dependencies. Behaviour is learned from real PHP 8.4.27 (`oracle/`, `scripts/record.sh`).

Keep upstream's MIT license and Fabien Potencier's copyright notice, avoid unsafe code and publish = false until the owner decides to publish. No wording that suggests Symfony endorses this work. Run `python scripts/port_check.py` before a merge: `cargo +nightly fmt --check`, clippy `-D warnings`, `cargo test --workspace --all-features`, the script tests and the sources, parity and classes checks (it reuses `dev_check.py full`), and run the Unix-only checks in a fresh Linux container when applicable. Small commits named after the PHP file (`feat(FileManager.php): ...`). Use upstream's message texts; never reword one.

## Binary files

Never add or commit binary files. No exceptions.

This rule covers all tracked files, including executables, libraries, build
output, archives, databases, raster images, fonts, media, and test fixtures.
Use text SVG source for icons. Generate binary test data from source during
tests and keep the generated files ignored. Do not use Git LFS or encode a
binary file merely to bypass this rule.

The rule applies to repository contents. Local builds and tests may create
ignored binary output; never stage or commit that output.
