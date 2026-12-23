# The Common Data Environment (CDE)

If Level 2 BIM means many models and many parties, where does all the
information live? In the **Common Data Environment (CDE)** - the single
agreed source of information for the project, defined by **ISO 19650**.
Every model, drawing, document and issue passes through it, with managed
access, versioning and an audit trail.

The CDE is organized around an information **workflow with four states**,
and information moves between them through controlled **gates**:

- **Work in Progress (WIP)** - a team's own draft, not yet shared. Private.
- **Shared** - checked and released for other disciplines to use and
  coordinate against, but not yet a contractual deliverable.
- **Published** - reviewed and authorized information, issued for use
  (for construction, for approval).
- **Archived** - a retained record of every previous state - the audit
  trail. Nothing is truly deleted.

Moving from WIP to Shared, and Shared to Published, is a **check/approve
gate**, not a copy - a person authorizes the transition.

A file naming and status convention makes the state explicit, for example:

```text
PRJ-CYB-BR-XX-M3-ST-0001-S3-P02.ifc
  PRJ-CYB   project and originator
  BR-XX     volume/system and level
  M3-ST     3D model, structures
  0001      number
  S3        status code S3 = shared for coordination
  P02       revision P02 (P = preliminary)
```

```mermaid
graph LR
    WIP["Work in progress private"] --> GATE1["Check and share"]
    GATE1 --> SHARED["Shared for coordination"]
    SHARED --> GATE2["Review and authorize"]
    GATE2 --> PUB["Published for use"]
    PUB --> ARCH["Archived record"]
```

Remember: the CDE is the one place the project's information lives, and the
WIP -> Shared -> Published -> Archived states, with gates between them,
keep everyone working from trusted, versioned data.
