
# t-tests & ANOVA

To compare **means**, use the t-test family. The two-sample t-statistic is
$$t = \frac{\bar x_1 - \bar x_2}{\text{SE}_{\text{diff}}},$$
referred to a Student-t distribution with the appropriate degrees of freedom.
Variants: **one-sample** (vs a reference), **paired** (before/after on the same
subject, removing between-subject variation), and **Welch's** (unequal variances —
a safer default than the classic pooled test).

For **three or more groups**, repeated t-tests inflate the false-positive rate, so
use **ANOVA**, which partitions variance and computes
$$F = \frac{\text{between-group variance}}{\text{within-group variance}}.$$
A large $F$ says groups differ; **post-hoc** tests (Tukey's HSD) then locate
*which* pairs, with multiplicity controlled.

```mermaid
flowchart LR
  A[Compare means] --> B{How many groups?}
  B -->|Two| C[t-test]
  B -->|Three plus| D[ANOVA]
  C --> C1[paired or Welch]
  D --> E{F significant?}
  E -->|Yes| F[Tukey post-hoc]
```

Check assumptions — approximate Normality of residuals and (for classic ANOVA)
equal variances; otherwise use Welch ANOVA or non-parametric Kruskal–Wallis.

**Next:** categorical associations.
