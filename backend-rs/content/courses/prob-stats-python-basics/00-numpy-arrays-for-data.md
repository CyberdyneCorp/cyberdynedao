\
# NumPy arrays for data

Statistics in Python starts with **NumPy**. A NumPy array (`ndarray`) is a
fixed-type, contiguous block of numbers — far faster and more memory-efficient
than a Python list, and the foundation pandas and scipy are built on.

```python
import numpy as np

# Create arrays
a = np.array([4.1, 5.2, 3.8, 6.0, 4.7])   # from a list
zeros = np.zeros(5)                         # [0. 0. 0. 0. 0.]
grid = np.arange(0, 1, 0.25)               # [0.   0.25 0.5  0.75]
lin = np.linspace(0, 1, 5)                 # 5 evenly spaced points incl. ends

print(a.shape, a.dtype)                    # (5,) float64
```

**Indexing & slicing** look like lists but extend to *boolean masks* and
*fancy indexing* — the bread and butter of data filtering:

```python
a[0], a[-1]          # 4.1, 4.7  — first and last
a[1:3]               # array([5.2, 3.8])
mask = a > 4.5       # array([False,  True, False,  True,  True])
a[mask]              # array([5.2, 6. , 4.7]) — keep values above 4.5
a[[0, 2, 4]]         # fancy index: pick positions 0, 2, 4
```

**Vectorised operations** apply elementwise with no Python loop — this is why
NumPy is fast. The same code works on a 5-element array or a 5-million one:

```python
celsius = np.array([0.0, 20.0, 37.0, 100.0])
fahrenheit = celsius * 9 / 5 + 32          # array([ 32.,  68.,  98.6, 212.])
np.sqrt(a)                                 # elementwise square root
a + 1                                       # broadcasting a scalar over the array
```

A simple function plotted as data — the kind of relationship a vectorised
expression produces — looks like this:

```plot
{"title": "A vectorised transform: f(x) = sqrt(x)", "xLabel": "x", "yLabel": "f(x)", "xRange": [0, 9], "yRange": [0, 3.2], "functions": [{"expr": "sqrt(x)", "label": "sqrt(x)", "color": "#2563eb"}], "points": [{"x": 1, "y": 1, "color": "#dc2626", "size": 6}, {"x": 4, "y": 2, "color": "#dc2626", "size": 6}, {"x": 9, "y": 3, "label": "sqrt(9)=3", "color": "#dc2626", "size": 6}]}
```

The whole data-analysis workflow you will build in this course rests on arrays:

```mermaid
flowchart LR
    A[Raw data] --> B[NumPy array]
    B --> C[Vectorised ops & indexing]
    C --> D[Descriptive statistics]
    D --> E[Visualise & model]
```

**Next:** summarising an array with descriptive statistics.
