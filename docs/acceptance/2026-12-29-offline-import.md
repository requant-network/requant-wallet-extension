# Offline payment import limits — 2026-12-29

Base: extension main `cf2ef6c6652fcacee6c8ada0d24bd2ae12f2fc6e`.
Fix: `36846d7141b7bec93af2ffdd7a941d47ce1a805e`.

A focused review of the P3/C1 changes found an offline-import gap: a public,
unfunded fixture with one input and 3,000 outputs passed review and signing,
producing a 120,141-byte transaction. Importing that signed result then failed
with `Signed transaction is too large.` No transaction was broadcast.

The shared unsigned-payment parser now rejects transactions over 100,000 bytes
or 600 actual inputs before unlocking/signing. The HD-path count uses the same
input-limit constant. Signing fills existing fixed-width fields, so it does not
increase the encoded size; both plain and height-locked kind-2 transfers were
checked.

Focused validation on macOS aarch64, Rust 1.90.0, Cargo 1.87.0:

```sh
cargo test --locked --offline -p requant-browser-core --test offline_size_limits
git diff --check
```

Result: **3 passed, 0 failed**; diff check passed.

- Over-budget plain/kind-2 imports reject in both review and signing before
  password processing.
- A 601-input transaction rejects even when its HD-path list is empty and its
  encoded size is below the byte limit.
- The adjacent accepted output-size boundary still reviews, signs and imports;
  its review is unchanged and pre/post-signing encoded sizes are identical.

Only public unfunded offline fixtures were used. No normal wallet/profile,
server, real/testnet funds, mainnet settings or RTX 5070 was accessed. The main
working copy was unchanged. This check is not release-signing, browser-store or
live-network acceptance; PR CI remains a separate gate.
