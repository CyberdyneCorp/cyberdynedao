\
# Probability & random variables review

A **random variable** (RV) maps the outcome of a random experiment to a number.
A *discrete* RV takes countably many values with a **probability mass function**
$P(X = x_k) = p_k$; a *continuous* RV is described by a **probability density
function (PDF)** $f_X(x) \ge 0$ with $\int_{-\infty}^{\infty} f_X(x)\,dx = 1$.

The **cumulative distribution function (CDF)** ties them together:

$$F_X(x) = P(X \le x) = \int_{-\infty}^{x} f_X(u)\,du, \qquad f_X(x) = \frac{dF_X}{dx}.$$

The probability of landing in an interval is the **area** under the PDF:

$$P(a < X \le b) = F_X(b) - F_X(a) = \int_a^b f_X(x)\,dx.$$

Here is a standard Gaussian PDF; the shaded idea is that area, not height, is
probability:

```plot
{"title": "A continuous PDF: area is probability", "xLabel": "x", "yLabel": "density f(x)", "xRange": [-4, 4], "yRange": [0, 0.45], "functions": [{"expr": "exp(-x^2/2)/sqrt(2*pi)", "label": "f(x)", "color": "#2563eb"}], "points": [{"x": 0, "y": 0, "label": "P(a<X≤b) = area", "color": "#dc2626", "size": 6}]}
```

Key axioms to keep handy: $0 \le P(A) \le 1$, $P(\text{certain}) = 1$, and for
disjoint events $P(A \cup B) = P(A) + P(B)$. Everything that follows is built on
these.

**Next:** how to summarise an RV with expectation, variance and moments.
