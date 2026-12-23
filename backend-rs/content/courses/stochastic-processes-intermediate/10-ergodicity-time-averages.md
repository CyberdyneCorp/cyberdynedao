\
# Ergodicity & time averages

In practice you rarely have an ensemble of many recordings — you have **one long
sample path**. **Ergodicity** is the property that lets you replace ensemble
averages with **time averages** over that single realization.

The time average of a sample path $x(t)$ is

$$\langle x(t)\rangle = \lim_{T\to\infty} \frac{1}{2T}\int_{-T}^{T} x(t)\,dt.$$

A WSS process is **ergodic in the mean** if this time average equals the ensemble
mean $\mu_X$ for (almost) every realization:

$$\langle x(t)\rangle = E[X(t)] = \mu_X.$$

Similarly **ergodic in autocorrelation** if the time-lagged product average
recovers $R_X(\tau)$. Practically this needs the process to *mix* — distant
samples must decorrelate, i.e. $C_X(\tau) \to 0$ as $\tau \to \infty$.

```mermaid
flowchart LR
  A["One sample path x(t)"] --> B["Time average over t"]
  C["Ensemble of paths"] --> D["Ensemble average over ω"]
  B -->|"ergodic ⇒ equal"| E["μ_X, R_X(τ)"]
  D --> E
```

Ergodicity is the **bridge from theory to measurement**: it is why estimating a
spectrum from a single oscilloscope trace is legitimate. A non-ergodic
counterexample: a process with a random-but-fixed DC offset per realization —
each path's time average reports its own offset, never the ensemble mean.

**Next course:** the Advanced track applies all of this to Poisson noise, Markov
chains, physical noise, matched filters and Wiener filtering.
