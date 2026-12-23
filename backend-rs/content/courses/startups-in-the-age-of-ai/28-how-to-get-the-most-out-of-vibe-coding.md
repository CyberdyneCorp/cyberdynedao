# How To Get The Most Out Of Vibe Coding

## Summary
Tom, a YC partner, spent a month vibe coding side projects and found it both remarkably good and a practice you can measurably improve at, much like prompt engineering a year or two ago. The best techniques mirror what a professional software engineer would do. The talk opens with tips from founders in the just-started YC Spring Batch: when an AI IDE loops on a bug, paste the code into the LLM's website directly; run Cursor and Windsurf on the same project in parallel and pick the better front-end iteration; treat AI as a new kind of programming language that needs detailed context; handcraft your own test cases as guardrails before letting the LLM generate code; spend an unreasonable amount of time in a pure LLM scoping the architecture before touching a coding tool; and watch for rabbit holes, stepping back when you find yourself endlessly pasting error messages.

Tom then shares his own advice. Complete beginners should start with Replit or Lovable, though these struggle with backend logic; anyone who has coded before can go straight to Windsurf, Cursor, or Claude Code. Do not dive into code first: write a comprehensive plan in a markdown file, prune it, mark features as too complicated or ideas for later, then implement section by section, checking each works and committing to Git before moving on. Use Git religiously and reset hard rather than letting failed prompts accumulate layers of bad code. Have the LLM write high-level integration tests that simulate clicking through the app, since these catch its habit of changing unrelated logic. LLMs also handle non-coding work: Claude configured his DNS and Heroku hosting, and ChatGPT created a favicon that Claude then resized into six formats with a throwaway script.

For bugs, copy-pasting the error message alone is often enough; for complex ones, ask the LLM for three or four possible causes before writing code, reset after each failed fix, add logging, and switch models, since Claude Sonnet 3.7, OpenAI models, and Gemini each succeed where others fail. Further tips: write instruction files such as Cursor rules, download API docs into a local folder, use the LLM as a teacher, build complex features as standalone reference implementations first, keep files small and modular, and favor established stacks like Ruby on Rails over Rust or Elixir because of richer training data. Screenshots, voice input via Aqua at 140 words per minute, frequent refactoring backed by tests, and constant experimentation with new models round out the playbook.

## Main ideas
- **Vibe coding is a learnable skill** — like prompt engineering a year or two ago, you get measurably better by tinkering and adopting the practices of professional software engineers.
- **Plan before you code** — develop a comprehensive markdown plan with the LLM, prune it, and implement it section by section rather than trying to one-shot the product.
- **Git is your safety net** — reset hard to a clean state after failed attempts instead of letting the LLM pile up layers and layers of bad code.
- **Write high-level integration tests** — simulate a user clicking through the app to catch the LLM's habit of changing unrelated logic.
- **Error messages are powerful prompts** — copy-pasting the error alone is often enough for the AI to identify and fix a bug without any explanation.
- **Switch models when stuck** — Claude Sonnet 3.7, OpenAI models, and Gemini each succeed where the others fail, with Gemini strong at planning and Sonnet at implementation.
- **LLMs go beyond coding** — they configured DNS servers, set up Heroku hosting, and produced favicon assets, acting as DevOps engineer and designer.
- **Small modular files help everyone** — clear API boundaries and modular architecture make codebases easier for both humans and LLMs to change safely.
- **Pick well-documented stacks** — Ruby on Rails performed impressively thanks to 20 years of consistent conventions and training data, unlike Rust or Elixir.
- **Use screenshots and voice** — pasting UI screenshots and dictating instructions through Aqua at 140 words per minute doubles input speed.

## Mindmap
```mermaid
mindmap
  root((Vibe Coding))
    Getting Started
      Replit or Lovable beginners
      Cursor Windsurf Claude Code
      Plan in markdown first
      Implement section by section
    Version Control
      Use Git religiously
      Reset after failed attempts
      Avoid layered bad code
    Testing
      High level integration tests
      Catch unrelated regressions
      Handcraft test cases
    Debugging
      Paste error messages
      Ask for possible causes
      Add logging
      Switch models
    Workflow Boosters
      Instruction files for agents
      Local documentation folders
      Screenshots and voice input
      LLM as teacher
    Architecture
      Small modular files
      Clean reference implementations
      Established frameworks like Rails
```
