# Compression members and buckling

Turn the force around and everything changes. A **compression member** (a
column, a strut) can fail long before its material yields, by **buckling**
- suddenly bowing sideways. Buckling is a **stability** failure, and it is
what makes compression design fundamentally different from tension.

The theoretical elastic buckling load of a pin-ended column is the
**Euler load**:

`N_cr = pi^2 * E * I / L^2`

Read what it tells you: capacity depends on **stiffness** (E*I) and the
**square** of the length. Double the length, quarter the capacity. And it
uses I - so a column buckles about its **weakest axis** (smallest I).

End conditions change the effective length through a factor K, giving an
**effective length** `L_cr = K * L`:

- Pinned-pinned: K = 1.0
- Fixed-fixed: K = 0.5
- Fixed-pinned: K = 0.7
- Fixed-free (cantilever column): K = 2.0

The governing parameter is **slenderness** `lambda = L_cr / r`, where
`r = sqrt(I / A)` is the radius of gyration. High slenderness means
buckling governs (elastic, Euler); low slenderness means the material
yields first (squashing). Real columns lie in between, so codes use
**buckling curves** that blend the two and account for imperfections and
residual stresses - the design strength is the squash load N_pl reduced
by a factor **chi** (chi <= 1) that depends on slenderness:

`N_b,Rd = chi * A * f_y / gamma_M1`

```mermaid
graph TD
    N["Axial compression"] --> SLEN["Slenderness lambda equals Lcr over r"]
    SLEN --> LOW["Low slenderness"]
    SLEN --> HIGH["High slenderness"]
    LOW --> YIELD["Squashing material yields"]
    HIGH --> EULER["Euler buckling stability"]
    YIELD --> CHI["Buckling curve reduction chi"]
    EULER --> CHI
    CHI --> NB["Design resistance N_b,Rd"]
```

Worked example - Euler load and slenderness of a column:

```text
Column: IPE 200, pinned both ends, length L = 4.0 m, grade S275.
Section properties (weak axis governs buckling):
    A     = 2850 mm^2
    I_z   = 1.42e6 mm^4   (minor axis - the weak one)
    f_y   = 275 MPa,  E = 200 000 MPa

Effective length (pinned-pinned, K = 1.0):
    L_cr = 1.0 * 4000 = 4000 mm

Euler (elastic critical) buckling load:
    N_cr = pi^2 * E * I_z / L_cr^2
         = 9.87 * 200000 * 1.42e6 / 4000^2
         = 175 200 N approx 175 kN

Compare with the squash (yield) load:
    N_pl = A * f_y = 2850 * 275 = 783 750 N approx 784 kN

N_cr (175 kN) << N_pl (784 kN): this slender column is buckling-governed.
Its usable design load N_b,Rd = chi * N_pl is far below 784 kN, driven by
the low Euler load - increase I (a stockier section) or reduce L_cr.
```

Remember: compression capacity is a contest between yielding and
buckling. Slenderness (L_cr / r about the weak axis) decides which wins,
and the buckling reduction chi turns the squash load into the real
design strength.
