# Floods and extreme events (return period, frequency)

Design is about **rare** events, so hydrologists work in the language of
**probability**. The **return period (T)**, or recurrence interval, is
the average time between events of a given size. It is the inverse of the
annual **exceedance probability (p)**:

```text
Return period and probability:
  T = 1 / p            p = 1 / T

A "100-year flood" has p = 1/100 = 0.01: a 1 percent chance of being
equaled or exceeded IN ANY GIVEN YEAR. It is NOT "once every 100 years"
on a schedule - two can occur in consecutive years.

Risk over a design life of n years (probability of at least one exceedance):
  R = 1 - (1 - p)^n

Example: a culvert with a 50-year design life, sized for the T = 100-year
flood (p = 0.01):
  R = 1 - (1 - 0.01)^50 = 1 - (0.99)^50 = 1 - 0.605 = 0.395
So there is about a 40 percent chance the 100-year flood is exceeded at
least once during the culvert's life. Rarity is not safety.
```

To find the flood magnitude for a return period, we do **flood frequency
analysis**: fit a probability distribution to the annual maximum
discharges on record, then read off the value at the target probability.
Common distributions are **Gumbel (EV1)**, **Log-Pearson Type III** (the
US federal standard for floods), and the **GEV**.

```text
Gumbel (EV1) frequency factor method:
  x_T = xbar + K_T * s

  xbar = mean of annual peak flows
  s    = standard deviation of annual peak flows
  K_T  = frequency factor for return period T

Example: annual peaks have xbar = 120 m3/s, s = 35 m3/s.
For T = 100 yr, the Gumbel frequency factor is about K_T = 3.14:
  x_100 = 120 + 3.14 * 35 = 120 + 110 = 230 m3/s
That 230 m3/s is the 100-year design flood for this station.
```

```mermaid
graph TD
    RECORD["Annual peak flow record"] --> FIT["Fit a distribution"]
    FIT --> GUMBEL["Gumbel or Log Pearson III"]
    GUMBEL --> TARGET["Choose return period T"]
    TARGET --> QT["Design flood magnitude"]
    QT --> LIFE["Combine with design life"]
    LIFE --> RISK["Total risk over the life"]
```

A caution: frequency analysis assumes the record is **stationary** -
that the statistics do not change over time. Land-use change and climate
change violate that assumption, which is the bridge to the final lesson.

Remember: return period is an annual probability, not a calendar. Fit the
record, read the magnitude at your target T, and always convert to the
real question - the risk over the structure's whole life.
