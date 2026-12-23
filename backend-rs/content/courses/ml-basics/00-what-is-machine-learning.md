# What is machine learning?

Traditional programming: you write **rules** and the computer applies them.
Machine learning flips this — you give the computer **examples** and it learns
the rule that fits them. Formally, we look for a function $f$ that maps inputs
$x$ to outputs $y$ so that $f(x)\approx y$ on data we've never seen.

## Three families

- **Supervised learning** — learn from *labelled* examples $(x, y)$. Predict a
  number (**regression**) or a category (**classification**). This is most of
  applied ML.
- **Unsupervised learning** — only inputs $x$, no labels. Find structure:
  clusters, lower-dimensional representations, anomalies.
- **Reinforcement learning** — an agent takes actions in an environment and
  learns from a **reward** signal (games, robotics, control).

## The workflow

1. **Data** → collect and clean examples.
2. **Split** → hold out a *test set* the model never trains on, so you can
   measure how it does on unseen data.
3. **Model** → pick a family of functions (a line, a tree, a neural net).
4. **Train** → tune the model's parameters to fit the training data.
5. **Evaluate** → measure error on the test set; iterate.

The golden rule: **the score that matters is on data the model has not seen.**
A model that memorises its training data but fails on new data has learned
nothing useful — we'll make that precise when we reach *overfitting*.
