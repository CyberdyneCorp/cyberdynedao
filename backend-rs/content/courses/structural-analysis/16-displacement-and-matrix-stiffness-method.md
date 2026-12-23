# Displacement and matrix stiffness method

The force method solves for forces; the **displacement method** flips the
unknowns to **displacements and rotations** of the joints. Its matrix form -
the **direct stiffness method** - is the algorithm inside every structural
analysis program, because it is completely systematic: no clever choice of
redundants, just assemble and solve.

The governing relationship for the whole structure is a single matrix
equation:

```text
   { F }  =  [ K ] { D }

   { F } = vector of joint loads (known)
   { D } = vector of joint displacements and rotations (unknown)
   [ K ] = global stiffness matrix (built from the geometry and EA, EI)
```

You **solve for the displacements** { D } = [K]^-1 { F }, then back out each
member's internal forces from its own displacements. The workflow:

1. **Member stiffness** - each element has a stiffness matrix [k] in its
   local axes (axial term EA/L, bending terms in EI/L). For a truss bar it
   is just the axial term; for a beam element it includes shear and moment.
2. **Transform** local [k] to global axes with a rotation matrix.
3. **Assemble** every member's contribution into the global [K] by adding
   terms at the shared **degrees of freedom** (this overlap-and-add step is
   why a shared joint stiffens for all members at once).
4. **Apply boundary conditions** - strike out the rows and columns of the
   restrained (supported) DOFs.
5. **Solve** the reduced system for the free displacements, then recover
   member forces and reactions.

```mermaid
graph TD
    DISC["Discretize into members and joints"] --> KLOC["Member stiffness k local"]
    KLOC --> TRANS["Transform to global axes"]
    TRANS --> ASSEM["Assemble global K"]
    ASSEM --> BC["Apply boundary conditions"]
    BC --> SOLVE["Solve F equals K times D for D"]
    SOLVE --> RECOVER["Recover member forces and reactions"]
    RECOVER --> POST["Post process, check code limits"]
```

**Worked example - axial stiffness of one bar.** A single bar of area A,
modulus E, length L, aligned with the x-axis, connects node 1 to node 2. In
local axial coordinates its stiffness matrix relates the two axial
displacements to the two axial forces:

```python
# Axial bar element stiffness (local axes), F = k @ d
# k has units of force/length; here k_axial = E*A/L
E = 200e6      # kPa  (steel, ~200 GPa)
A = 0.0020     # m^2  (cross-section area)
L = 4.0        # m    (member length)

k_axial = E * A / L                 # = 100000 kN/m

# Element stiffness matrix [ [ k, -k ], [ -k, k ] ]
# Force at node 2 for an applied displacement d2 (node 1 held):
d2 = 0.001                          # m  (1 mm stretch)
F2 = k_axial * d2                   # = 100 kN  tension
# Internal axial force N = k_axial * (d2 - d1) = 100 kN
```

That 2x2 block, transformed and tiled across every member, *is* a truss
solver. Add the bending and shear terms and the same procedure analyzes
continuous beams, frames and full buildings. Understanding it means you can
**read what SAP2000, STAAD or robot are doing** - and spot when a bad mesh,
a missing restraint, or a released DOF has produced a nonsense result. That
judgment, resting on the hand methods from the whole course, is the point of
learning structural analysis.
