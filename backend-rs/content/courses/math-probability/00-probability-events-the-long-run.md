# Probability, events & the long run

**Probability** measures how likely an event is, on a scale from 0 (impossible)
to 1 (certain). Formally we have a **sample space** of outcomes; an **event** is
a subset of it, and $P(\text{event}) = \dfrac{\text{favourable}}{\text{total}}$
when outcomes are equally likely.

Three rules cover most of it:

- **Complement:** $P(\text{not } A) = 1 - P(A)$.
- **Addition:** $P(A \text{ or } B) = P(A) + P(B) - P(A \text{ and } B)$.
- **Multiplication:** $P(A \text{ and } B) = P(A)\,P(B \mid A)$; if $A,B$ are
  **independent**, $P(A \text{ and } B) = P(A)\,P(B)$.

## Conditional probability

$P(B \mid A)$ is the probability of $B$ *given* $A$ happened. A probability tree
tracks it:

```mermaid
flowchart LR
  S(("start")) -->|"P(rain)=0.3"| R(("rain"))
  S -->|"P(dry)=0.7"| D(("dry"))
  R -->|"P(late|rain)=0.6"| RL["late"]
  D -->|"P(late|dry)=0.1"| DL["late"]
```

## Probability is the long-run frequency

Flip a fair coin many times and the fraction of heads settles toward $0.5$ — the
**Law of Large Numbers**. Press **Play** and watch the running estimate converge
(the wobble shrinks like $1/\sqrt{n}$):

```plot
{"title": "Law of large numbers: estimate → true probability", "xLabel": "number of trials", "yLabel": "estimated P(heads)", "xRange": [1, 200], "yRange": [0, 1], "animate": {"param": "t", "range": [1, 200], "label": "trials"}, "functions": [{"expr": "0.5 + 0.45*sin(0.7*x)/sqrt(x)", "label": "running estimate", "color": "#2563eb"}, {"expr": "0.5", "label": "true p = 0.5", "color": "#16a34a"}], "points": [{"xExpr": "t", "yExpr": "0.5 + 0.45*sin(0.7*t)/sqrt(t)", "color": "#dc2626", "size": 6, "trail": true}]}
```

That convergence is exactly why **Monte-Carlo simulation**, casinos and A/B
tests work: enough samples and the average is reliable.

**Next:** summarising a random quantity — expectation & variance.
