# Full fine-tuning vs parameter-efficient fine-tuning

**Full fine-tuning** updates every weight in the model. It works, but for a
multi-billion-parameter LLM it needs enormous memory: the weights, their
gradients, and the optimizer state (Adam keeps two extra values per parameter)
all sit on the GPU at once. Fine-tuning a 7B model in full precision this way
can need well over 100 GB of GPU memory.

**Parameter-efficient fine-tuning (PEFT)** freezes the original weights and
trains a tiny number of new ones. The dominant method is **LoRA** (Low-Rank
Adaptation): instead of updating a big weight matrix W, you learn two small
matrices A and B and add their product as a low-rank update.

```text
Full:  W_new = W + Delta W          (Delta W is full size)
LoRA:  W_new = W + (B * A)          (A is r x k, B is d x r, rank r is small)

A 4096 x 4096 layer has ~16.7M weights.
With rank r = 8, LoRA trains only 4096*8 + 8*4096 = ~65.5K weights - about 0.4 percent.
```

**QLoRA** goes further: it loads the frozen base model in **4-bit** quantized
form and trains LoRA adapters on top, so a 7B model fine-tunes on a single
consumer GPU. Tools like **PEFT**, **Unsloth**, and **TRL** wrap this up.

```python
from peft import LoraConfig, get_peft_model

config = LoraConfig(r=8, lora_alpha=16, target_modules=["q_proj", "v_proj"])
model = get_peft_model(base_model, config)
model.print_trainable_parameters()   # e.g. 0.4 percent of all params
```

```mermaid
graph TD
    A["Pretrained weight W frozen"] --> C["Sum"]
    B["LoRA update B times A"] --> C
    C --> D["Adapted output"]
```

The payoff: LoRA and QLoRA make fine-tuning cheap enough to run on one GPU, and
the small adapter (a few megabytes) can be shipped separately from the base
model.
