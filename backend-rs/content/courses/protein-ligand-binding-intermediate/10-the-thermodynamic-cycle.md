
# The thermodynamic cycle

Free energy is a **state function**: its change depends only on the end states,
not the path taken. This lets us replace a hard physical process (a ligand
leaving solvent and entering the pocket) with a convenient, possibly
*unphysical*, computational path that has the same endpoints.

The canonical **relative binding free-energy** cycle compares two ligands, A and
B, binding the same protein:

```mermaid
flowchart LR
  AB["A bound  --ΔG_bind(A)-->  A free"]
  L1["ΔΔG = ΔG_bind(B) − ΔG_bind(A)"]
  C1["A bound  --ΔG_mut,complex-->  B bound"]
  C2["A free   --ΔG_mut,solv-->     B free"]
  C1 --> R["ΔΔG = ΔG_mut,complex − ΔG_mut,solv"]
  C2 --> R
```

Because the cycle closes, the experimentally relevant difference equals the
difference of two *alchemical* "mutations" of A into B — one in the complex, one
in solvent. Each leg is computed by gradually transforming A into B and
integrating the free-energy change, which is far easier than the absolute
binding event.

This single idea — close the loop, compute the easy legs — underlies FEP,
thermodynamic integration and all the rigorous methods in the Advanced course.

**Next:** check what you have learned.
