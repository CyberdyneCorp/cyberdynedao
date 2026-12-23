# What fine-tuning is and why it matters

A modern language model is built in two stages. **Pretraining** runs
self-supervised next-token prediction over a huge text corpus - this is the
expensive step that gives the model general language ability. **Fine-tuning**
then continues training on a much smaller, curated dataset to adapt the model
to a specific task, domain, or style.

You almost never train from scratch. You start from a **base model** (raw
next-token predictor) or an **instruct model** (already tuned to follow
instructions) and nudge its weights with your data.

**When to fine-tune** and when not to:

- **Prompting** - change behavior with instructions only. Free and instant. Try this first.
- **Retrieval augmented generation (RAG)** - inject facts at inference time. Best when the need is fresh knowledge.
- **Fine-tuning** - change the weights. Best for a consistent style, a narrow task, a format the model keeps getting wrong, or to make a small model behave like a bigger one.

The rule of thumb: fine-tuning teaches **behavior and form**, not fresh
**facts**. For changing facts, prefer RAG.

```mermaid
graph LR
    A["Pretraining on huge corpus"] --> B["Base model"]
    B --> C["Fine-tuning on your data"]
    C --> D["Adapted model"]
    B --> E["Prompting only"]
    B --> F["RAG at inference"]
```

Fine-tuning matters because it turns a general model into a reliable specialist
you own and control - often a small model that is cheaper to run than calling a
giant hosted one.
