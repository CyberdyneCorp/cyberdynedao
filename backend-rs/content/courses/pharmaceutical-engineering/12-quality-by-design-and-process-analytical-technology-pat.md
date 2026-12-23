# Quality by Design and process analytical technology (PAT)

Traditionally, quality was checked by testing finished batches and
rejecting failures. **Quality by Design (QbD)** - formalized in ICH Q8 -
flips this: you **design quality into the process** by understanding how
material and process variables affect the product, then control them.
Testing then confirms what the design already assures.

The QbD vocabulary:

- **Quality Target Product Profile (QTPP)** - what the product must be
  (dose, dissolution, stability) from the patient's view.
- **Critical Quality Attributes (CQAs)** - the properties that must stay
  in range to be safe and effective (e.g. assay, dissolution, impurities).
- **Critical Process Parameters (CPPs)** - the process knobs that affect
  CQAs (e.g. granulation water amount, compression force, drying time).
- **Design Space** - the multidimensional region of CPP settings proven to
  deliver acceptable CQAs. Moving within it is not considered a change.
- **Control Strategy** - how you keep the process in the design space.

```mermaid
graph LR
    QTPP["QTPP patient needs"] --> CQA["Critical quality attributes"]
    CQA --> CPP["Critical process parameters"]
    CPP --> DS["Design space"]
    DS --> CS["Control strategy"]
    CS --> RTR["Real time release option"]
```

**Process Analytical Technology (PAT)** is the toolkit that makes this
real: **measure quality attributes in line, in real time**, rather than
sending samples to a lab hours later. Common PAT sensors are spectroscopic
- **near-infrared (NIR)** and **Raman** - reading blend uniformity,
moisture, or crystal form continuously as the process runs. Feed those
readings to control and you can correct in real time, and ultimately do
**real time release testing (RTRT)** - releasing on in-process data
instead of waiting for end-product lab tests.

A worked design-space acceptance check:

```python
# Predict a critical quality attribute (tablet dissolution, percent at 30 min)
# from two critical process parameters, and test a design-space corner.
def dissolution(compression_kN, granule_water_pct):
    # Illustrative empirical model from designed experiments (DoE):
    return 95.0 - 1.8 * (compression_kN - 10.0) - 2.5 * (granule_water_pct - 30.0)

# CQA acceptance: dissolution must be at least 80 percent at 30 min.
proposed = dissolution(compression_kN=14.0, granule_water_pct=33.0)
print(round(proposed, 1))       # -> 80.3  (just inside the design space)
print(proposed >= 80.0)         # -> True  (acceptable)
```

Remember: QbD understands and controls *why* quality happens; PAT measures
it in line so you can steer the process and, ultimately, release on real
time data.
