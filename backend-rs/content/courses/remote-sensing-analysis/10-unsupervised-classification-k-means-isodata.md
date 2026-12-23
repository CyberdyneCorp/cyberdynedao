# Unsupervised classification (k-means, ISODATA)

**Classification** assigns every pixel to a class (water, forest, urban,
bare soil...). In **unsupervised** classification you provide **no labeled
examples**; the algorithm groups pixels by how similar their spectral
values are (clustering), and you assign meaning to the clusters
afterwards. It answers "what natural groupings exist in this scene?"

Each pixel is a **feature vector** of its band values - a point in an
N-dimensional spectral space (N = number of bands). Clustering finds tight
groups of those points.

**k-means** is the workhorse:

```text
1. Choose k (number of clusters). Place k cluster centers.
2. Assign each pixel to the nearest center (Euclidean distance in
   band space).
3. Move each center to the mean of its assigned pixels.
4. Repeat 2 and 3 until the centers stop moving.

Distance between pixel p and center c across bands b:
d = sqrt( sum_b (p_b - c_b)^2 )
```

**ISODATA** (Iterative Self-Organizing Data Analysis) is k-means with
extra rules: it **splits** clusters that are too spread out and **merges**
clusters that are too close, so the number of classes adapts within a
range instead of being fixed. That makes it more forgiving when you do not
know k in advance.

```python
from sklearn.cluster import KMeans
import numpy as np
# stack: rows x cols x bands -> (pixels, bands)
h, w, b = stack.shape
X = stack.reshape(-1, b)
labels = KMeans(n_clusters=6, n_init=10).fit_predict(X)
classes = labels.reshape(h, w)   # cluster id per pixel
```

The result is a map of **cluster IDs** with no names yet. The analyst then
**labels** each cluster by inspecting it (cluster 3 sits on the rivers ->
water). This human labeling step is what turns clusters into land cover.

```mermaid
graph TD
    PIX["Pixels as band vectors"] --> INIT["Place k cluster centers"]
    INIT --> ASSIGN["Assign each pixel to nearest center"]
    ASSIGN --> UPDATE["Move centers to cluster means"]
    UPDATE --> CONV{"Centers stopped moving"}
    CONV -->|"no"| ASSIGN
    CONV -->|"yes"| MAP["Cluster ID map"]
    MAP --> LABEL["Analyst labels clusters"]
```

Remember: unsupervised methods find spectral groupings without training
data - fast and objective, but you still assign the class names yourself.
