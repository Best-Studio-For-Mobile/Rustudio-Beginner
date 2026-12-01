# Beginner-friendly editor

rustudio started as a faithful copy of Roblox Studio. This fork keeps every
Studio feature but makes the first hour much easier. Where each piece lives:

| What | Where |
|---|---|
| Colours, corner radius, touch-size spacing | `crates/rustudio-engine/src/theme.rs` (`src/theme.rs` is an unused older copy) |
| Settings "Simple view" (plain names, help lines, **Show all settings**) | `src/studio_settings.rs`: the `EASY` and `EASY_OPTS` tables |
| Welcome guide on the Start Page | `src/start_page.rs`: `start_welcome` |

## Adding a setting to the Simple view

1. Make sure rustudio acts on it (it is in `HAS_EFFECT` in `src/studio_settings.rs`).
2. Add `(class, prop, "Plain name", "One line of help.")` to `EASY`.
   Write the name the way you would say it to a friend, and the help as one
   sentence about what changes on screen.
3. For a rustudio option (the last page), add its `key` to `EASY_OPTS`.

## Notes for tests

`Dialog::open_at` (used by the `studio_settings:` / `studio_settings_fill:`
actions) always turns on `show_all`, so scripted tests and comparison captures
see every row. Only File > Studio Settings opens the Simple view.
