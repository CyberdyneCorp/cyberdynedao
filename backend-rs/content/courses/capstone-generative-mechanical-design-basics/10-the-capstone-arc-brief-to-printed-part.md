
# The capstone arc: brief to printed part

This track follows one part — a lightweight bracket — through the complete
modern design loop. Each stage feeds the next, and you iterate when validation
fails.

```mermaid
flowchart TB
  S1["1. Frame: requirements + load cases"] --> S2["2. Topology optimization"]
  S2 --> S3["3. Generative refinement + smoothing"]
  S3 --> S4["4. FEA validation"]
  S4 -->|fail| S2
  S4 -->|pass| S5["5. Design for additive manufacturing"]
  S5 --> S6["6. Print + post-process"]
  S6 --> S7["7. Verify against requirements"]
```

The **Basics** course (this one) builds intuition. **Intermediate** adds the
quantitative core: the SIMP method, compliance minimisation, mesh convergence and
the FEA you use to check a candidate. **Advanced** reaches the state of the art:
multi-load-case and stress-constrained optimization, AI surrogate models and
generative neural methods, lattice infill and a printable, verified part.

A key mindset: optimization gives a **candidate**, not a finished part. FEA
validation and manufacturability constraints almost always send you back to
adjust the problem statement — tightening a keep-out, adding a load case, or
relaxing a mass target. That loop is the real engineering.

**Next:** check your understanding of the fundamentals.
