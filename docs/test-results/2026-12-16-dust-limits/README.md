# P3 dust, fee and transfer-limit evidence

Date: 2026-12-16. Source: `157b46ada755ec28ec2dff374ff6711d2b433625`. Host: macOS aarch64.

**41 passed, 0 failed.** Commands, toolchain versions and SHA-256 log digests are recorded in [manifest.json](manifest.json).

The native/extension and browser/portable suites retain exact-fee and stale-review checks for change of 0/1/999/1000/1001 atoms. New tests sign a 600-input transfer, reject a transfer needing 601 inputs during selection/signing, and reject oversized multi-recipient plans before signing. Existing backup, keyfile, offline-plan and cryptographic tests included in these library suites also passed. Signing fixtures use public unfunded keys; this is not a GUI or real-user transfer test.

The system Rust 1.87 cannot build the current CLI/native-wallet dependency lock because ICU requires at least 1.88. Those tests used an isolated temporary Rust 1.90 installation; dependency locks and the system installation were unchanged. Node tests used Rust 1.87.

## Release boundary

The dust filter remains off. The live public node has not been replaced by this change. GUI workflows, installed applications on each supported OS, signed artifacts, and the public testnet cross-wallet transfer still require the C2/R1/R4 release checks. These results do not authorize mainnet or claim independent audit.
