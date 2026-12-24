# Changelog

All notable changes to `atomic-lti-test` are listed here. Versions follow [Semantic Versioning](https://semver.org/).

| Version | Breaking | Main change |
| --- | --- | --- |
| 3.0.0 | Yes | Moves to `atomic-lti` 3 and `jsonwebtoken` 12 |

## 3.0.0

### Breaking

The mock stores implement traits from `atomic-lti`, which is now version 3 (was 2.2). Upgrade `atomic-lti` to `"3.0.0"` at the same time. See the [`atomic-lti` changelog](https://github.com/atomicjolt-com/atomic-forge/blob/main/atomic-lti/CHANGELOG.md) for what changed there.

### Security

Moves to `jsonwebtoken` 12, which clears [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) in `curve25519-dalek` 4.1.3.
