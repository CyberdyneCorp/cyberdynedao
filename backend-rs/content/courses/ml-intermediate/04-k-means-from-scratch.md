# k-means in plain NumPy: assign, update, repeat.
import numpy as np

np.random.seed(0)
# Two blobs of points:
blob_a = np.random.randn(30, 2) * 0.6 + np.array([2.0, 2.0])
blob_b = np.random.randn(30, 2) * 0.6 + np.array([7.0, 7.0])
points = np.vstack([blob_a, blob_b])

# Start with two random centres.
centres = points[np.random.choice(len(points), 2, replace=False)].copy()

for iteration in range(10):
    # Assign: distance from each point to each centre.
    d0 = np.sum((points - centres[0]) ** 2, axis=1)
    d1 = np.sum((points - centres[1]) ** 2, axis=1)
    labels = (d1 < d0).astype(int)   # 0 or 1
    # Update: move each centre to the mean of its members.
    new0 = points[labels == 0].mean(axis=0)
    new1 = points[labels == 1].mean(axis=0)
    centres = np.vstack([new0, new1])

print("final centres (should be near [2,2] and [7,7]):")
print(np.round(centres, 2))
print("cluster sizes:", int(np.sum(labels == 0)), int(np.sum(labels == 1)))
