## Summary

This lesson is a fast, end-to-end walkthrough of fine-tuning your own open-source LLM. Fine-tuning is defined as adjusting a base model's weights to improve performance on specific tasks, and the video argues that a small fine-tuned model can outperform much larger general models on the task you care about. Beyond raw performance, the video frames fine-tuning as a business moat (Y Combinator lists fine-tuned models among its most requested startup categories) and as the mechanism behind private, uncensored, and personalized models.

The practical demo uses Unsloth, an open-source library that supports many model families (GPT OSS, Gemma, Qwen, Phi, Mistral, Llama). The presenter chooses OpenAI's GPT OSS 20B because it is both strong and small enough to run locally. All the work happens in a Google Colab notebook, which provides a free Tesla T4 GPU. The core workflow is a sequence of notebook cells: install dependencies (numpy, transformers, and PyTorch), load the chosen model, add LoRA adapters, prepare a dataset, and then run the training loop.

LoRA adapters are what make this cheap: instead of updating every weight, only a small subset of parameters is actually fine-tuned. For data, the notebook ships with the Hugging Face multilingual-thinking dataset, a reasoning dataset focused on planning and tool calling that teaches agentic behavior. The presenter shows how to swap in your own dataset by pasting its name, and warns about a common error: some datasets contain multiple JSONL files, so you must point the loader at one specific file rather than the whole dataset.

Before training, a cell applies a standardized chat template that converts ShareGPT-style conversations into ChatML, mapping roles like human and GPT onto user and assistant. GPT OSS specifically uses OpenAI's new Harmony response format, which lets the model emit separate channels for chain-of-thought, tool-calling preambles, and regular responses. Training in the demo runs a short 60-step run on the free T4 and takes roughly 10 to 11 minutes; a real full run would uncomment the full-run settings and ideally use a faster GPU like an A100 or a TPU.

Finally the video covers inference and saving. Inference simply means running the finished model to chat with it and compare it against the base model. You can pull GPT OSS locally through Ollama to run it privately, and you can save your fine-tuned model either to your own machine or push it to Hugging Face using your username and secret token, from where it can power a full web app.

## Main ideas

- **Fine-tuning**: Adjusting a base model's weights so a small model beats bigger general models on a specific task.
- **Business moat**: Owning a fine-tuned model is a defensible product that is hard for large labs to replace.
- **Unsloth**: An open-source library that fine-tunes many model families through simple Colab notebook cells.
- **GPT OSS 20B**: The chosen open model, strong yet small enough to run locally.
- **Google Colab plus T4**: A free hosted Jupyter notebook with a free Tesla T4 GPU to run the training code.
- **LoRA adapters**: Only a small fraction of parameters is trained, making fine-tuning fast and cheap.
- **Dataset gotcha**: When a dataset has multiple JSONL files you must load one specific file or it errors.
- **Chat template and Harmony**: ShareGPT data is converted to ChatML, and GPT OSS uses OpenAI Harmony with separate channels.
- **Inference and saving**: Run the model to compare with the base, then save locally or push to Hugging Face.

## Mindmap

```mermaid
mindmap
  root((Fine Tuning LLMs))
    What It Is
      Adjust base model weights
      Improve specific tasks
      Beats bigger models
    Model Choice
      GPT OSS 20B
      GPT OSS 120B
      Runs locally
    Tooling
      Unsloth library
      Google Colab
      Tesla T4 GPU
      PyTorch
    Training Steps
      Install dependencies
      Load model
      Add LoRA adapters
      Prepare dataset
      Run training
    Dataset
      Multilingual thinking data
      Reasoning and tool calling
      Pick one JSONL file
    After Training
      Run inference
      Save locally
      Push to Hugging Face
```