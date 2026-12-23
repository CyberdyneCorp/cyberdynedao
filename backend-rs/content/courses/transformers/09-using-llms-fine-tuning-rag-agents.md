# Using LLMs in practice

You rarely train an LLM from scratch (that costs millions). Instead:

- **Prompting** — the base skill. Give clear instructions, examples
  (*few-shot*), and ask the model to reason step by step. Often enough on its
  own.
- **Fine-tuning** — continue training a pretrained model on your own examples to
  specialise tone, format, or domain. **Instruction tuning** and **RLHF**
  (learning from human preference feedback) are what turn a raw next-token
  predictor into a helpful assistant. Parameter-efficient methods (**LoRA**)
  make this cheap.
- **Retrieval-Augmented Generation (RAG)** — the model's weights are frozen and
  out of date, so **retrieve** relevant documents (via embedding/vector search)
  and put them in the prompt. The model answers grounded in *your* data, with
  citations, and updates the moment your documents do — no retraining.
- **Agents** — give the model **tools** (search, code execution, APIs) and let
  it decide when to call them, observe results, and loop. This turns a text
  generator into a system that can take actions.

This is exactly Cyberdyne's domain — RAG, agents, and fine-tuned models served
as **infrastructure**. You now have the full stack: from a line fit by gradient
descent, through backprop and neural nets, to the Transformer and the LLMs
built on it.
