# Everyday secure practices

Most breaches don't need exotic exploits — they walk through unlocked doors.
The habits that prevent the majority of incidents:

- **Patch.** Most exploited vulnerabilities have a fix available; attackers scan
  for the unpatched. Automate updates.
- **Manage secrets properly.** Never hard-code API keys or passwords; never
  commit them to git. Use a secrets manager and **rotate** them.
- **Least privilege everywhere.** Scope tokens, database users, and cloud IAM
  roles to exactly what's needed.
- **MFA on everything** that supports it — especially email, which is the reset
  path for everything else.
- **Encrypt at rest and in transit.** Disk encryption + TLS.
- **Log and monitor.** You can't respond to what you can't see; keep audit
  trails of auth and admin actions.
- **Back up — and test restores.** A backup you've never restored isn't a backup.
- **Assume breach.** Segment networks and design so one compromised component
  can't reach everything.

Security is a process, not a product: small consistent hygiene beats a single
expensive tool.
