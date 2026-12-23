# SQuaRE & quality in use

**SQuaRE** (Systems and software Quality Requirements and Evaluation, the
ISO/IEC 25000 series) is the family of standards that *contains* the 25010 model.
Beyond the **product quality** view, SQuaRE defines **quality in use** — quality
seen from the **real context of the user**, i.e. the *outcomes* of using the
software, not the properties of the artifact.

The quality-in-use characteristics are:

- **Effectiveness** — the user **achieves their goals** (accurately and
  completely).
- **Productivity** — the user achieves those goals **with good use of time and
  resources**.
- **Safety** — using the system **reduces risks and harm** (to people, business,
  data, environment).
- **Satisfaction** — the user has a **positive experience**.

```mermaid
flowchart TB
  QU["Quality in use (SQuaRE)"] --> E["Effectiveness (goals achieved)"]
  QU --> P["Productivity (good use of time/resources)"]
  QU --> S["Safety (reduced risk/harm)"]
  QU --> T["Satisfaction (positive experience)"]
```

**Exam tip.** When asked what *quality in use* in SQuaRE includes, the answer is
**effectiveness, productivity, safety, and satisfaction**.

The distinction to keep straight: **product quality** describes the software
itself (is it reliable, maintainable, secure?); **quality in use** describes what
happens when a *specific user* pursues a *specific goal* in a *specific context*.
A product can score well on product quality yet score poorly in use if the
context is wrong — which is why SQuaRE measures both.
