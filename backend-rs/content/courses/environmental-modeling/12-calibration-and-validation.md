# Calibration and validation

A model has **parameters** you cannot measure directly - a reaeration rate,
a hydraulic conductivity field, a curve number. **Calibration** is the
process of adjusting those parameters so the model **reproduces observed
data**. **Validation** is the separate step of testing the calibrated model
against **different** data it never saw, to show it generalizes rather than
merely memorizes.

Never calibrate and validate on the same data. **Split** the record: use
one period (or set of gauges) to calibrate, hold back another to validate.
This is the environmental-modeling version of train/test separation.

Calibration is an **optimization**: minimize an objective function that
measures the gap between modeled and observed values. Common goodness-of-fit
metrics:

```text
RMSE  = sqrt( mean( (obs - sim)^2 ) )         lower is better

Nash-Sutcliffe efficiency (NSE), standard in hydrology:
  NSE = 1 - sum((obs - sim)^2) / sum((obs - mean_obs)^2)
        NSE = 1 : perfect
        NSE = 0 : no better than predicting the mean
        NSE < 0 : worse than the mean

PBIAS = 100 * sum(obs - sim) / sum(obs)       percent bias, near 0 is best
```

You can tune by hand (change a parameter, re-run, compare) or use
**automated calibration** (PEST is the standard tool for MODFLOW and many
others), which runs the model hundreds of times and adjusts parameters to
minimize the objective. Guard against **overfitting** - a model that matches
one dataset perfectly but has physically absurd parameters will fail on new
conditions. Keep parameters within plausible physical ranges.

```mermaid
graph TD
    DATA["Observed data"] --> SPLIT["Split record"]
    SPLIT --> CAL["Calibration set"]
    SPLIT --> VAL["Validation set"]
    CAL --> TUNE["Adjust parameters minimize error"]
    TUNE --> MODEL["Calibrated model"]
    VAL --> CHECK["Validate on unseen data"]
    MODEL --> CHECK
    CHECK --> GOOD["Report NSE RMSE PBIAS"]
```

Remember: calibrate to fit, validate on held-out data to prove it
generalizes, and judge fit with metrics like NSE, RMSE and PBIAS - not by
eye alone.
