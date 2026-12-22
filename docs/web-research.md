# Web research

Vienna uses [Firecrawl](https://firecrawl.dev) for public web research.

## Setup

1. Create an account at <https://firecrawl.dev> and get an API key.
2. `vienna config` → Firecrawl → paste the key. It's verified with a real
   search and stored in the OS keychain.

## Commands

```bash
vienna research "best coffee shops in Vienna"
vienna research "rust async runtimes comparison" --dumpall
```

In chat: *"Find interesting events this weekend"*, *"Recommend a good
programming course"*, *"What tech news should I read?"*.

## How it works

- `web_search` — Firecrawl `/v1/search`, returns titles + URLs + snippets.
- `scrape_url` — Firecrawl `/v1/scrape`, extracts readable markdown from a
  page (bounded length).

For recommendations, Vienna combines Firecrawl results with your profile
(interests, location, preferences) and calendar availability, then filters
out conflicts. It presents sources with links — it does **not** claim to
book tickets or reservations.

## Privacy

Only your research **query** is sent to Firecrawl. Email bodies, calendar
descriptions, and profile details are never transmitted to Firecrawl.
