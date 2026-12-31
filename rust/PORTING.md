# Port status: web game 2.3.0 to the Rust app

Done = in the Rust app. Partial = works but simplified or with guessed numbers. Missing = not ported yet.

| Old version | Feature | Status |
|---|---|---|
| 1.5 / 1.0 | Memberships (daily pay, members count), monetization toggles (ads, memberships, Super Thanks) | Done (membership tiers and custom names are missing) |
| 1.0 | Community posts (280 characters, subscriber progress, likes) | Done (the post cooldown and like growth are guesses) |
| 2.3.0 | Boosters, presets, quality breakdown (video, Short, live) | Done (bonus sizes for chapters, tags, pinned comment and end screen are guesses) |
| 2.2.0 | Seasons, studio decor | Done (season reward amounts are guesses) |
| 2.1.x | Skills, weekly rival races | Done |
| 2.1.0 | Arcade: Edit Rush, Creator Quiz | Done (my own question bank and scoring; 3 plays a day each) |
| 2.1.0 | 11 career events | Done (rules copied from the original) |
| 2.0.9 | Animation levels, confetti, balance flash, press effects | Partial (screen slides, fades, balance flash; no confetti or animation levels) |
| 2.0.8 | Play Button awards with bonuses and progress bars | Done |
| 2.0.8 | Prestige tied to daily goals | Partial (prestige points are earned and shown, perks are missing) |
| 2.0.7 | Play streak, honors for 3/7/30/100 days | Done (bonus size every 7 and 30 days is a guess) |
| 2.0.7 / 2.0.1 / 2.0.2 | Dev menu 3, live numbers | Partial (60-command console and quick actions; no Editor, Inspector, Toggles or Perf tabs) |
| 2.0.6 | Honors with tiers, rewards, equip a title | Done for the honors that exist in this version |
| 2.0.6 | 18 new honors (payouts, regulars, jokes, face reveal, brands, dubbing, house, conventions...) | Missing (they depend on missing systems) |
| 2.0.6 | Gear and pay for staff, prestige perks, rebrand at 1M, Hall of Fame | Missing |
| 2.0.6 | Daily challenges | Done (as Today's goals) |
| 2.0.5 | Tutorial with spotlight and auto-completing steps | Partial (7 chapters with rewards, no spotlight) |
| 2.0.4 / 2.0.3 / 1.1 | Updater, banner, version history, changelog | Done (and improved) |
| 2.0.0 | New formats | Done |
| 2.0.0 | Customize tab (title styles, membership names and prices, team names, studio city) | Partial (name, handle, banner, description only) |
| 2.0.0 | Realism: monthly ad payouts with a $100 minimum, policy strikes | Done (rules copied from the original; on by default for new channels, off for older saves) |
| 2.0.0 | Realism: trust meter, topic pivot penalty, series | Missing |
| 2.0.0 | Community: AI regulars, inside jokes, polls, fan hub | Missing |
| 2.0.0 | Industry: shady sponsors, hijacks, network and exclusivity deals, reaction channels, scams | Missing |
| 2.0.0 | Growth: face reveal, dubbing, brands, custom rivals, scenarios, retire as boss | Missing |
| 2.0.0 / 1.2 | AI viewers (OpenRouter, Groq, Mistral, DeepSeek, Together, xAI, Google) | Missing |
| 1.8 | Grouped menus | Done (own layout) |
| 1.7 | Signed saves | Done (new design with slots, backup, tamper checks) |
| 1.7 / 1.6 | Help guide, problem report, accounts, cloud saves, leaderboard (Supabase), friends | Missing |
| 1.6 | Series, mods and VIP fans, membership tiers, chat commands, live events, second channel, legacy mode, staff and offices, feuds, niches, energy, investments, A/B thumbnails, custom topics | Missing |
| 1.5 | Career hub: goals, events, sponsors, rivals, collabs, ideas, merch | Partial (goals, events, collabs, sponsor offers, races; no ideas or merch) |
| 1.5 | Expenses, taxes, ad rate cuts | Missing |
| 1.4 | Layouts (YouTube, Cards, List, Classic), text size, drafts, milestone alerts, sounds | Missing (theme, accent and pure black are done) |
| 1.4 | Live side panel with viewer graph, big chat, pinned Super, jump to latest | Partial (chat and stats, no graph) |
| 1.3 | Settings search, Realtime page | Partial |
| 1.0 to 1.1 | Comments, replies, likes, Super Thanks tips, comment filters, daily bonus | Done (the comment text lists are small; AI replies are missing) |
| 1.0 to 1.1 | Undo delete | Missing |
