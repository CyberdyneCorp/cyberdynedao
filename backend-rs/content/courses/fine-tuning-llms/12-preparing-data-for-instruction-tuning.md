# Preparing data for instruction tuning

For instruction fine-tuning, data quality matters more than quantity. A good
dataset is a set of **examples of the behavior you want** - typically an
instruction (and optional input) paired with the ideal response.

Models expect a specific **chat template** - special tokens that mark the
system, user, and assistant turns. You must format your data with the **same
template the model was trained with**, or results degrade. Hugging Face
tokenizers do this with `apply_chat_template`.

```python
messages = [
    {"role": "system", "content": "You are a terse SQL assistant."},
    {"role": "user", "content": "Users older than 30?"},
    {"role": "assistant", "content": "SELECT * FROM users WHERE age > 30;"},
]
text = tokenizer.apply_chat_template(messages, tokenize=False)
```

Practical guidance from the field:

- **Quality over quantity** - a few hundred clean, consistent examples often beat tens of thousands of noisy ones.
- **Be consistent** - one format, one style; the model copies your patterns, warts and all.
- **Cover the edges** - include the hard and unusual cases you care about.
- **Match the template** - use the model's own chat format and special tokens.
- **Hold some back** - keep a validation split you never train on.

```mermaid
graph LR
    A["Raw examples"] --> B["Clean and deduplicate"]
    B --> C["Format with chat template"]
    C --> D["Train and validation split"]
    D --> E["Ready for fine-tuning"]
```

Datasets are usually stored as **JSONL** (one JSON object per line). Getting the
data right is the highest-leverage part of a fine-tuning project - the training
run is the easy part.
