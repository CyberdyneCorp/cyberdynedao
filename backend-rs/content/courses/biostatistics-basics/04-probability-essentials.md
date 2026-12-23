
# Probability essentials

Probability is the engine of inference. A probability $P(A)\in[0,1]$ measures how
likely event $A$ is.

- **Complement**: $P(A^c) = 1 - P(A)$.
- **Addition**: $P(A\cup B) = P(A) + P(B) - P(A\cap B)$.
- **Conditional**: $P(A\mid B) = \dfrac{P(A\cap B)}{P(B)}$.
- **Independence**: $A,B$ independent $\iff P(A\cap B) = P(A)\,P(B)$.

**Bayes' theorem** updates beliefs with evidence and underlies diagnostic
testing: $P(D\mid +) = \dfrac{P(+\mid D)\,P(D)}{P(+)}$. With a rare disease, even
an accurate test gives many **false positives** — base rates matter.

```mermaid
flowchart LR
  P[Prior P D] --> B[Bayes rule]
  L[Likelihood P plus given D] --> B
  E[Evidence P plus] --> B
  B --> Post[Posterior P D given plus]
```

Sensitivity is $P(+\mid D)$ and specificity is $P(-\mid D^c)$; the **positive
predictive value** $P(D\mid +)$ also depends on prevalence, which is why
screening rare conditions is hard.

**Next:** named distributions for counts and rare events.
