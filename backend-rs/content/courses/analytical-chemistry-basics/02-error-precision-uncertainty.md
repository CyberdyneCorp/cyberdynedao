
# Error, precision & uncertainty

No measurement is exact. **Random error** scatters repeated readings about a
central value and is quantified by the standard deviation $s$; **systematic
error** (bias) shifts every reading the same way — a miscalibrated pipette, an
interfering species. Random error limits **precision**; systematic error limits
**accuracy**.

For $n$ replicates the sample mean and standard deviation are

$$\bar{x}=\frac{1}{n}\sum_{i=1}^{n}x_i, \qquad
s=\sqrt{\frac{1}{n-1}\sum_{i=1}^{n}(x_i-\bar{x})^2}.$$

The **relative standard deviation** $\text{RSD}=s/\bar{x}$ (often as a
percentage) lets you compare precision across methods. Replicate results cluster
as a Gaussian; the curve below shows how often a reading lands near the true
value:

```plot
{"title": "Distribution of replicate measurements", "xLabel": "deviation from mean (in s)", "yLabel": "relative frequency", "xRange": [-4, 4], "yRange": [0, 1.1], "grid": true, "functions": [{"expr": "exp(-(x*x)/2)", "label": "normal curve", "color": "#2563eb"}]}
```

Total **uncertainty** propagates from each step. For a sum $y=a+b$ the variances
add: $u_y^2=u_a^2+u_b^2$. For a product $y=ab$ the *relative* uncertainties add
in quadrature: $(u_y/y)^2=(u_a/a)^2+(u_b/b)^2$. A confidence interval reports the
result as $\bar{x}\pm t\,s/\sqrt{n}$ using Student's $t$.

**Next:** turning a signal into a concentration with calibration.
