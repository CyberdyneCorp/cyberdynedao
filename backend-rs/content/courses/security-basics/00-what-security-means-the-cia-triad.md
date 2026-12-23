# What security means

Security isn't one thing — it's three goals, the **CIA triad**:

- **Confidentiality** — only authorised parties can read the data (encryption,
  access control).
- **Integrity** — data can't be altered undetected (hashes, signatures).
- **Availability** — the system is there when you need it (redundancy,
  DoS protection).

Every control you'll meet maps to one or more of these. A ransomware attack
breaks confidentiality *and* availability; a tampered software update breaks
integrity.

## Think like an attacker: threat modeling

You can't secure everything equally, so you reason about **what** you're
protecting, **from whom**, and **how** they'd attack:

- **Assets** — what's valuable (user data, money, uptime, reputation)?
- **Adversaries** — script kiddies, criminals, insiders, nation states — each
  with different skill and motivation.
- **Attack surface** — every input, endpoint, dependency, and human is a way in.
- **Trust boundaries** — where data crosses from less- to more-trusted (the
  network edge, a process boundary). Most bugs live there.

The mindset that matters: **never trust input**, assume breach, and **defense
in depth** — layers, so one failure isn't game over.
