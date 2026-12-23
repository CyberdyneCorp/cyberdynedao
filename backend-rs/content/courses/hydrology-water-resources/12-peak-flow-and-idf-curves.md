# Peak flow and IDF curves

Both design methods need a **design rainfall intensity**, and that comes
from an **Intensity-Duration-Frequency (IDF) curve**. An IDF curve
summarizes a location's rainfall statistics into one chart: for a chosen
**return period** (frequency) it gives the rainfall **intensity** as a
function of storm **duration**. Two facts drive its shape:

- **Shorter storms are more intense.** A 10-minute cloudburst delivers a
  higher mm/hr than a 6-hour soak, so intensity falls as duration rises.
- **Rarer storms are more intense.** The 100-year curve sits above the
  10-year curve for every duration.

A common analytic form fits the curves so software can read them:

```text
IDF equation (one common form):
  i = a / (t + b)^c

  i = intensity (mm/hr)
  t = duration (min)
  a, b, c = fitted constants for a site AND a return period

Example: for the 25-year event, a = 3200, b = 12, c = 0.78.
A catchment has time of concentration tc = 30 min, so use t = 30:
  i = 3200 / (30 + 12)^0.78
    = 3200 / (42)^0.78
    = 3200 / 19.6
    =  163 mm/hr

Feed this into the rational method for the 25-year peak flow.
```

The workflow ties the whole course together: pick a return period from
the risk you will accept, find the time of concentration of your basin,
read the intensity off the IDF curve at that duration, and compute the
peak flow.

```mermaid
graph LR
    RISK["Choose return period"] --> IDF["IDF curve for that frequency"]
    TC["Time of concentration"] --> IDF
    IDF --> INT["Design intensity i"]
    INT --> METHOD["Rational or SCS method"]
    METHOD --> QPEAK["Design peak discharge"]
    QPEAK --> STRUCT["Size culvert or channel"]
```

Why the duration equals tc: intensity is highest for short storms, but a
storm shorter than tc never wets the whole basin at once, so it cannot
produce the maximum peak. The storm that peaks the flow is the one whose
duration just equals the time of concentration - the standard rational
method assumption.

Remember: the IDF curve is the bridge from a location's rainfall record
to a design number. Return period sets which curve; time of concentration
sets where on it you read.
