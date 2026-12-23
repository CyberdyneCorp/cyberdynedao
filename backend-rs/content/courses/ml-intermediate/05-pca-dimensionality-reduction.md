# PCA & dimensionality reduction

High-dimensional data is hard to visualise and can drown models in noise.
**Principal Component Analysis (PCA)** finds new axes — *principal components*
— ordered by how much variance they capture, then keeps the first few. It's a
**rotation** of the data onto its most informative directions.

Geometrically: the first component is the line along which the data spreads the
most; the second is the next-best direction perpendicular to it, and so on.

$$ \text{maximise}\ \operatorname{Var}(Xv)\ \text{subject to}\ \lVert v\rVert = 1. $$

The solution comes from the **eigenvectors of the covariance matrix** (or an
SVD of the centred data). Project onto the top 2 components and you can plot
100-dimensional data on a screen, often revealing clusters that were invisible
before. PCA is also a denoiser and a speed-up: fewer features, less
overfitting, faster training — at the cost of some interpretability, since each
component mixes the originals.
