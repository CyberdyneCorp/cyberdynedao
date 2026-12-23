
# The chromosome theory and sex linkage

The **chromosome theory of inheritance** (Sutton and Boveri, confirmed by
Morgan) states that genes reside on chromosomes, whose behaviour in meiosis
exactly parallels Mendel's laws. Morgan's work on *Drosophila* white-eyed flies
gave the decisive proof through **sex linkage**.

In humans the **sex chromosomes** are X and Y: XX females, XY males. The X
carries many genes; the Y carries few (notably *SRY*, the male-determining
switch). A gene on the X is **X-linked**.

```mermaid
flowchart TB
  CROSS["Carrier mother X^H X^h  x  healthy father X^H Y"] --> D["Daughters: 1/2 carriers, 0 affected"]
  CROSS --> S["Sons: 1/2 affected (X^h Y), 1/2 healthy"]
```

Because males are **hemizygous** (one X), a recessive X-linked allele such as
those for **haemophilia** or red-green **colour blindness** is expressed in any
male who inherits it, making these conditions far more common in males. The
expected affected fraction among sons of a carrier mother is $1/2$, independent
of the father.

For an X-linked recessive at allele frequency $q$, the affected fraction is $q$
in males but only $q^2$ in females, so the male-to-female ratio of affected
individuals is $1/q$ — large for rare alleles:

```plot
{"title": "Male:female ratio of X-linked recessive cases", "xLabel": "allele frequency q (x100, relative)", "yLabel": "ratio affected males:females", "xRange": [0.2, 10], "yRange": [0, 10], "grid": true, "functions": [{"expr": "10/x", "label": "ratio ~ 1/q", "color": "#dc2626"}]}
```

**Next:** test your grasp of the fundamentals.
