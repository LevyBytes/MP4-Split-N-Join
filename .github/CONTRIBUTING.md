# Contributing to MP4 Split N Join

Pull requests are accepted from approved contributors only.

1. Open an issue that describes the fix or feature your pull request would make: what the program does wrong or lacks, the steps that show it, and the behaviour it should have.
2. The maintainer reviews the issue and your GitHub account, then replies in the issue to approve or decline.
3. Once approved, open a pull request that links the issue, with `python scripts\ci.py check` passing: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and the workflow and file size checks. The Checks workflow runs the same on every pull request.

New maintainers are approved the same way: open an issue, and the maintainer reviews it and your GitHub account.
