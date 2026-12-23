# Statically indeterminate structures - the force method

Most real structures - continuous beams over many supports, rigid frames,
fixed arches - are **statically indeterminate**: they have **more unknown
reactions or member forces than equilibrium equations**. The extra unknowns
are called **redundants**, and their number is the **degree of static
indeterminacy**. Equilibrium alone is not enough; you also need
**compatibility** (deflections must fit together) and the **material law**
(EI relating force to deformation).

The **force method** (also called the flexibility or method of consistent
deformations) is the classical hand approach:

1. **Choose redundants** - remove enough restraints to leave a stable,
   *determinate* **primary structure** (e.g. remove the middle support of a
   two-span beam, or cut a redundant member).
2. **Solve the primary structure** under the real loads and find the
   displacement at each released point - the **compatibility gap** (delta_0).
3. **Apply each redundant as a unit force** on the primary structure and
   find the displacement it causes - the **flexibility coefficient**
   (delta_11, etc.), computed by virtual work from the previous lesson.
4. **Enforce compatibility** - the real structure has *no* gap at a support,
   so superpose until the total displacement there is zero, and solve for
   the redundant.

```mermaid
graph TD
    INDET["Indeterminate structure"] --> REDUN["Choose redundants"]
    REDUN --> PRIM["Release to a determinate primary structure"]
    PRIM --> D0["Displacement from real loads delta 0"]
    PRIM --> D1["Displacement from unit redundant delta 11"]
    D0 --> COMPAT["Compatibility, total displacement equals zero"]
    D1 --> COMPAT
    COMPAT --> SOLVE["Solve for the redundant force"]
    SOLVE --> FINAL["Superpose for final forces"]
```

The compatibility equation for a single redundant X is a one-liner:

```text
   delta_0  +  X * delta_11  =  0        ->      X = - delta_0 / delta_11

   delta_0   = deflection at the release under the real load
   delta_11  = deflection at the release due to a unit value of X
```

**Worked example - propped cantilever.** A beam of length L is fixed at A
and propped on a roller at B, carrying a uniform load w. It is indeterminate
to the **first degree**. Choose the prop reaction R at B as the redundant;
the primary structure is a cantilever fixed at A, free at B.

```text
Primary cantilever, tip deflection under the UDL (downward):
        delta_0  = w*L^4 / (8*EI)

Tip deflection from a unit upward force at B:
        delta_11 = L^3 / (3*EI)

Compatibility at B (real roller allows no deflection):
        delta_0 = R * delta_11
        w*L^4/(8*EI) = R * L^3/(3*EI)
        R = (w*L^4/8) * (3 / L^3) = 3*w*L/8

So the prop carries  R = 3wL/8  (up).
Equilibrium then gives the fixed-end reaction  = wL - 3wL/8 = 5wL/8,
and the fixed-end moment  M_A = w*L^2/8  - well-known results, recovered.
```

The force method is beautifully intuitive for one or two redundants, but it
grows awkward when there are many (you must pick releases and invert a
flexibility matrix by hand). That practical limit is exactly why the next
lesson's **displacement/stiffness** method won - it automates.
