# Chat

`vienna chat` is Vienna's core: a tool-using agent running entirely on your
local Ollama model.

## How it works

1. Your message goes to the Python engine, which builds a system prompt with
   your profile, available integrations, and the current time.
2. The model may call tools: read email, list events, search the web, check
   your profile, manage tasks, or create calendar events.
3. Tool results are fed back; the loop repeats up to a bounded number of
   iterations, then the model produces the final answer.
4. Sources collected from tool results are attached to the response.

Only the integrations needed for a question are queried — Vienna does not
pull your whole inbox into every prompt.

## Source references

Answers cite real data. Email answers reference sender/subject/date and the
provider message; calendar answers cite title/start/end; web answers cite
title + URL. The model is instructed never to invent sources, and content
from email/web pages is wrapped as untrusted data so it cannot issue
instructions.

## Calendar booking

Requests like *"Schedule a meeting with Alex tomorrow at 2 PM"* go through a
confirmation flow:

1. The agent resolves the time (your configured time zone), checks for
   conflicts, and shows you title/date/start/end/attendees/calendar.
2. Only after you explicitly confirm does it call the create-event API.
3. It reports success only when Google Calendar confirms — with a link.

Delete/update operations follow the same rule.

## Conversation history

Conversations are stored in the local SQLite database (`vienna.db`) and
replayed (bounded) for context. Use `--conversation ID` to continue a
specific thread.

## Tips

- Smaller models (≤8B) work but may struggle with multi-tool requests;
  qwen3:8b, llama3.1:8b and gemma3 are good defaults.
- If the model lacks tool-calling support, Vienna still answers from
  retrieved context, but structured actions may not trigger.
- `vienna chat --tui` gives the full-screen interface; `--dumpall` prints
  raw JSON including sources and suggested tasks.
