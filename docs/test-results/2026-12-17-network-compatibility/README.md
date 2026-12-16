# C1 network compatibility — 2026-12-17

Scope: native/web/extension network identity, legacy HD recovery and a selective M3 backport. Public unfunded fixtures only; no node deployment, mainnet activation or transactions on a live network.

## Local results

- 71 Rust checks passed, 0 failed, 0 ignored on macOS aarch64 / Rust 1.90.0.
- Four reference checks passed against core `9334c041e31d5069881f285bd069c902430dc6bb`. The temporary harness was removed from the core worktree after preserving it here. Its fictional mainnet profile is not a launch configuration.
- JavaScript checks require generated WASM and dist. A direct local invocation could not load those missing build outputs; build, JS and browser E2E are delegated to the PR CI, not counted as passed here.
- Byte equality was checked for the portable Rust source trees in wallet and extension. Golden public vectors pin test/candidate genesis, chain ID and receive/change addresses to the current core reference.

Commands:

```sh
CARGO_BUILD_JOBS=2 cargo test --locked -p requant-extension-core -p requant-browser-core -p requant-wallet-portable
npm run build && npm test && npm run test:e2e  # PR CI
```

The first temporary reference-harness compilation used an unavailable `hex` import; it was corrected to the core RPC encoding helper before the successful recorded reference run. No dependency or production-code workaround was added.

## Limits

Browser CI evidence is attached to the PR, separate from these local logs. Installed platform binaries, signed releases, real testnet transfers, clean-device restore and Explorer reconciliation remain C2/R1/R4 work. The native/portable API checks are local fixtures, not a live payment run. Old testnet nodes may omit new metadata; the separate pinned genesis check remains mandatory. This does not claim that a malicious node serves honest chain state.

See [network compatibility](../../NETWORK_COMPATIBILITY.md) for the exact vendor baseline and release gates.
