
# Weld thermal cycle and heat input

Welding is a moving heat source. The **net heat input per unit length**
$H = \eta VI/v$ (arc efficiency $\eta$, voltage $V$, current $I$, travel speed
$v$) sets penetration, the size of the heat-affected zone (HAZ), and the cooling
rate. Faster cooling (high $v$, thick plate) hardens steel HAZs and risks
cracking; slower cooling coarsens grains.

The Rosenthal solution gives the peak temperature and cooling rate; engineers
often track the **cooling time from 800 to 500 deg C** ($t_{8/5}$), which
correlates with HAZ hardness. A thick-plate cooling rate at temperature $T$ scales
as $R \propto (T - T_0)^2 / H$.

```plot
{"title": "Weld point cooling: damped thermal decay", "xLabel": "time after pass (s)", "yLabel": "relative temperature", "xRange": [0, 30], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-0.2*x)", "label": "low heat input (fast cool)", "color": "#dc2626"}, {"expr": "exp(-0.1*x)", "label": "high heat input (slow cool)", "color": "#2563eb"}]}
```

```matlab
% Heat input and a thick-plate cooling-rate estimate
eta = 0.8; V = 25; I = 250; v = 5e-3;   % arc eff, volts, amps, m/s
H = eta * V * I / v;                     % J/m net heat input
fprintf('Heat input H = %.0f kJ/m\n', H/1e3);

% Rosenthal thick-plate cooling rate at T (deg C), 2-D conduction
k = 50; T0 = 25; T = 650;                % W/mK, preheat, temperature
R = 2*pi*k*(T - T0)^2 / H;               % deg C/s
fprintf('Cooling rate at %d C = %.1f C/s\n', T, R);
```

Preheat raises $T_0$, slowing cooling and reducing cracking in hardenable steels.
Heat input also drives **residual stress** and distortion, controlled by joint
design, clamping and weld sequence.

**Next:** tolerances and process capability.
