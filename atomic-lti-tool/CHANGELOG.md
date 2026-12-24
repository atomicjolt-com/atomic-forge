# Changelog

All notable changes to `atomic-lti-tool` are listed here. Versions follow [Semantic Versioning](https://semver.org/).

| Version | Breaking | Main change |
| --- | --- | --- |
| 3.0.0 | Yes | Moves to `atomic-lti` 3 and `jsonwebtoken` 12; dynamic registration passes the platform configuration to your store |

## 3.0.0

### Breaking

- `atomic-lti` is now version 3 (was 2.2). Its types and traits are part of this crate's public API, so upgrade both together. See the [`atomic-lti` changelog](https://github.com/atomicjolt-com/atomic-forge/blob/main/atomic-lti/CHANGELOG.md).
- `dynamic_registration_finish` and `dynamic_registration_init_html` take a new last argument, `openid_configuration_url: &str`.
- `DynamicRegistrationStore` in `atomic-lti` 3 changed. `handle_platform_response` now also receives the platform configuration, and `registration_html` also receives `openid_configuration_url`.
- If you write your own registration form, post the URL back as `openid_configuration`. `dynamic_registration_finish` fetches the platform configuration from it again.

### Fixed

The OIDC init handler now redirects with 303 See Other (was 307). A 307 made the browser send a POST to the platform's authorization endpoint, which platforms reject with a 403.

### Security

Moves to `jsonwebtoken` 12, which clears [RUSTSEC-2026-0620](https://rustsec.org/advisories/RUSTSEC-2026-0620.html) in `curve25519-dalek` 4.1.3.
