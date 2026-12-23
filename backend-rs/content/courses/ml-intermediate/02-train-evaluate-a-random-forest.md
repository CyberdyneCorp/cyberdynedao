# A random forest on Iris, with a proper train/test split and metrics.
import numpy as np
from sklearn.datasets import load_iris
from sklearn.ensemble import RandomForestClassifier
from sklearn.model_selection import train_test_split
from sklearn.metrics import accuracy_score, confusion_matrix

data = load_iris()
x_train, x_test, y_train, y_test = train_test_split(
    data.data, data.target, test_size=0.3, random_state=0
)

forest = RandomForestClassifier(n_estimators=100, random_state=0)
forest.fit(x_train, y_train)

pred = forest.predict(x_test)
print("test accuracy:", round(accuracy_score(y_test, pred), 3))
print("confusion matrix (rows = true, cols = predicted):")
print(confusion_matrix(y_test, pred))

# Which measurements mattered most?
names = data.feature_names
for name, score in sorted(zip(names, forest.feature_importances_), key=lambda p: -p[1]):
    print(round(score, 3), name)
