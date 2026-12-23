
# Feature engineering and PCA

Models are only as good as their inputs. **Feature engineering** crafts physically
meaningful inputs — dimensionless groups like Reynolds number $Re=\rho V L/\mu$,
ratios, logs of skewed quantities — and **standardises** them so no feature
dominates by scale alone.

When inputs are high-dimensional and correlated, **principal component analysis
(PCA)** finds an orthogonal basis ordered by variance. Keeping the top components
that capture, say, 95% of variance compresses the data with little loss. The
cumulative explained-variance curve saturates fast for correlated data:

```plot
{"title": "Cumulative variance explained vs components", "xLabel": "number of components", "yLabel": "cumulative variance", "xRange": [1, 10], "yRange": [0, 1], "grid": true, "functions": [{"expr": "1 - exp(-0.7*x)", "label": "cumulative variance", "color": "#16a34a"}]}
```

```python
from sklearn.preprocessing import StandardScaler
from sklearn.decomposition import PCA

Xs = StandardScaler().fit_transform(X)
pca = PCA(n_components=0.95).fit(Xs)   # keep 95% of variance
Xr = pca.transform(Xs)
print("kept", pca.n_components_, "components")
```

PCA is mathematically the singular value decomposition (SVD) of the centred data —
the same tool we will reuse for reduced-order models.

**Next:** surrogates that also tell you their uncertainty.
