
# Drag, lift and bluff-body aerodynamics

The aerodynamic force on a body is non-dimensionalised by the **dynamic
pressure** $\tfrac12\rho V^2$ and a reference area $A$:

$$F_D = C_D\,\tfrac12\rho V^2 A,\qquad F_L = C_L\,\tfrac12\rho V^2 A.$$

Drag has two parts: **friction (skin) drag** from wall shear and **pressure
(form) drag** from the separated wake. **Streamlined** bodies (airfoils) are
friction-dominated and low-$C_D$; **bluff** bodies (cylinders, cars) are
form-dominated. A sphere's $C_D$ falls sharply (the **drag crisis**) near
$\mathrm{Re}\approx 3\times10^5$ when the boundary layer turns turbulent and
delays separation.

For a circular cylinder, vortices shed alternately (the **von Karman street**) at
a frequency set by the **Strouhal number** $St = fD/V \approx 0.2$ — the source
of aeolian tones and flow-induced vibration.

```plot
{"title": "Drag force on a car vs speed (quadratic)", "xLabel": "speed V (m/s)", "yLabel": "drag force (N)", "xRange": [0, 40], "yRange": [0, 800], "grid": true, "functions": [{"expr": "0.5*1.2*0.3*2.2*x^2", "label": "F_D = Cd*0.5*rho*A*V^2", "color": "#dc2626"}]}
```

```python
rho, Cd, A = 1.2, 0.30, 2.2     # air, drag coeff, frontal area m^2
for V in (20, 30, 40):          # m/s
    FD = Cd*0.5*rho*A*V**2
    P = FD*V                    # power to overcome drag, W
    print(f"V={V} m/s -> FD={FD:.0f} N, P={P/1000:.1f} kW")
```

**Next:** scaling experiments and models with dimensional analysis.
