# From small models to large language models

An LLM is still a neural network trained with the loop you already know - it is
just much bigger and trained on text. Three ideas make it an LLM:

- **Tokenization** - text is split into **tokens** (subword pieces) and mapped to integer IDs. The model only ever sees numbers.
- **Next-token prediction** - the model is trained to predict the next token given all previous ones. That single objective, at scale, produces fluent language.
- **The transformer** - the architecture (attention + feed-forward blocks) that made training at this scale practical.

A **base model** only predicts the next token. An **instruct** or **chat**
model has been fine-tuned so that, given an instruction, it produces a helpful
answer instead of just continuing the text.

```python
from transformers import AutoTokenizer, AutoModelForCausalLM

tok = AutoTokenizer.from_pretrained("meta-llama/Llama-3.2-1B")
model = AutoModelForCausalLM.from_pretrained("meta-llama/Llama-3.2-1B")

ids = tok("Fine-tuning is", return_tensors="pt")
out = model.generate(**ids, max_new_tokens=20)
print(tok.decode(out[0]))
```

The loss during LLM fine-tuning is the same **cross-entropy** over the
vocabulary that you would use for any classifier - here the "classes" are the
tokens in the vocabulary, and the model predicts one at each position.

```mermaid
graph LR
    A["Raw text"] --> B["Tokenizer"]
    B --> C["Token IDs"]
    C --> D["Transformer"]
    D --> E["Next-token probabilities"]
```

Because the objective and the training loop are unchanged, everything you learn
about fine-tuning small models transfers - the challenge with LLMs is **scale
and memory**, which is exactly what the next lesson solves.
