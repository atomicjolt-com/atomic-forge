# Changelog

All notable changes to `atomic-lti-tool-axum` are listed here. Versions follow [Semantic Versioning](https://semver.org/).

| Version | Breaking | Main change |
| --- | --- | --- |
| 2.0.0 | Yes | Moves to `atomic-lti` 3, `atomic-lti-tool` 3 and `jsonwebtoken` 12 |

## 2.0.0

### Breaking

- `atomic-lti` and `atomic-lti-tool` are now version 3 (both were 2.2). Their types and traits are part of this crate's public API, so upgrade all three together. See the [`atomic-lti`](https://github.com/atomicjolt-com/atomic-forge/blob/main/atomic-lti/CHANGELOG.md) and [`atomic-lti-tool`](https://github.com/atomicjolt-com/atomic-forge/blob/main/atomic-lti-tool/CHANGELOG.md) changelogs.
- `ToolError::Jwt` holds a `jsonwebtoken` 12 error (was 10).

### Fixed

The OIDC init handler now redirects with 303 See Other (was 307). A 307 made the browser send a POST to the platform's authorization endpoint, which platforms reject with a 403.

### Security

Moves to `jsonwebtoken` 12, which clears [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) in `curve25519-dalek` 4.1.3.
