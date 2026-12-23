
# The monohybrid and dihybrid cross

The **Punnett square** turns Mendel's laws into predictions. Cross two
heterozygotes, $Aa \times Aa$. Each parent gives $A$ or $a$ with probability
$1/2$, so offspring are $1\,AA : 2\,Aa : 1\,aa$ — the classic **3:1** phenotypic
ratio when $A$ is dominant.

|        | A (1/2) | a (1/2) |
|--------|---------|---------|
| A (1/2)| AA      | Aa      |
| a (1/2)| Aa      | aa      |

A **dihybrid cross** $AaBb \times AaBb$, with independent assortment, multiplies
two 3:1 ratios to give the famous **9:3:3:1** phenotypic ratio among 16
genotype combinations.

```mermaid
flowchart LR
  CROSS["AaBb x AaBb"] --> R1["9 A_B_ (both dominant)"]
  CROSS --> R2["3 A_bb"]
  CROSS --> R3["3 aaB_"]
  CROSS --> R4["1 aabb"]
```

A **test cross** to a homozygous recessive ($A? \times aa$) reveals an unknown
genotype: all-dominant offspring imply $AA$, a 1:1 split implies $Aa$. Because
each offspring is an independent trial, observed ratios converge on the expected
only with large samples — sampling error shrinks roughly as $1/\sqrt{N}$:

```plot
{"title": "Sampling error of an observed ratio vs family size", "xLabel": "offspring N (relative)", "yLabel": "error in estimated ratio", "xRange": [1, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1/sqrt(x)", "label": "error ~ 1/sqrt(N)", "color": "#2563eb"}]}
```

**Next:** when inheritance is not simply dominant or recessive.
