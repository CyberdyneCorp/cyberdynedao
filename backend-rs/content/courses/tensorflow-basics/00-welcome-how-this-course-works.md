# TensorFlow — Basics

TensorFlow is one of the two dominant deep-learning frameworks, with an
ecosystem that reaches from research notebooks to phones (LiteRT) and
the browser (TensorFlow.js). If you know basic Python and a little
NumPy-style array thinking, this course takes you to the point where you
can build, train and save a real neural network.

The approach here is **small and concrete**: every lesson explains one
idea directly, shows it in runnable code, and draws the idea as a
diagram. After each lesson there is a short quiz; at the end, a final
quiz covers the whole course.

What you will build understanding for, in order:

1. **What TensorFlow is** - tensors, eager execution, Keras, the
   ecosystem
2. **Tensors and variables** - immutable data, mutable weights
3. **GradientTape** - how gradients are computed for you
4. **Keras models** - `Sequential`, layers and activations
5. **compile and fit** - the built-in training workflow
6. **tf.data** - input pipelines: batch, shuffle, prefetch
7. **Custom training loops** - the five steps under fit's hood
8. **End to end** - a digit classifier, evaluation, saving and loading

Install with `pip install tensorflow` - CPU is fine for this whole
course; every example runs in seconds.
