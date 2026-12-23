# Responsible AI in engineering

Everything in this course puts AI close to decisions that affect public
safety. That raises the stakes: a wrong prediction here is not a bad movie
recommendation, it can be a collapsed structure. Using AI responsibly in
engineering is itself an engineering discipline.

The core risks to manage:

- **Hallucination and overconfidence.** Generative and large-language
  models can produce fluent, confident output that is simply wrong - an
  invented code clause, a mis-stated formula. A confident answer is not a
  correct one.
- **Automation bias.** People tend to trust a computer's output and stop
  checking. The more capable the tool, the stronger the pull - and the
  more important deliberate verification becomes.
- **Opacity.** Many models are hard to interrogate ("black box"). For a
  safety decision you need to be able to explain *why*.
- **Bias and distribution shift.** A model reflects its training data and
  may be wrong on novel or under-represented cases.

The response is a **human-in-the-loop** discipline: AI assists, a
qualified engineer verifies and remains **accountable**.

```mermaid
graph LR
    AI["AI output prediction or design"] --> VERIFY["Engineer verifies"]
    VERIFY --> CHECK["Check against physics and code"]
    CHECK --> TRACE["Trace data and assumptions"]
    TRACE --> DECIDE["Engineer decides and signs"]
    DECIDE --> ACCOUNT["Named accountability"]
    VERIFY -->|"cannot verify"| REJECT["Reject or escalate"]
```

A practical verification checklist before acting on any AI output:

```text
[ ] Source: what data and model produced this, and is it in range?
[ ] Physics: does the result obey equilibrium, units, and load paths?
[ ] Code: does it satisfy the governing standard (NBR, ACI, Eurocode)?
[ ] Uncertainty: what is the error or confidence, and the failure mode?
[ ] Independent check: does a second method or engineer agree?
[ ] Accountability: who is the named responsible engineer signing off?

If any box cannot be honestly ticked, do not act on the output.
```

Two principles to carry out of this course:

- **The tool assists; the engineer is accountable.** AI does not hold a
  professional licence and cannot be responsible for a failure. The named
  engineer of record remains accountable, exactly as before.
- **Verify, then trust - never the reverse.** Use AI to work faster and
  see more, but keep physics, codes, and independent checks as the final
  authority. Treat AI output as a well-informed draft, not a verdict.

Remember: the point of AI in civil engineering is better information,
faster - never abdicated judgement. The engineer's signature still means
"I have verified this and I am responsible."
