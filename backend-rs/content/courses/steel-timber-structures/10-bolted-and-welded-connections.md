# Bolted and welded connections

Members only work if they are **joined**, and connections are where many
failures - and most of the detailing effort - live. The two families are
**bolting** and **welding**.

**Bolts** are the site-friendly choice. Structural bolts come in grades
(e.g. **8.8**, **10.9** - the first number is f_u/100 in MPa, the product
of the two is roughly f_y/10). A bolt in a joint can fail by:

- **Shear** of the bolt shank - the bolt sliced across. Capacity per
  shear plane: `F_v,Rd = a_v * f_ub * A / gamma_M2`.
- **Bearing** - the bolt tearing/crushing the plate around the hole.
- **Tension** - pulling the bolt apart along its axis.

Bolted joints work in two ways: **bearing-type** (the plates slip until
the bolt bears on the hole and carries load in shear) or
**slip-critical** (high-strength bolts pretensioned so **friction**
between the faying surfaces carries the load with no slip - used where
movement or fatigue is a concern).

**Welds** fuse members with molten filler metal - stiff, continuous, and
efficient, but needing quality control (a bad weld is hard to see). The
two types:

- **Fillet welds** - a triangular bead in the corner between two parts;
  the workhorse. Sized by **throat thickness** a (about 0.7 * leg). Fails
  in shear on the throat: `F_w,Rd = f_vw,d * a * L_w`.
- **Butt (groove) welds** - fill the gap between aligned parts to make a
  full-strength joint; a full-penetration butt weld is as strong as the
  parent metal.

The design rule that ties it together: check **every** failure path -
bolt shear, plate bearing, weld throat, block tearing, and the members
themselves - and the connection capacity is the **smallest**.

```mermaid
graph TD
    JOINT["Connection"] --> BOLT["Bolted"]
    JOINT --> WELD["Welded"]
    BOLT --> SHEAR["Bolt shear"]
    BOLT --> BEAR["Plate bearing"]
    BOLT --> SLIP["Slip critical friction"]
    WELD --> FILLET["Fillet weld throat in shear"]
    WELD --> BUTT["Full penetration butt weld"]
    SHEAR --> MIN["Capacity is the smallest path"]
    BEAR --> MIN
    FILLET --> MIN
```

Worked example - shear capacity of a bolt group, grade 8.8 M20:

```text
Joint: 4 x M20 grade 8.8 bolts, single shear plane, threads in the plane.
    f_ub = 800 MPa (grade 8.8)
    Tensile stress area A_s = 245 mm^2 (M20)
    a_v = 0.6 (shear factor, threads in shear plane)
    gamma_M2 = 1.25

Shear resistance of ONE bolt (one shear plane):
    F_v,Rd = a_v * f_ub * A_s / gamma_M2
           = 0.6 * 800 * 245 / 1.25
           = 94 080 N approx 94.1 kN

Group of 4 bolts (bearing and block shear assumed not to govern):
    F_group = 4 * 94.1 = 376 kN

This is only the bolt-shear path. The real design capacity is the
minimum of bolt shear, plate bearing on each hole, block tearing of the
plate, and the member itself - always check them all.
```

Remember: a connection is a chain of failure paths - bolt shear, bearing,
weld throat, block tearing - and it is only as strong as the weakest one.
