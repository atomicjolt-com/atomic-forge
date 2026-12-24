# Changelog

All notable changes to `atomic-lti` are listed here. Versions follow [Semantic Versioning](https://semver.org/).

| Version | Breaking | Main change |
| --- | --- | --- |
| 3.0.0 | Yes | Moves to `jsonwebtoken` 12; clears RUSTSEC-2026-0620 |

## 3.0.0

### Breaking

`atomic-lti` now depends on `jsonwebtoken` 12 (was 10). The public API exposes `jsonwebtoken` types, so this is a major release. These items now use `jsonwebtoken` 12 types:

- `JwkSet` in `jwks::decode`, `jwks::decode_w_aud` and `platforms::get_jwk_set`
- `Algorithm` in `constants::ALGORITHM`
- `jsonwebtoken::TokenData` returned by the `jwt` decode functions
- `impl From<jsonwebtoken::errors::Error> for SecureError`

To upgrade, change your own `jsonwebtoken` dependency to `"12"`. If you `match` on `jsonwebtoken::Algorithm`, add a `_` arm, because `Algorithm` is now `#[non_exhaustive]`.

Dynamic registration also changed:

- `DynamicRegistrationStore::handle_platform_response` takes a new first argument, `platform_config: &PlatformConfiguration`.
- `DynamicRegistrationStore::registration_html` takes a new last argument, `openid_configuration_url: &str`.
- `placements` on a dynamic registration LTI message is now `Option<Vec<String>>` (was `Vec<String>`).
- `DynamicRegistrationFinishParams` has a new field, `openid_configuration: Option<String>`.

### Security

Clears [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) in `curve25519-dalek` 4.1.3. `jsonwebtoken` 12 uses `ed25519-dalek` 3, which pulls in `curve25519-dalek` 5.x. The old copy no longer enters your dependency tree through `atomic-lti`.

The same update also removes two older advisories that came in through `jsonwebtoken` 10:

- [RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071.html) in `rsa` 0.9.8 (now `rsa` 0.10)
- [RUSTSEC-2026-0387](https://rustsec.org/advisories/RUSTSEC-2026-0387.html) in `crypto-bigint` 0.5.5 (now 0.7)

### Behavior changes from `jsonwebtoken` 12

`atomic-lti` keeps its own checks the same: RS256 only, and the same audience and expiry rules. `jsonwebtoken` 12 adds these stricter checks:

- It rejects tokens whose `crit` header names an extension it does not know.
- It rejects empty HMAC keys. `atomic-lti` signs and verifies with RSA only, so this does not affect `atomic-lti` itself.
- It checks the types of `sub`, `iss` and `aud` more strictly.

See the [`jsonwebtoken` changelog](https://github.com/Keats/jsonwebtoken/blob/master/CHANGELOG.md) for the full list. `jsonwebtoken` 12 needs Rust 1.88 or later.
