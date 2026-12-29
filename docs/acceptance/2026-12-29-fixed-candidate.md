# Fixed extension testnet candidate — 2026-12-29

The integrated extension source `380d497b96e6d91d7592f547e81bed71543629f8`
passed [CI run 52595181064](https://github.com/requant-network/requant-wallet-extension/actions/runs/52595181064).
The run built and packaged the exact `workflow_dispatch` source, passed its
configured Rust, Clippy and Node checks, and passed all **8 browser E2E tests**.
It was dispatched once; no local build or duplicate focused suite was run.

The candidate branch `codex/fixed-testnet-candidate-20261229` combines unchanged
PR #14 (`b48514fccd2cd26bf1635def7cd5277fca4d98ee`) and PR #15
(`213383d9e98ef19fba38db4e6801a9dd8ae88495`) commits through explicit merge
commits, based on main `cf2ef6c6652fcacee6c8ada0d24bd2ae12f2fc6e`.
The PR heads were verified remotely before integration. No merge conflicts or
additional application changes occurred. This includes both the offline import
limits and the Vite/semver dependency fixes. The version remains `0.5.5` on
testnet.

## Verified package

The successful run's `requant-wallet-extension-chromium` archive has ID
`18176277161`. Its downloaded SHA-256 matches GitHub's archive digest:

`754cf78990270dde6dc04a13a897dfd6b3d8fd04c708c47e739ff19b1e90a260`

The packaged `Requant-Wallet-Extension_0.5.5_chromium-testnet.zip` is 1,897,650
bytes, with SHA-256:

`5a6b360647610bea2fbb9c1582a948e3ffb82aa1dc4850973cdb0592845b0407`

Its CI `build-manifest.json` matches the product, testnet network, version,
source commit and ZIP hash; the ZIP's own browser manifest is MV3/version 0.5.5.
The archive was checked before safe extraction. Original archives and packages
remain outside Git.

The [artifact inventory](evidence/fixed-candidate-2026-12-29/extension-build-manifest.json)
contains the archive/run/source binding and individual file hashes. The
[source record](evidence/fixed-candidate-2026-12-29/source-manifest.json)
preserves both candidate families' merge parents and topic heads. These records
are local provenance evidence, not signed GitHub attestations or release feeds.

## Remaining gates

The original PRs still require approval by an eligible other account and
protected-main integration. This candidate and its documentation branch do not
bypass branch protection. No updater or extension release signature, public
feed, store publication, extension installation/reload, real wallet operation
or live payment occurred. The existing updater private key is unavailable in
this session; no key was searched for, generated or replaced. Browser CI does
not establish independent security review or consumer store acceptance.

The separate wallet candidate source is
`926f561508cb01b94d1d1397e7fe232c1afc19c0`; its own workflow and collector
determine its all-platform build evidence. Do not mix artifacts from older
candidate sources with this extension's source record.
