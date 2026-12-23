# Evaluating and deploying fine-tuned models

Training loss going down is necessary but not sufficient. You must check the
model on data it never trained on.

**Watch for overfitting.** If training loss keeps falling while **validation**
loss starts rising, the model is memorizing the training set instead of
generalizing. Stop early, add data, or reduce how long or how hard you train.

**Evaluate the behavior, not just the loss.** Run the model on a held-out set
and judge the actual outputs - exact-match or task metrics where you can, and
human or model-graded review for open-ended tasks.

**Deploying a LoRA fine-tune** has two options:

- **Ship the adapter** next to the base model and load both at runtime (tiny, swappable).
- **Merge** the adapter into the base weights to get a single standalone model.

```python
merged = model.merge_and_unload()          # fold LoRA into the base weights
merged.save_pretrained("my-finetuned-llm")  # one standalone model
```

For efficient serving you often **quantize** the merged model (for example to
**GGUF** for `llama.cpp`, or serve with **vLLM**), trading a little quality for
much lower memory and higher throughput.

```mermaid
graph LR
    A["Fine-tuned adapter"] --> B["Evaluate on held-out set"]
    B --> C["Merge into base or keep adapter"]
    C --> D["Quantize"]
    D --> E["Serve"]
```

A fine-tune is only done when it measurably beats the base model on **your**
task and runs within **your** budget - evaluation and deployment are part of the
job, not an afterthought.
