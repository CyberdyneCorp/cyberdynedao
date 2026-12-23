## Summary

This talk from the Google AI Edge team walks through how to run agents and tiny language models directly on device. It frames the AI Edge stack: MediaPipe, the LiteRT LLM harness (that you ship inside your app with a downloaded model), and the LiteRT runtime (formerly TensorFlow Lite), which runs across CPU, GPU, and NPU. That runtime is already built into Android OS and supports over 2.7 billion devices, and it works well beyond Android too.

The speaker draws a key distinction between two ways to add intelligence to a mobile app. System GenAI is pre-installed in the operating system, such as Gemini Nano via AI Core, and is highly optimized and free of extra app size. App GenAI instead ships a model with your app through the LiteRT LLM runtime, giving you far more customization and reach at the cost of more work. Tiny LLMs are defined here as models smaller than a billion parameters, small enough to build into an app.

A large part of the talk covers agent skills on device. A simple skill harness puts the system prompt plus short skill descriptions into the model, and a load-skill tool call pulls in the full skill only on demand. Skills can carry small JavaScript snippets that the app renders, which powered the restaurant roulette and map demos. You can hand-write skills or, more powerfully, use skills to write skills through tools like Gemini CLI. The reference app, Google AI Edge Gallery, is open source on Android and lets you try tiny models, third-party models, and community skills.

The most striking result concerns fine-tuning tiny models. FunctionGemma is a 270 million parameter model based on Gemma 3 that does robust function calling when fine-tuned, running fast even on a legacy Pixel 7 at nearly 2000 tokens per second prefill and 140 decode. On an app-intents task (add calendar, add email), out of the box FunctionGemma scored about 46 percent. By synthetically creating a dataset (using Flash to generate the data) and fine-tuning, accuracy climbed to over 90 percent for eight of the ten functions, with two functions lower.

The speaker closes with Eloquent, a production transcription app built from tiny LLMs: a Gemma 3 based ASR engine chained with a text polishing engine, each only a few hundred million parameters. Together they deliver offline transcription with a personal dictionary and remove filler words like ums and ahs, proving these fine-tuned tiny models work in production.

## Main ideas

- **Tiny LLMs**: Models smaller than a billion parameters, small enough to build directly into your app for custom on-device tasks.
- **AI Edge stack**: MediaPipe, the LiteRT LLM harness, and the LiteRT runtime (formerly TensorFlow Lite) run models on CPU, GPU, or NPU across 2.7 billion-plus devices.
- **System GenAI vs App GenAI**: System GenAI (Gemini Nano via AI Core) is preloaded and free of app size, while App GenAI ships a model in your app for more customization and reach with more work.
- **On-device agent skills**: A simple harness feeds short skill descriptions to the model and loads full skills on demand via a load-skill tool call, with optional JavaScript for in-app UI.
- **Skills writing skills**: Tools like Gemini CLI can author reliable skills, and the open-source Google AI Edge Gallery app lets you load custom and community skills from a URL.
- **FunctionGemma**: A 270 million parameter Gemma 3 based model that does robust function calling when fine-tuned, running fast even on a Pixel 7.
- **Fine-tuning with synthetic data**: The workflow uses Flash to synthetically generate a dataset instead of relying on a system prompt, which is needed as models shrink to a narrow focused task.
- **46 to 90 percent**: Fine-tuning lifted the app-intents success rate from about 46 percent out of the box to over 90 percent for eight of ten functions.
- **Production proof**: Eloquent chains a Gemma 3 ASR engine and a text polishing engine, each a few hundred million parameters, for offline transcription with a personal dictionary.

## Mindmap

```mermaid
mindmap
  root((On-Device Tiny LLMs))
    AI Edge Stack
      MediaPipe
      LiteRT runtime
      CPU GPU NPU
    Model Choices
      System GenAI
      App GenAI
      Gemini Nano
    Agent Skills
      Load skill tool
      JavaScript UI
      AI Edge Gallery
    Fine-Tuning TLMs
      Synthetic data
      FunctionGemma 270M
      46 to 90 percent
    Production Apps
      Eloquent transcription
      Personal dictionary
```