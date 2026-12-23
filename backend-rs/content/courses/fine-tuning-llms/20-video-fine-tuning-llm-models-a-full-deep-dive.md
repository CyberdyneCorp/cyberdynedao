## Summary

This lesson is the deep-dive core of the fine-tuning course, mixing theoretical intuition with hands-on Google Colab projects. It opens with quantization, defined as converting weights from a higher memory format to a lower one, for example from 32-bit full precision (FP32) down to FP16 half precision or 8-bit integers. The instructor explains how floating point numbers are stored (sign, exponent, mantissa), why big models like a 70 billion parameter Llama 2 cannot fit in a small GPU or edge device, and how quantization speeds up inference at the cost of some accuracy. He works through the math of symmetric and asymmetric quantization using min-max scaling, a scale factor, and a zero point, calls the squeezing process calibration, and contrasts two modes: post-training quantization (PTQ) versus quantization-aware training (QAT), noting that fine-tuning uses QAT to avoid losing accuracy.

The lesson then teaches LoRA (Low-Rank Adaptation). Full-parameter fine-tuning must update every weight, which is a hardware and cost problem for models with billions of parameters. LoRA instead freezes the pre-trained weights and tracks the weight changes in a separate matrix that is decomposed into two much smaller matrices whose product reconstructs the update. The rank controls how many trainable parameters this costs, and the research equation is the pre-trained weight W0 plus B times A. Typical ranks are 1, 2, or 8 (Microsoft used 8); higher ranks help the model learn more complex behavior. QLoRA is quantized LoRA, which loads the base model in 4-bit precision (NF4) while keeping the fine-tuned adapter weights in 16-bit.

Two practical projects follow. First, Llama 2 7B is fine-tuned on a 1000-row sample of the OpenAssistant Guanaco dataset reformatted into the Llama 2 prompt template, using the accelerate, peft, bitsandbytes, transformers, and trl libraries, QLoRA with rank 64 and alpha 16, 4-bit NF4 loading, and the SFTTrainer. The run takes about 25 minutes and produces an adapter model tested with a text-generation pipeline. Second, the Google Gemma 2B model is loaded with a Hugging Face access token, quantized to 4-bit, and fine-tuned with a LoRA rank of 8 on the Abirate English quotes dataset so it can return the author of a quote.

The lesson also covers the 1-bit LLM research paper (BitNet b1.58), where every weight is ternary (-1, 0, or 1), giving roughly 1.58 bits. Because multiplying by these values is trivial, the matrix multiplication of a Transformer collapses into integer addition, cutting memory, latency, and energy while matching full-precision performance from about 3B parameters, using an absolute-mean quantization function and a BitLinear layer.

Finally the course demonstrates two tooling platforms. Vext is a no-code LLM Ops platform for building RAG and document Q and A pipelines with datasets and smart functions (Google search, Wikipedia, arxiv) exposed through a single API endpoint hit with a Python POST request. Gradient AI is a cloud platform where, with a workspace ID and access token and the python SDK, you create a base model adapter (for example Nous Hermes 2), run inference with complete, and fine-tune on instruction and response samples in a few minutes.

## Main ideas

- **Quantization**: Converting weights from higher precision like FP32 to lower like FP16 or int8 to shrink models for faster inference on limited GPUs and edge devices.
- **Precision formats**: FP32 is full or single precision, FP16 is half precision, and numbers are stored as sign, exponent, and mantissa bits.
- **Symmetric vs asymmetric**: Min-max scaling with a scale factor and a zero point maps a floating range into an integer range, and squeezing values is called calibration.
- **PTQ vs QAT**: Post-training quantization just calibrates a fixed model, while quantization-aware training adds new training data during fine-tuning to preserve accuracy.
- **LoRA**: Freezes pre-trained weights and tracks the update as two small decomposed matrices B and A, so W0 plus BA needs far fewer trainable parameters set by the rank.
- **QLoRA**: Quantized LoRA loads the base model in 4-bit NF4 while keeping fine-tuned adapter weights in 16-bit precision.
- **Fine-tuning stack**: peft, bitsandbytes, transformers, and trl with the SFTTrainer drive supervised fine-tuning of Llama 2 and Google Gemma in Colab.
- **1-bit LLM**: BitNet b1.58 uses ternary weights -1, 0, and 1 so matrix multiplication becomes addition only, slashing memory, latency, and energy.
- **Tooling platforms**: Vext offers no-code RAG pipelines via one API and Gradient AI runs cloud fine-tuning through a python SDK on instruction and response samples.

## Mindmap

```mermaid
mindmap
  root((Fine Tuning LLMs))
    Quantization
      Full and half precision
      Symmetric and asymmetric
      Calibration
      Post training and QAT
    LoRA
      Low rank adaptation
      Matrix decomposition
      Rank hyperparameter
      Tracks weight changes
    QLoRA
      Quantized LoRA
      4 bit NF4
      PEFT adapters
    Practical projects
      Llama 2 fine tuning
      Google Gemma model
      SFT trainer
    One bit LLM
      BitNet ternary weights
      Addition only compute
    Tooling
      Vext no code
      Gradient AI cloud
```