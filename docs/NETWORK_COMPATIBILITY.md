# Network compatibility and release status

This change prepares network identity and recovery compatibility. It does **not** release a mainnet wallet. The desktop, Android, web and extension interfaces remain testnet-only. `MAINNET_LAUNCH` remains `None`; importing a mainnet wallet through these interfaces is rejected.

## Source baseline

- Portable wallet: upstream `requant-network/requant` at `845d0e9f30122fc742799a7bd8855879cff02fd1`, wallet 0.10.0, with the adaptations listed in `vendor/wallet/UPSTREAM.json`.
- Before this change, all ten portable consensus Rust source files matched both upstream `ef789d4e71197e7e32166611aac57ca1578769cd` and `845d0e9f30122fc742799a7bd8855879cff02fd1` byte-for-byte. The differing historical README pins referred to identical consensus files, not different address rules.
- Selected network/HD backport: `9334c041e31d5069881f285bd069c902430dc6bb` (core M3). Only `params.rs` changes in the consensus vendor: a release-gated candidate profile, network lookup and wallet coin type. HD derivation, backup parsing, review and signing use the network coin type.
- The remaining consensus implementation stays on the older portable baseline. This is not a full synchronization with the node, a new signature implementation, or approval of future signature activation. Before enabling new consensus features or mainnet, refresh and qualify all affected clients together.

The extension also receives the main wallet's existing ASCII-only hex guard, eliminating a panic on malformed non-ASCII legacy key input. Both portable Rust source trees now match byte-for-byte.

## Compatibility rules

1. Existing testnet phrases keep `m/44'/1'/account'/chain'/index'` and their existing receive/change addresses. Legacy wallet-v1 backups with no `coin_type` still import on testnet. New backups record it explicitly; conflicting, null, fractional or non-numeric values fail.
2. A future mainnet profile requires a separate approved coin type and explicit backup metadata. Fictional mainnet parameters in tests are only offline fixtures and are not launch settings.
3. Native, web and extension cores require the pinned testnet genesis from `getblock(0)`. Older testnet nodes may omit `chain_id` and `genesis` in `getinfo`; when either field is present it must match the pinned identity. Null or wrong-type fields are rejected, not treated as missing.
4. Checking network metadata does not make an untrusted RPC node honest about balances or chain history. Existing source-transaction, ownership, local-signing and review checks still apply.
5. The gateway forwards original RPC bytes, including new identity fields and large integers; it is not the trust anchor. The client performs identity checks.

## Evidence and remaining release work

Public unfunded vectors in `vendor/wallet/tests/network-vectors.json` were generated from core M3. Both portable implementations must match them exactly. Tests cover legacy encrypted backup recovery, wrong networks/paths, conflicting node metadata, candidate signing-domain separation and unavailable mainnet startup. Local results are under `docs/test-results/2026-12-17-network-compatibility/`; browser builds and E2E run on the PR.

These checks do not replace installation and real testnet transfers through signed macOS/Windows/Linux/Android releases, browser-store delivery, an Explorer comparison, or a fresh-device restore (launch plan C2/R1/R4). The older dust/signing-limit PR must merge before this dependent PR is retargeted to `main`. Required review remains in force.
