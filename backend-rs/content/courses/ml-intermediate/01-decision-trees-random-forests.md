# Decision trees & random forests

A **decision tree** asks a sequence of yes/no questions about the features
("petal length > 2.5?") and reads off a prediction at the leaf. It carves the
feature space into axis-aligned boxes:

```plot
{"title": "A tree splits the plane into boxes", "xLabel": "feature 1", "yLabel": "feature 2", "xRange": [0, 10], "yRange": [0, 10], "functions": [{"expr": "5", "label": "split: f2 = 5", "color": "#16a34a"}], "points": [{"x": 2, "y": 7, "color": "#2563eb", "label": "A"}, {"x": 3, "y": 8, "color": "#2563eb"}, {"x": 7, "y": 2, "color": "#dc2626", "label": "B"}, {"x": 8, "y": 3, "color": "#dc2626"}]}
```

A single deep tree overfits badly — it can grow a leaf for every point. The
fix is a **random forest**: train many trees, each on a random subset of rows
and features, and **average** their votes. Decorrelating the trees and
averaging slashes variance, giving a robust model that needs little tuning.
This *ensembling* idea (also: gradient-boosted trees) wins a huge share of
real-world tabular problems.
