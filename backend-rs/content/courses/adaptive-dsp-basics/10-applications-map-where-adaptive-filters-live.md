# Applications map: where adaptive filters live

The same loop, rewired four ways. The art is always: *what plays the role of the
desired signal $d[n]$?*

**1. System identification.** Drive an unknown system and the adaptive filter in
parallel with the same input; let the system's output be $d[n]$. The filter
**converges to a model** of the unknown system — the basis of echo-path modelling
and plant identification in control.

**2. Adaptive noise cancellation.** A primary mic hears *signal + noise*; a
reference mic hears a *correlated copy of the noise alone*. Use the noisy mix as
$d[n]$ and the reference as the input. The filter learns to predict the noise
component and subtracts it, leaving the signal — used in headsets, fetal-ECG
extraction and engine-cabin noise control.

**3. Echo cancellation.** In a phone or conference call, your speaker leaks into
your mic (acoustic echo) or hybrids reflect the line (line echo). Feed the
*outgoing* signal through an adaptive filter that models the echo path; subtract
its output from the mic. The far end stops hearing themselves.

**4. Channel equalization.** A communication channel smears symbols together
(**inter-symbol interference**). An adaptive **equalizer** at the receiver inverts
the channel; during a known **training** sequence the transmitted symbols are
$d[n]$, after which it switches to **decision-directed** mode and tracks drift.

A compact taxonomy by what supplies $d[n]$:

| Application | Input $\mathbf{x}[n]$ | Desired $d[n]$ | Filter learns |
|---|---|---|---|
| System ID | probe signal | unknown system's output | the system |
| Noise cancellation | reference noise | signal + noise | the noise path |
| Echo cancellation | outgoing signal | mic (echo + near speech) | the echo path |
| Equalization | received samples | training / decisions | the channel inverse |

All four are revisited in depth in the Intermediate course. They all reduce to:
**minimise $\mathbb{E}\{e^2[n]\}$ online.**

**Next:** check what you've learned, then on to the LMS algorithm.
