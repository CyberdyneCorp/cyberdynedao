# The secure SDLC

Security isn't a phase at the end — it's woven through development. Each stage
has its tooling:

- **Design** — threat modeling (STRIDE), security requirements, secure
  defaults.
- **Code** — secure-coding standards, peer review with a security lens,
  pre-commit secret scanning.
- **Build/CI** — automated gates:
  - **SAST** (static analysis) — scans source for vulnerable patterns.
  - **SCA** (software composition analysis) — flags vulnerable/outdated
    dependencies (your biggest real-world risk surface).
  - **Secret scanning** — blocks committed keys.
- **Test** — **DAST** (dynamic analysis) hits the running app; **fuzzing**
  throws malformed input; penetration testing for depth.
- **Deploy** — signed artefacts, hardened configs, least-privilege IAM,
  infrastructure-as-code scanning.
- **Operate** — monitoring, patching, incident response.

The principle is **shift left**: catch issues as early (and cheaply) as possible.
A vulnerability found in design costs almost nothing; the same flaw found in
production after a breach can cost a company its reputation. Supply-chain
security (signing, SBOMs, pinned dependencies) is now a first-class concern after
high-profile attacks.
