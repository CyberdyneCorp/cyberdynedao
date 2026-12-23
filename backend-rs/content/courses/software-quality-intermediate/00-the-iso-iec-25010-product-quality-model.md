# The ISO/IEC 25010 product quality model

Talking about quality vaguely doesn't scale — you need a shared vocabulary.
**ISO/IEC 25010** defines a **product quality model**: eight top-level
characteristics that any software can be evaluated against, each broken into
sub-characteristics.

The eight characteristics:

- **Functional suitability** — does it do what's needed, correctly and
  completely?
- **Performance efficiency** — time behaviour and resource use.
- **Compatibility** — coexists and interoperates with other systems.
- **Usability** — easy to learn, operate, and free of user error.
- **Reliability** — maturity, availability, fault tolerance, recoverability.
- **Security** — confidentiality, integrity, authenticity.
- **Maintainability** — modularity, reusability, analysability, modifiability,
  testability.
- **Portability** — adaptability, installability, replaceability.

```mermaid
mindmap
  root(("ISO/IEC 25010 product quality"))
    "Functional suitability"
    "Performance efficiency"
    Compatibility
    Usability
    Reliability
    Security
    Maintainability
    Portability
```

This model is the *product* view — qualities of the software artifact itself.
It pairs with a separate **quality-in-use** view (next lesson), which looks at
the *outcomes* real users get. Note how the attributes you met in the Basics
course (reliability, maintainability) reappear here as first-class
characteristics — 25010 organises them into one coherent, measurable map you can
use as a **checklist** when defining and assessing quality.
