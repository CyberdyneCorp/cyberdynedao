\
# Markov chains & steady state

A **Markov chain** is a process whose future depends on the present state only,
not the full history — the **Markov property**:

$$P\{X_{n+1} = j \mid X_n = i, \dots, X_0\} = P\{X_{n+1} = j \mid X_n = i\} = P_{ij}.$$

The one-step **transition matrix** $P = [P_{ij}]$ has nonnegative rows summing to
1. A two-state chain (think a channel that is *Good* or *Bad*):

```mermaid
stateDiagram-v2
  [*] --> Good
  Good --> Good: 0.8
  Good --> Bad: 0.2
  Bad --> Bad: 0.6
  Bad --> Good: 0.4
```

The state distribution evolves as $\boldsymbol\pi_{n+1} = \boldsymbol\pi_n P$.
For an irreducible, aperiodic chain it converges to a unique **stationary
distribution** $\boldsymbol\pi$ satisfying

$$\boldsymbol\pi = \boldsymbol\pi P, \qquad \sum_i \pi_i = 1.$$

For the chain above, balance gives $\pi_{\text{Good}} = 0.4/(0.2 + 0.4) = 2/3$
and $\pi_{\text{Bad}} = 1/3$: in the long run the channel is Good two-thirds of
the time, regardless of where it started. The convergence of the Good-state
probability from two different starts:

```plot
{"title": "Markov chain converges to steady state π_Good = 2/3", "xLabel": "step n", "yLabel": "P(Good at step n)", "xRange": [0, 12], "yRange": [0, 1.1], "functions": [{"expr": "0.6667 + 0.3333*(0.4)^x", "label": "start in Good", "color": "#2563eb"}, {"expr": "0.6667 - 0.6667*(0.4)^x", "label": "start in Bad", "color": "#dc2626"}, {"expr": "0.6667", "label": "steady state 2/3", "color": "#16a34a"}]}
```

**Next:** the physical noise that real circuits inject.
