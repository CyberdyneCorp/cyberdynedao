# A minimal Transformer block in PyTorch

> Read-along (PyTorch isn't in the sandbox). PyTorch even ships the whole block
> as `nn.TransformerEncoderLayer`, but here's the anatomy spelled out.

```python
import torch
import torch.nn as nn

class Block(nn.Module):
    def __init__(self, d_model, n_heads, d_ff):
        super().__init__()
        self.attn = nn.MultiheadAttention(d_model, n_heads, batch_first=True)
        self.norm1 = nn.LayerNorm(d_model)
        self.ff = nn.Sequential(
            nn.Linear(d_model, d_ff), nn.GELU(),
            nn.Linear(d_ff, d_model),
        )
        self.norm2 = nn.LayerNorm(d_model)

    def forward(self, x, mask=None):
        # Residual + norm around attention:
        a, _ = self.attn(x, x, x, attn_mask=mask)
        x = self.norm1(x + a)
        # Residual + norm around the feed-forward net:
        x = self.norm2(x + self.ff(x))
        return x
```

Note the shape: `x` is `(batch, seq_len, d_model)` throughout — the block maps a
sequence of vectors to a same-shaped sequence, so you can stack `Block`s
arbitrarily deep. Everything you implemented in NumPy (Q/K/V, scaled softmax,
multi-head) lives inside `nn.MultiheadAttention`.
