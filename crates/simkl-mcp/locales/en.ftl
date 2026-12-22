### The words on simkl-mcp's web pages, in English.
###
### To add a language, copy this file to `<language tag>.ftl` (`de.ftl`,
### `pt-BR.ftl`) and translate what follows each `=`. Messages you leave out
### are shown in English. Syntax: https://projectfluent.org/fluent/guide/

language-name = english
# Open Graph's name for the language, with a territory: https://ogp.me/#optional
og-locale = en_US
# xwx.cat in this language, if it has it. Leave it out otherwise.
home-url = https://xwx.cat/

## Every page

to-light = Switch to light mode
to-dark = Switch to dark mode

## Landing page

title = Simkl MCP · your Simkl library in Claude
description = Your Simkl watchlist, history and ratings, in Claude.
# What the link-preview image shows, for people who can't see it.
image-alt = Simkl MCP in Claude: asked whether Whiplash was watched, it shows the title card, marked completed and rated 10

connect-heading = Use it from Claude
connect = Add it as a custom connector in Claude and sign in with Simkl when asked.

copy = Copy
copy-label = Copy Simkl MCP address
copied = Copied
copied-status = Copied Simkl MCP address
copy-failed = Copy failed
copy-failed-status = Could not copy: select the address and copy it instead

read-heading = What it can read
tool-search = Movies, shows and anime by name
tool-get_title = Details, related titles and your status
tool-get_episodes = Episodes, with what you've watched
tool-trending = What's popular right now
tool-calendar = What airs or releases soon
tool-get_library = Your library, with progress and ratings
tool-up_next = The next episode of what you're watching
tool-get_stats = Time spent and counts by status

write-heading = What it can change
write-note = Only after you allow it to.
tool-set_status = Watching, planned, on hold, completed or dropped
tool-mark_watched = Record a watch, with a memo if you like
tool-unmark_watched = Remove a watch
tool-rate = Rate a title from 1 to 10
tool-unrate = Clear a rating

self-host-heading = Run your own
self-host = It's one Rust binary and a SQLite file. You need your own Simkl app.
self-host-link = Self-hosting guide

## Sign-in page. $client is the app that wants access, such as Claude, and
## $host is where the user goes afterwards, such as claude.ai.

consent-title = Connect to Simkl
consent-heading = { $client } wants to use your Simkl account
consent-next-step = Simkl asks you to sign in next, then sends you back to { $host }.
consent-read = Read your library
consent-read-detail = Watchlist, history, ratings and stats
consent-write = Change your library
consent-write-detail = Mark watched, rate, set status
consent-deny = Deny
consent-allow = Continue to Simkl
consent-footnote = client { $client } · returns to { $host }

## A sign-in that can't go on

failed-title = Sign-in failed
failed-expired = This sign-in has expired. Start again from your app.
failed-simkl = Signing in with Simkl failed. Start again from your app.
failed-write-not-granted = Simkl did not grant write access. Start again from your app.
failed-internal = Something went wrong. Start again from your app.
