
# Base excitation and rotating unbalance

Two ubiquitous forcing mechanisms reuse the same math.

**Base excitation:** the support moves as $y(t)=Y\cos\omega t$ (a vehicle on a wavy road, an instrument on a shaking floor). The mass displacement transmissibility equals the force transmissibility above, so again you want $r>\sqrt2$ to protect the mass.

**Rotating unbalance:** a machine of total mass $M$ carries an eccentric mass $m$ at radius $e$ spinning at $\omega$. The rotating component injects a force $m e\omega^2$, and the steady amplitude is
$$\frac{MX}{m e}=\frac{r^2}{\sqrt{(1-r^2)^2+(2\zeta r)^2}}.$$
Because the forcing grows as $\omega^2$, the response *rises* with speed and approaches the constant $me/M$ for $r\gg 1$ — a signature shape used in field balancing of fans, pumps and rotors (ISO 1940 / ISO 21940 balance grades).

```plot
{"title": "Rotating-unbalance response MX/(me)", "xLabel": "r = omega/omega_n", "yLabel": "MX/(me)", "xRange": [0,4], "yRange": [0,6], "grid": true, "functions": [{"expr": "x^2/sqrt((1-x^2)^2+(0.2*x)^2)", "label": "zeta=0.1", "color": "#dc2626"}, {"expr": "x^2/sqrt((1-x^2)^2+(x)^2)", "label": "zeta=0.5", "color": "#2563eb"}]}
```

```matlab
M = 50; m = 0.5; e = 0.02; wn = 60; zeta = 0.1;   % SI units
w  = linspace(0, 4*wn, 800);  r = w/wn;
X  = (m*e/M) .* r.^2 ./ sqrt((1-r.^2).^2 + (2*zeta*r).^2);
plot(r, M*X/(m*e)); xlabel('r'); ylabel('MX/(me)'); grid on
```

**Next:** killing a resonance by adding a second mass.
