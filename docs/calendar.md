# Google Calendar

## Setup

Configure in `vienna config` → Google Calendar. If you already signed in for
Gmail, the same Google account is reused; otherwise you'll do a Google OAuth
flow (browser → localhost callback).

Scopes: `calendar.readonly` (read events) + `calendar.events` (create/update/
delete). Stored refresh token in the OS keychain.

After sign-in, the wizard lists your calendars — pick the default one
(`calendar_id` in config; `primary` works for most people).

## Reading your calendar

```bash
vienna calendar              # next 7 days
vienna calendar --days 30    # next month
vienna calendar --dumpall    # raw JSON
```

In chat: *"What's on my calendar tomorrow?"*, *"Do I have anything this
weekend?"*, *"Find a free slot Tuesday afternoon."*

## Booking events

Vienna can create, modify, and delete Google Calendar events — **always with
your explicit confirmation**. Before writing, it shows:

- title, date, start/end times, time zone, attendees, description, calendar
- any conflicting events it detected

Only after you confirm does it call the API, and it reports the result with
the event's `htmlLink` once Google confirms.

Examples that work:

- *"Schedule a meeting with Alex tomorrow at 2 PM"*
- *"Book a dentist appointment next Friday at 10 AM"*
- *"Move my 3pm to 4pm"* (update flow)
- *"Cancel the dentist appointment"* (delete flow, confirmed first)

Attendees: if the people you name can be resolved to emails, they're added
and Google sends invitations (`sendUpdates=all`).

## Time zones

Set your IANA time zone in `vienna config` or `vienna whoareu`. Natural-language
times ("tomorrow at 2 PM", "next Friday") are interpreted in that zone.
