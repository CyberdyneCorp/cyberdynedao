# Introduction to adaptive filtering

An **adaptive filter** adjusts its own weights, sample by sample, to minimise an
error — *without anyone supplying the statistics in advance*. It is the union of a
filter and a feedback loop.

**Why adapt at all?**

- **Unknown statistics.** We rarely know $\mathbf{R}$ and $\mathbf{p}$ ahead of
  time. The filter estimates them implicitly from the data.
- **Non-stationarity.** Channels, rooms and interference *change*. A fixed
  optimal filter goes stale; an adaptive one **tracks** the moving optimum.
- **Simplicity.** No matrix inversion, no offline training pass — just an update
  rule running in real time on a DSP or microcontroller.

**The canonical loop.** Every adaptive filter wires up the same four blocks: take
an input $\mathbf{x}[n]$, filter it to get $y[n]$, compare to the desired $d[n]$
to form the error $e[n]=d[n]-y[n]$, and feed $e[n]$ back to nudge the weights:

```mermaid
flowchart LR
    X["input x[n]"] --> F["adaptive FIR filter w[n]"]
    F --> Y["output y[n]"]
    D["desired d[n]"] --> SUM(("Σ −"))
    Y --> SUM
    SUM --> E["error e[n]"]
    E --> ADAPT["adaptation rule: update w[n] from x[n], e[n]"]
    ADAPT -. "adjust weights" .-> F
```

The genius is in choosing $d[n]$. There is no labelled "truth" lying around — yet
in each application we can *construct* a desired signal from the wiring of the
problem (a reference microphone, a known training symbol, a delayed copy of the
input). Pick $d[n]$ well and the same loop solves wildly different problems.

**Two regimes.** A filter is in **acquisition** while it converges from scratch,
then in **tracking** as it follows slow changes. Step size trades the two:
big $\mu$ acquires and tracks fast but leaves more residual error
(**misadjustment**); small $\mu$ is precise but sluggish.

**Next:** the map of where this loop gets used.
