# Writing precise specs & RFCs

A specification (spec) or RFC ([[keep]]Request for Comments[[/keep]]) must be
**unambiguous**: every reader should understand the same thing. Precision in
English comes from a few specific words and habits.

**Requirement keywords** carry exact meaning (from RFC 2119) — use them
deliberately:

| Keyword | Meaning |
|---|---|
| [[keep]]MUST[[/keep]] | an absolute requirement |
| [[keep]]MUST NOT[[/keep]] | an absolute prohibition |
| [[keep]]SHOULD[[/keep]] | recommended, but exceptions are allowed |
| [[keep]]MAY[[/keep]] | optional, truly the author's choice |

Examples:

- [[keep]]"The API MUST reject requests without a valid token."[[/keep]]
- [[keep]]"Clients SHOULD retry on a 503 response."[[/keep]]
- [[keep]]"The response MAY include a cache header."[[/keep]]

**Avoid vague words.** Replace fuzzy terms with measurable ones:

| Vague (avoid) | Precise (use) |
|---|---|
| [[keep]]"fast"[[/keep]] | [[keep]]"under 200 ms at p99"[[/keep]] |
| [[keep]]"a lot of users"[[/keep]] | [[keep]]"up to 10,000 concurrent users"[[/keep]] |
| [[keep]]"soon"[[/keep]] | [[keep]]"within 24 hours"[[/keep]] |
| [[keep]]"it should be secure"[[/keep]] | [[keep]]"all traffic MUST use TLS 1.2 or higher"[[/keep]] |

**Define your terms** so words are not open to interpretation:
[[keep]]"In this document, 'request' means a single HTTP call to the public
API."[[/keep]]

A typical RFC structure: **Summary**, **Motivation** (why), **Detailed design**
(how, with MUST/SHOULD requirements), **Alternatives considered**, and **Open
questions**. Opener phrases:

- [[keep]]"This document proposes..."[[/keep]]
- [[keep]]"The motivation for this change is..."[[/keep]]
- [[keep]]"This is out of scope for this RFC."[[/keep]]

Write so that a reader cannot misunderstand you, not merely so they *can*
understand you. Precise English prevents expensive mistakes.
