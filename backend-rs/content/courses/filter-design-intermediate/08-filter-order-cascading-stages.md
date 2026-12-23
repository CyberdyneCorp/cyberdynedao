\
# Filter order & cascading stages

One second-order stage rolls off at $-40\,$dB/decade. Need steeper? **Cascade**
stages: because each op-amp stage is buffered, the overall response is just the
**product** of the individual transfer functions, so

$$H_{\text{total}}(s) = H_1(s)\,H_2(s)\cdots H_k(s),$$

and the orders simply add. An $n$-th-order filter is built from
$\lfloor n/2\rfloor$ second-order sections plus one first-order section if $n$ is
odd. Higher order = sharper transition: compare orders 1, 2 and 6 of a low-pass:

```plot
{"title": "Roll-off sharpens with order (1, 2, 6)", "xLabel": "ω/ωc", "yLabel": "|H|", "xRange": [0, 4], "yRange": [0, 1.1], "functions": [{"expr": "1/sqrt(1+x^2)", "label": "order 1", "color": "#94a3b8"}, {"expr": "1/sqrt(1+x^4)", "label": "order 2", "color": "#16a34a"}, {"expr": "1/sqrt(1+x^12)", "label": "order 6", "color": "#2563eb"}]}
```

Crucially, each stage is **not** designed to be Butterworth on its own — instead
the stages are assigned specific $\omega_0$ and $Q$ values from a design table so
their *product* gives the target response. The cascade as a signal chain:

```mermaid
flowchart LR
    IN([Vin]) --> S1[2nd-order section: ω₀₁, Q₁]
    S1 --> S2[2nd-order section: ω₀₂, Q₂]
    S2 --> S3[1st-order section if n odd]
    S3 --> OUT([Vout])
```

Order is the main knob for steepness — but more stages mean more components,
more noise and tighter tolerances.

**Next:** how sensitive the result is to those components.
