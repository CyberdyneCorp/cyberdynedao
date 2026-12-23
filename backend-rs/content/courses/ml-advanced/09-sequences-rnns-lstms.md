# Sequences: RNNs & LSTMs

Text, audio, and time series are **sequences** — order matters and length
varies. A **Recurrent Neural Network (RNN)** processes one element at a time,
carrying a **hidden state** $h_t$ that summarises everything seen so far:

$$ h_t = g(W_x x_t + W_h h_{t-1} + b). $$

In principle the state remembers the past; in practice plain RNNs forget
quickly because gradients **vanish** (or explode) when backpropagated through
many steps. **LSTMs** and **GRUs** fix this with **gates** — learned valves
that decide what to keep, forget, and output — letting them carry information
across long ranges.

RNNs ruled sequence modelling for years, but they have a fatal limit: they're
**inherently sequential**, so they can't be parallelised over the time
dimension, and very long-range dependencies remain hard. The fix — process the
whole sequence at once and let every position attend directly to every other —
is **attention**, and it's the subject of the dedicated *Transformers* course.
