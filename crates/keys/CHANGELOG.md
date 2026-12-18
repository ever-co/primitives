# Changelog

## 0.1.0

Initial release: Ed25519 seeds, `kid` derivation, strict canonical base64url, JWK export with the RFC 7638 thumbprint, and one compact JWS profile (`EdDSA`) whose JSON parts this crate serializes itself. The host brings the seed; this crate reads no entropy source and signs nothing but a claim set.
