# Security Policy

YUNQUE is under active development and is not yet a 1.0 security-reviewed platform. Do not rely on it as the sole security boundary for production systems.

## Reporting a vulnerability

Please do not publish exploitable details in a public issue. Contact the repository maintainer privately through GitHub's security advisory reporting feature.

Include the affected version or commit, impact, reproduction conditions and any safe proof-of-concept information.

## Security principles

- No custom cryptographic algorithms.
- TLS certificate validation must remain enabled by default.
- Network listeners should make their bind address explicit.
- Avoid logging credentials, tokens or private payloads.
- Validate lengths and resource limits at protocol boundaries.
