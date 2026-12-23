# Adaptive noise cancellation

The classic Widrow application. We want a clean signal $s[n]$ but only ever
measure it **corrupted by noise** $v_0[n]$. The trick: get a second sensor near
the noise source that picks up a *correlated* version $v_1[n]$ of the noise but
(ideally) none of the signal.

- **Primary input** $d[n] = s[n] + v_0[n]$ — signal plus noise.
- **Reference input** $x[n] = v_1[n]$ — noise only, correlated with $v_0$.

The adaptive filter learns the transfer path from $v_1$ to $v_0$, so its output
$y[n]\approx v_0[n]$. The **error** $e[n]=d[n]-y[n]\approx s[n]$ is the cleaned
signal — and, beautifully, the error *is* the output we keep:

```mermaid
flowchart LR
    S["signal source s[n]"] --> PRIM(("Σ +"))
    N["noise source"] --> V0["noise path → v0[n]"]
    V0 --> PRIM
    PRIM --> D["primary d[n] = s[n] + v0[n]"]
    N --> V1["reference sensor → v1[n]"]
    V1 --> W["adaptive filter w[n]"]
    W --> Y["y[n] ≈ v0[n]"]
    D --> SUB(("Σ −"))
    Y --> SUB
    SUB --> E["e[n] ≈ s[n]  (clean output)"]
    E -. "error drives adaptation" .-> W
```

**Why minimising $e^2$ cleans the signal.** Since $s$ is uncorrelated with the
noise, the filter cannot reduce $\mathbb{E}\{e^2\}$ by touching $s$; the only way
down is to cancel $v_0$ using $v_1$. At the optimum the residual noise is driven to
its floor and the signal passes through untouched.

**Real uses:** noise-cancelling headsets (reference = external mic), fetal-ECG
recovery (reference = maternal-ECG lead), 50/60 Hz hum removal (reference = a tap
off the mains), and cancelling engine noise in a cockpit.

**Pitfalls:** if the reference also contains *signal* leakage, the filter cancels
part of the signal too (signal distortion); and the reference must genuinely be
correlated with the noise — an uncorrelated reference does nothing.

**Next:** the same idea against acoustic echo.
