# A runnable neural network via scikit-learn's MLPClassifier
# (same idea as PyTorch/Keras, but it runs here in the sandbox).
import numpy as np
from sklearn.datasets import load_digits
from sklearn.neural_network import MLPClassifier
from sklearn.model_selection import train_test_split
from sklearn.preprocessing import StandardScaler

digits = load_digits()          # 8x8 handwritten digits, 10 classes
X = digits.data
y = digits.target
print("data:", X.shape[0], "images,", X.shape[1], "pixels each")

x_train, x_test, y_train, y_test = train_test_split(
    X, y, test_size=0.25, random_state=0
)

# Scale features (fit on train only!)
scaler = StandardScaler().fit(x_train)
x_train = scaler.transform(x_train)
x_test = scaler.transform(x_test)

# One hidden layer of 64 ReLU units, trained with Adam:
net = MLPClassifier(hidden_layer_sizes=(64,), activation="relu",
                    solver="adam", max_iter=300, random_state=0)
net.fit(x_train, y_train)

print("train accuracy:", round(net.score(x_train, y_train), 3))
print("test  accuracy:", round(net.score(x_test, y_test), 3))
print("final training loss:", round(net.loss_, 4))
