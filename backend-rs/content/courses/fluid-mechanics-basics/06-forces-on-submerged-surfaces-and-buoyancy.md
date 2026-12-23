
# Forces on submerged surfaces and buoyancy

The hydrostatic pressure pushing on a wall integrates into a **resultant force**.
For a flat plate of area $A$ whose centroid lies at depth $h_c$,

$$F_R = \rho g\,h_c\,A = p_c\,A.$$

The force does **not** act at the centroid but at the **centre of pressure**,
which sits lower because pressure increases with depth. For a surface inclined at
angle $\theta$, the centre of pressure is offset from the centroid by

$$y_{cp} - y_c = \frac{I_{xc}}{y_c\,A},$$

where $I_{xc}$ is the second moment of area about the centroidal axis.

**Buoyancy** is the net upward pressure force on a submerged body —
**Archimedes' principle**: the buoyant force equals the weight of the displaced
fluid,

$$F_B = \rho_{fluid}\,g\,V_{disp}.$$

A body floats when $F_B$ equals its weight; it is stable if the **metacentre**
lies above the centre of gravity.

```plot
{"title": "Pressure force per unit width on a vertical wall", "xLabel": "wall depth d (m)", "yLabel": "force per width (kN/m)", "xRange": [0, 6], "yRange": [0, 200], "grid": true, "functions": [{"expr": "0.5*9.81*x^2", "label": "F/b = rho g d^2 / 2", "color": "#2563eb"}]}
```

```python
rho, g = 1000.0, 9.81
V_disp = 0.02           # m^3 displaced
F_B = rho * g * V_disp  # buoyant force, N
print(f"Buoyant force = {F_B:.1f} N (lifts {F_B/g:.2f} kg)")
```

**Next:** describing fluids in motion — flow kinematics.
