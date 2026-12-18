# Configure bounded reasoning fallbacks

## Why
OpenAI/Codex reasoning can hit provider quota or account cooldowns during live Changebot review loops. Operators need a deterministic way to keep the primary 5.5 path while falling back to the verified Qwen 3.6 Aspen2 model without ambient auth leakage.

## What Changes
- Add a bounded `reasoning.fallbacks[]` operator config surface.
- Add the `qwen36-local` fallback profile.
- Update live Nickel operator configs to use `openai-codex/gpt-5.5-codex` first and `qwen36-local` as fallback.
- Execute fallback reasoning with an isolated HOME and explicit Aspen2/Ollama-compatible endpoint evidence.
