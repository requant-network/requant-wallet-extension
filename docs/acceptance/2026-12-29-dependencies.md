# Extension dependency update — 2026-12-29

Base: `cf2ef6c6652fcacee6c8ada0d24bd2ae12f2fc6e`.

The extension still pinned Vite 7.3.7 after the matching wallet update had been
prepared. GitHub alert #1 identifies the exposed development-server issue in
[GHSA-p4f5-76q4-ffq7](https://github.com/advisories/GHSA-p4f5-76q4-ffq7).
The direct dependency floor and lockfile now use the patched Vite 7.3.8.

The first audit after the Vite change reported one moderate advisory affecting
two transitive semver installations. Only those lock entries were updated:
6.3.1 → 6.3.2 and 7.8.5 → 7.8.6, within their existing major versions. See
[GHSA-rfgr-cjwv-66j6](https://github.com/advisories/GHSA-rfgr-cjwv-66j6).

The final `npm audit --json` exited 0 and reported **0 known vulnerabilities**.
Only package.json and the three package-lock entries changed; no audit
suppression, unrelated dependency upgrade or application source change was used.
The default development server remains bound to 127.0.0.1.

The full extension build and browser checks are delegated to the normal PR CI
once for this final source. They were not duplicated locally: this clean copy
has no generated WASM bindings or local WASM target. CI success is a separate
integration gate and must be recorded before merging. This audit result does
not establish that the application has no vulnerabilities.

No installed extension, user profile, wallet, live payment, public server,
signing key, update feed or mainnet setting was touched. This branch is separate
from the offline payment import correction in PR #14.
