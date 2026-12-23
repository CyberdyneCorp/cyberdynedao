# PyTorch — Basics

PyTorch is the most widely used framework for deep learning research and
one of the two dominant ones in production. If you know basic Python and
a little NumPy-style array thinking, this course takes you to the point
where you can build, train and save a real neural network.

The approach here is **small and concrete**: every lesson explains one
idea directly, shows it in runnable code, and draws the idea as a
diagram. After each lesson there is a short quiz; at the end, a final
quiz covers the whole course.

What you will build understanding for, in order:

1. **What PyTorch is** - tensors, autograd, GPUs, define-by-run
2. **Tensors** - creating, shaping and operating on data
3. **Autograd** - how gradients are computed for you
4. **Models** - `nn.Module`, layers and the forward pass
5. **Losses and optimizers** - what "learning" minimizes and how
6. **The training loop** - the five lines at the heart of everything
7. **Data** - `Dataset` and `DataLoader`, batches and shuffling
8. **End to end** - a digit classifier, saving, loading and the GPU

Install with `pip install torch torchvision` - CPU is fine for this
whole course; every example runs in seconds.
