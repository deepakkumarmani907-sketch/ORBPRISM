# Security Policy

## Reporting a Vulnerability

If you discover a security issue in **ORBPRISM**, please report it privately through GitHub Security Advisories on the repository (once published) rather than opening a public issue.

Please include:
- A clear description of the issue and affected component.
- Steps to reproduce or a proof of concept.
- ORBPRISM version (`orbprism.exe --version`) and Windows 11 build number.

## Security Design Notes

- ORBPRISM runs without administrator privileges, makes no telemetry calls, and does not inject code into other processes.
- Internal HTTP requests enforce HTTPS with Windows certificate validation (`WinHTTP`).
- Self-update downloads verify exact file size, SHA-256 digest, `--version` output, and automatic handover rollback, and are paused (`UPDATES_READY = false`) until official ORBPRISM releases are published.
- Windows taskbar and notification banner changes are backed up locally before modification and restored on reset, uninstall, or crash recovery.
