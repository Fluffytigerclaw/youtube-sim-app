# YouTube Sim

A YouTube and YouTube Studio simulation game for Android. Start with a phone and a dream, upload videos and Shorts, go live, get monetized, hire a team, survive policy strikes and shady deals, and grow from your first subscriber to a Red Diamond Play Button.

The whole game is one file, [`www/index.html`](www/index.html), wrapped as an Android app with Capacitor.

**Latest changes:** see [CHANGELOG.md](CHANGELOG.md) (also inside the app under Settings, Changelog).

## Install

1. Open the [latest release](../../releases/latest) on your Android phone.
2. Download `YouTube-Sim.apk` and open it. Allow installs from your browser or file manager if asked.
3. That is it. New versions install over the old one and keep your save.

The app checks for updates on its own (when you open it, every 45 seconds while it is open, and when you come back to it). A pop-up shows what changed, and you can pull it down for the full changelog. Tap Later and a small banner stays above the menu.

## What is in the game

| Area | Highlights |
|---|---|
| Making content | Videos in 8 formats, Shorts, live streams, community posts. Production, script and opening options, Short styles, stream types, live preview with expected quality |
| Growth | Algorithm with time-of-day and weekend rhythm, series, trending topics, collabs, rivals, A/B thumbnails, face reveal, dubbing, brand launches |
| Money | Ad payouts every 30 days with a $100 minimum, Supers, memberships with your own tiers and prices, sponsors with negotiation, merch, taxes, expenses, debt |
| Team | Editors, thumbnail artists, community managers, agents, writers. Budget, Standard or Premium pay, and gear you must buy for cheap hires. Offices and a studio city |
| Community | AI viewers (chat and comments), regulars who become superfans or haters, inside jokes, polls, a fan hub |
| Risk and realism | Policy strikes, trust meter, shady sponsors, network contracts, exclusivity deals, hijacks, scam bots, shadowbans, topic pivot penalty, series fatigue |
| Progress | 50+ honors with tiers and rewards, Play Button awards up to Red Diamond, play streak, skills, daily goals, weekly rival races, prestige and Hall of Fame |
| Extras | Arcade mini games, seasonal events that follow the real calendar, studio decor, many career events, scenarios (Shorts only, 100K in 30 days, Redemption arc), retire as final boss |
| Tools | Tutorial with 7 chapters, dev menu (tap the logo), animation and display settings, cloud saves and a leaderboard (optional) |

## AI viewers

Add your own API key in the You tab to get AI chat and comments. Supported: Google AI Studio (Gemini), Vertex AI, OpenAI, Claude, OpenRouter, Groq, Mistral, DeepSeek, Together, xAI, and any OpenAI-style service through the Custom option. Keys stay on your device.

## Project layout

| Path | What it is |
|---|---|
| `www/index.html` | The entire game (HTML, CSS and JavaScript) |
| `changelog.json` | Source of truth for versions. The top entry sets the app version, the update pop-up and the release notes |
| `CHANGELOG.md` | Generated from `changelog.json` by `tools/changelog_md.py` |
| `build.sh` | Builds the Android project and signs the APK |
| `tools/` | Icon and asset patching, changelog generator |
| `resources/` | App icon and splash source images |
| `.github/workflows/build.yml` | Builds on every push to `main` |
| `BACKEND_SETUP.md` | Optional setup for accounts, cloud saves and the leaderboard |

## Building and releasing

Every push to `main` runs the workflow, which builds a signed APK, publishes a GitHub Release with the changelog for that version, and updates the public update feed (`latest.json`) that the app reads.

To ship a change:

1. Edit `www/index.html`.
2. Add a new entry at the top of `changelog.json` (version, title, items). Items starting with `Fixed:` are listed as fixes.
3. Run `python3 tools/changelog_md.py all > CHANGELOG.md`.
4. Push to `main`.

The in-app copy of the changelog lives in `www/index.html` as `window.CHANGELOG`. Keep it in sync with `changelog.json`.

## Saves and fair play

Saves are signed. Edited saves, imports and cloud saves that fail the check are refused, and channels that used cheats cannot join the leaderboard. The dev menu is for testing and experimenting.

## License

All rights reserved unless the repository owner says otherwise.
