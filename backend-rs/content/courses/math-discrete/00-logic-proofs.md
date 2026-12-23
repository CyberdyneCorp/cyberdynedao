# Logic & proofs

Computer science runs on **propositional logic** — statements that are true (1)
or false (0), combined with **AND** ($\wedge$), **OR** ($\vee$), **NOT**
($\neg$), and **implication** ($\Rightarrow$). These are the `&&`, `||`, `!` of
code and the gates of hardware.

| P | Q | P ∧ Q | P ∨ Q | P ⇒ Q |
|---|---|-------|-------|-------|
| 0 | 0 | 0 | 0 | 1 |
| 0 | 1 | 0 | 1 | 1 |
| 1 | 0 | 0 | 1 | 0 |
| 1 | 1 | 1 | 1 | 1 |

Note $P \Rightarrow Q$ is only false when $P$ is true but $Q$ is false. Its
**contrapositive** $\neg Q \Rightarrow \neg P$ is logically equivalent — the
basis of proof by contrapositive.

## Quantifiers & proof techniques

- $\forall$ (for all), $\exists$ (there exists).
- **Direct**, **contrapositive**, **contradiction**, and **induction** (next
  lesson) are the standard ways to prove a claim — the same rigour that proves a
  program correct or an algorithm terminates.

## Logic shapes data: XOR isn't linearly separable

Not every boolean function is "simple". Plotting the four inputs of **XOR**, no
single straight line separates the 1s (blue) from the 0s (red) — the famous
limitation that a single perceptron can't learn XOR, motivating hidden layers:

```plot
{"title": "XOR is not linearly separable", "xLabel": "input A", "yLabel": "input B", "xRange": [-0.3, 1.3], "yRange": [-0.3, 1.3], "equal": true, "grid": true, "points": [{"x": 0, "y": 0, "label": "0", "color": "#dc2626", "size": 9}, {"x": 1, "y": 1, "label": "0", "color": "#dc2626", "size": 9}, {"x": 0, "y": 1, "label": "1", "color": "#2563eb", "size": 9}, {"x": 1, "y": 0, "label": "1", "color": "#2563eb", "size": 9}]}
```

**Next:** sets, relations & functions.
