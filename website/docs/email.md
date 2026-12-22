# Email

Vienna supports **exactly one** email provider: Gmail **or** Outlook.
Configure it in `vienna config`.

## Gmail

- **API**: Gmail REST API (`gmail.readonly` scope)
- **Auth**: Google OAuth (desktop client), refresh token in keychain
- **Capabilities**: list unread, search (`q` syntax), fetch full bodies,
  unread count

Setup: create a Desktop OAuth client in Google Cloud, enable the Gmail API,
add yourself as a test user, then run `vienna config` → Gmail.

## Outlook / Microsoft 365

- **API**: Microsoft Graph (`/me/messages`, `Mail.Read` scope)
- **Auth**: Microsoft identity platform v2.0, public desktop client
- **Capabilities**: list unread, keyword search (`$search`), full bodies,
  unread count

Setup: register an app in Microsoft Entra ID, add `http://localhost`
redirect, grant `Mail.Read`, `Calendars.Read`, `User.Read`, `offline_access`,
then `vienna config` → Outlook.

## Commands

```bash
vienna email               # unread summary
vienna email --limit 25    # more messages
vienna email --dumpall     # raw JSON with sources
```

In chat: *"Summarize my unread emails"*, *"What emails need a response?"*.

## Privacy notes

- Email content goes **only** to your local Ollama model — never to
  Firecrawl or any remote AI.
- Bodies fetched via tools are wrapped as untrusted data for the model.
- Vienna does not store your mailbox; it fetches on demand. `vienna export`
  contains only metadata you generated locally (tasks, profile, chats).
