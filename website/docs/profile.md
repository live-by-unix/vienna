# Personal profile — `vienna whoareu`

Your profile is how Vienna knows *you*. It lives in the local SQLite database
and is injected into the agent's system context — never sent anywhere except
to your local model.

## Fields

| Field | Purpose |
|---|---|
| `name` | How Vienna addresses you |
| `location` | City/region — powers "near me" recommendations |
| `timezone` | IANA zone for scheduling |
| `occupation` | Work/study context |
| `interests` | Topics Vienna should weigh in recommendations |
| `hobbies` | Activity preferences |
| `preferences` | General activity tastes |
| `food` | Dietary preferences |
| `schedule` | Availability patterns (e.g. "no meetings before 10") |
| `communication` | Style preferences (brief/detailed, formal/casual) |
| `notes` | Anything else |

Custom fields are supported too.

## Commands

```bash
vienna whoareu              # interactive editor
vienna whoareu --dumpall    # print profile as JSON
```

In the editor: `e` edit a field, `d` delete, `x` export to
`vienna-profile.json`, `r` reset everything, `q` quit.

## Privacy

- Stored only in `vienna.db` on your machine.
- Included in prompts **to your local Ollama model only**.
- Never sent to Firecrawl, email providers, or calendar APIs.
- `vienna export` includes it; `vienna logout`/wipe paths can remove it.
