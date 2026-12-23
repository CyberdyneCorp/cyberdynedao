# What is PyTorch?

PyTorch is three things stacked on top of each other:

1. **A tensor library** - like NumPy, but every operation can also run
   on a GPU. A tensor is an n-dimensional array of numbers: a scalar, a
   vector, a matrix, a batch of images.
2. **An autograd engine** - PyTorch records the operations you perform
   and can automatically compute gradients through them. Gradients are
   what training uses to improve a model.
3. **A neural-network toolkit** (`torch.nn`) - layers, loss functions
   and optimizers built from those two foundations.

```python
import torch

x = torch.tensor([1.0, 2.0, 3.0])
w = torch.tensor([0.5, 0.5, 0.5], requires_grad=True)
y = (x * w).sum()   # y = 3.0, and PyTorch remembers how it was computed
y.backward()        # fills w.grad with dy/dw = x
print(w.grad)       # tensor([1., 2., 3.])
```

The signature property is **define-by-run** (a dynamic graph): the
computation graph is built *while your Python code executes*, not
compiled ahead of time. Ordinary `if` statements and loops work; you can
print any intermediate value; debugging is plain Python debugging. This
is why research moved to PyTorch - the code you read is the code that
runs.

```mermaid
graph TD
    T["Tensor library like NumPy"] --> A["Autograd records operations"]
    A --> G["Gradients computed automatically"]
    T --> GPU["Same code on CPU or GPU"]
    A --> NN["torch nn layers losses optimizers"]
    NN --> M["Trainable models"]
```

The one thing to remember: PyTorch is NumPy with gradients and GPUs -
everything else in this course is built from that.
