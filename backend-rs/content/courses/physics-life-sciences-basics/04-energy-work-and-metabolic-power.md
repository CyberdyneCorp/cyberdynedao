
# Energy, work and metabolic power

Energy is conserved, and organisms are open systems that take in chemical energy
and dissipate it as work and heat. **Work** is $W = \int F\,dx$; **power** is the
rate of doing work, $P = dW/dt$, in watts.

A resting human dissipates about 100 W — comparable to a bright incandescent
bulb — the **basal metabolic rate**. During hard exercise, sustained power output
can reach several hundred watts, with peaks above 1 kW for seconds. The chemical
fuel is ultimately **ATP**, whose hydrolysis releases roughly $50$–$60$ kJ/mol
under cellular conditions.

Muscle efficiency — useful mechanical work divided by metabolic energy consumed —
is only about **20–25%**; the rest becomes heat, which is why exercise warms you.

```plot
{"title": "Mechanical work delivered vs metabolic energy used", "xLabel": "metabolic energy in (kJ)", "yLabel": "mechanical work out (kJ)", "xRange": [0, 100], "yRange": [0, 30], "grid": true, "functions": [{"expr": "0.25*x", "label": "25% efficient muscle", "color": "#16a34a"}]}
```

The shallow slope is the efficiency: most of the input energy never becomes
motion.

**Next:** pressure, buoyancy and fluids at rest.
