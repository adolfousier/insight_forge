# Security Policy

## Reporting a Vulnerability

**Do not open a public issue for security vulnerabilities.**

Email **adolfousier@gmail.com** with:

- Description of the vulnerability
- Steps to reproduce
- Potential impact

You'll receive a response within 48 hours. We'll keep you updated on the fix progress.

## Scope

Security issues in the Insight Forge codebase itself are in scope. This includes:

- SSRF bypasses in the URL validator
- Authentication bypasses
- Information disclosure
- Denial of service vulnerabilities
- Unsafe deserialization

Out of scope:

- Issues in third-party dependencies (report upstream)
- Social engineering
- Physical security

## Security Measures

Insight Forge implements:

- SSRF protection (private IP blocking, scheme restrictions)
- Constant-time API key comparison
- URL count limits per request
- Non-root Docker container execution
- Environment variable-based secrets management
- Proper logging without secret exposure

## Supported Versions

| Version | Supported |
| ------- | --------- |
| 0.4.x+  | Yes       |
| < 0.4   | No        |
