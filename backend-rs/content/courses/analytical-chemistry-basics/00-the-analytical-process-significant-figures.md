
# The analytical process & significant figures

Analytical chemistry answers two questions about a sample: **what is in it**
(qualitative) and **how much** (quantitative). A real analysis is a pipeline,
not a single measurement — sampling, sample preparation, the actual measurement,
and finally turning a signal into a concentration with calibration and
statistics.

```mermaid
flowchart LR
  A["Define problem"] --> B["Sampling"]
  B --> C["Sample prep / dissolution"]
  C --> D["Measurement (signal)"]
  D --> E["Calibration & statistics"]
  E --> F["Result + uncertainty"]
```

Every measured value carries **significant figures** that encode its precision.
The digits you are sure of, plus the first uncertain one, are significant: a
balance reading of $1.2340\,\text{g}$ has five. Rules of thumb: leading zeros are
never significant ($0.0042$ has two), trailing zeros after a decimal point are
($4.20$ has three). In addition/subtraction keep the fewest decimal places; in
multiplication/division keep the fewest significant figures.

A result is only as trustworthy as its weakest step — over-reporting digits a
method cannot support is a classic beginner error. Treat the figures you write
as a claim about how well you actually know the number.

**Next:** separating random scatter from systematic bias.
