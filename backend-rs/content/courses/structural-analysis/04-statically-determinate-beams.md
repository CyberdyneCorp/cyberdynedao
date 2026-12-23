# Statically determinate beams

A beam is **statically determinate** when equilibrium alone gives every
reaction and internal force - three unknown reactions, three equations.
Once the reactions are known, the job is to find the **internal shear V**
and **bending moment M** at every section, because those are what size the
beam (V governs shear and web design, M governs flexure).

**Sign convention** (the standard one): shear is positive when it tends to
rotate the segment clockwise; bending moment is positive when it **sags**
(concave up, tension on the bottom fibre). A key relationship ties loads,
shear and moment together:

```text
   dV/dx = -w(x)      (slope of shear = minus the distributed load)
   dM/dx =  V(x)      (slope of moment = the shear)
```

So between loads the shear is constant or linear, the moment is linear or
parabolic, and **the moment is a maximum or minimum where the shear crosses
zero** - the single most useful fact for finding peak moment.

```mermaid
graph TD
    REACT["Reactions from equilibrium"] --> CUT["Cut a section at x"]
    CUT --> FBD["Free body of one side"]
    FBD --> V["Sum Fy gives shear V"]
    FBD --> M["Sum M at cut gives moment M"]
    V --> ZERO["Find where V equals zero"]
    ZERO --> MMAX["Moment is maximum there"]
    M --> DIAG["Plot the V and M diagrams"]
```

**Worked example - central point load.** Simply supported span L with a
load P at midspan. By symmetry each reaction is P/2.

```text
Given:  span L, load P at midspan (x = L/2)
        Reactions:  Ay = By = P/2

Shear:  0 < x < L/2   ->  V = +P/2   (constant)
        L/2 < x < L   ->  V = -P/2

Shear crosses zero at midspan  ->  moment is maximum there.

Moment at midspan (cut just left of centre, take left side):
        M_max = (P/2) * (L/2) = P*L/4

Deflection at midspan (elastic, EI constant):
        delta_max = P*L^3 / (48*EI)
```

For a full **uniformly distributed load** w over the span the companions
are the ones every engineer memorizes: max moment `M = w*L^2/8` at midspan,
and max deflection `delta = 5*w*L^4 / (384*EI)`. These closed forms are the
sanity check you hold every computer result up against.

The V and M **diagrams** are the deliverable: plot V(x) and M(x) along the
beam, read off the peak values, and design for them.
