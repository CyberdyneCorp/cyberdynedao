# Backpropagation

Backprop is just the **chain rule** applied efficiently to a network. Two
passes:

**Forward** — push inputs through to a prediction and a loss. For a 2-layer net
with hidden activation $g$ and a squared-error loss:

$$ z_1 = W_1 x + b_1,\quad a_1 = g(z_1),\quad \hat{y} = W_2 a_1 + b_2,\quad L = \tfrac{1}{2}(\hat{y}-y)^2. $$

**Backward** — propagate the error from the loss back to every parameter,
multiplying local derivatives along the way:

$$ \frac{\partial L}{\partial \hat{y}} = \hat{y} - y, \qquad \frac{\partial L}{\partial W_2} = \frac{\partial L}{\partial \hat{y}}\,a_1^{\top}, $$

$$ \delta_1 = \Bigl(W_2^{\top}\tfrac{\partial L}{\partial \hat{y}}\Bigr)\odot g'(z_1), \qquad \frac{\partial L}{\partial W_1} = \delta_1\,x^{\top}. $$

The key trick: reuse the downstream gradient ($\delta$) instead of recomputing
it for every weight. That makes the cost of all gradients about the same as one
forward pass — which is why training huge networks is feasible at all.

Each gradient then feeds the same update you already know:
$W \leftarrow W - \eta\,\partial L/\partial W$. In the next lesson you'll code
this end-to-end and watch a network *learn XOR* — a problem no single linear
model can solve.
