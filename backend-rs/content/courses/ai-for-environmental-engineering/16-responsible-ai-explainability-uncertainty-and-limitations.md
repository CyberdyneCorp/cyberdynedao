# Responsible AI: explainability, uncertainty and limitations

Environmental decisions affect public health, ecosystems and legal
compliance. A model that issues an air-quality advisory, sizes a flood
defence, or certifies effluent quality carries real consequences, so it
must be **trustworthy, not just accurate**. Responsible AI is the
engineering discipline that makes it so, and it rests on three ideas.

**Explainability.** A black box that says "trust me" is unacceptable when a
regulator or a citizen asks *why*. Techniques like **feature importance**
and **SHAP** values open the box - showing that a flood prediction was
driven mostly by upstream rainfall and soil saturation, which an engineer
can sanity-check against physics. If the model relied on something absurd,
you catch it before it does harm.

**Uncertainty.** Every prediction has error, and reporting it honestly is
non-negotiable. "PM2.5 will be 80 plus or minus 15 micrograms per cubic
metre" is an engineering statement; "PM2.5 will be 80" pretends to a
precision that does not exist. Prediction intervals let a decision-maker
weigh risk. A model must also flag when an input is **outside its training
range** (extrapolation) - a flood model never trained on a record storm
should say "I do not know", not guess confidently.

**Limitations and bias.** Models inherit the flaws of their data. A sensor
network sparse in poorer neighbourhoods yields a model blind to their air
quality - an **environmental-justice** failure. Correlation is not
causation: a model may exploit a spurious link that breaks when conditions
shift. And a model trained on the past can fail under **climate change**,
where the future is deliberately unlike the training data.

```text
Responsible reporting of an environmental forecast:

    point estimate      80 ug/m3        (the prediction)
    uncertainty         +/- 15 ug/m3    (how sure)
    top drivers         rainfall, wind  (why - from SHAP)
    in training range?  yes / NO         (can we trust it here)
    known limits        sparse rural data, no wildfire cases
```

The governing principle is **human-in-the-loop**. AI is a decision-support
tool, not the decision-maker. It surfaces patterns, forecasts and alerts;
a qualified engineer, accountable and equipped with explanation and
uncertainty, makes the call - especially for anything safety- or
compliance-critical. Frameworks like **ISO 14001** environmental management
still frame the responsibility; the AI serves it.

```mermaid
graph TD
    MODEL["Model prediction"] --> EXPLAIN["Explain the drivers"]
    MODEL --> UNCERT["Report uncertainty"]
    MODEL --> LIMITS["State limits and bias"]
    EXPLAIN --> HUMAN["Human in the loop"]
    UNCERT --> HUMAN
    LIMITS --> HUMAN
    HUMAN --> DECISION["Accountable decision"]
```

Remember: accuracy is not enough. Explain the why, report the uncertainty,
be honest about limits, and keep an accountable human making the call.
