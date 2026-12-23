# From target to clinic: the drug development pipeline

Bringing a new medicine to patients typically takes **10–15 years** and costs
well over a billion dollars, because attrition is brutal: of compounds entering
human trials, only about **1 in 10** is approved. The pipeline is a funnel.

It begins with **basic research and target identification** (finding a protein
or pathway whose modulation should treat disease), then **drug discovery**
(finding molecules that hit the target), **preclinical** studies (lab and animal
safety and efficacy), three **clinical phases** in humans, **regulatory review**,
and finally **post-marketing** surveillance once the drug is on the market.

```mermaid
flowchart LR
  A[Target identification] --> B[Discovery / hit-to-lead]
  B --> C[Preclinical]
  C --> D[Phase I]
  D --> E[Phase II]
  E --> F[Phase III]
  F --> G[Regulatory review]
  G --> H[Approval and Phase IV]
```

Each stage answers a sharper question: *Is the target valid? Does a molecule
engage it? Is it safe enough to give a human? Does it work? Does it work better
than what exists?* Most projects die early, which is by design — failing cheaply
and early is the economic engine of the whole enterprise.

**Next:** what a drug target actually is.
