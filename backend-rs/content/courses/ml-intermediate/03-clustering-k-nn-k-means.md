# Clustering: k-NN & k-means

**k-Nearest Neighbours (k-NN)** is the laziest classifier: to label a new
point, look at its $k$ closest training points and take the majority vote.
There's no "training" — just storing the data and measuring distances.

**k-means** is the classic *unsupervised* method: split unlabelled data into
$k$ groups. It alternates two steps until stable:

1. **Assign** each point to the nearest cluster centre.
2. **Update** each centre to the mean of its assigned points.

```plot
{"title": "k-means: points snap to the nearest centre", "xLabel": "x", "yLabel": "y", "xRange": [0, 10], "yRange": [0, 10], "points": [{"x": 1.5, "y": 2, "color": "#2563eb"}, {"x": 2, "y": 1.5, "color": "#2563eb"}, {"x": 1, "y": 2.5, "color": "#2563eb"}, {"x": 8, "y": 8, "color": "#dc2626"}, {"x": 8.5, "y": 7.5, "color": "#dc2626"}, {"x": 7.5, "y": 8.5, "color": "#dc2626"}, {"x": 1.5, "y": 2, "color": "#1e3a8a", "size": 9, "label": "centre 1"}, {"x": 8, "y": 8, "color": "#7f1d1d", "size": 9, "label": "centre 2"}]}
```

Both rely on a notion of **distance**, so feature scaling (last-but-one lesson)
is essential — otherwise one large-range feature dictates every neighbour.
Pick $k$ with the "elbow" of the within-cluster error, or with domain
knowledge.
