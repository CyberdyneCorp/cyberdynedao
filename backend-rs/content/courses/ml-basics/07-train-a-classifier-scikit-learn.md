# Your first real classifier: logistic regression on the Iris dataset.
import numpy as np
from sklearn.datasets import load_iris
from sklearn.linear_model import LogisticRegression
from sklearn.model_selection import train_test_split

data = load_iris()
X = data.data          # 150 flowers x 4 measurements
y = data.target        # species: 0, 1, 2
print("dataset:", X.shape[0], "samples,", X.shape[1], "features,", len(set(y)), "classes")

# Hold out 30% as a test set the model never sees during training.
x_train, x_test, y_train, y_test = train_test_split(
    X, y, test_size=0.3, random_state=0
)

model = LogisticRegression(max_iter=500)
model.fit(x_train, y_train)

train_acc = model.score(x_train, y_train)
test_acc = model.score(x_test, y_test)
print("train accuracy:", round(train_acc, 3))
print("test  accuracy:", round(test_acc, 3))

# Predict the first 5 test flowers vs the truth:
pred = model.predict(x_test[:5])
print("predicted:", list(pred))
print("actual:   ", list(y_test[:5]))
