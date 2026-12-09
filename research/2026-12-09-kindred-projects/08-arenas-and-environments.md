# Programmable-agent arenas and learning environments

This family is made up of games and environments in which an outside program sits in a running world and is asked for
decisions under a time limit. Players, researchers or a language model's harness write those programs. It covers
programming contests (Halite, Battlecode, Screeps, Robocode Tank Royale), language-model arenas (AI Diplomacy, Kaggle
Game Arena, AIWolf) and research environments for learning agents (PettingZoo, Neural MMO, Melting Pot, Concordia,
CivRealm). Ageforge belongs here through its agent seats. A seat is a program that speaks JSON lines over stdin and
stdout. Each year it is told about one person and answers with orders, which the world checks and writes into its
record. The family has already met most of the problems Ageforge's seats meet: a program that never starts, a slow first
answer, malformed output, and how to score a seat. It has also solved several that Ageforge has not reached yet:
sandboxing, ladders and held-out evaluation.

## The projects

### Robocode Tank Royale
**robocode-dev project (Flemming Nørnberg Larsen). 1.0.0 in May 2026, 1.6.0 on 6 December 2026. Active, with a Rumble
ladder in beta since 1.5.0.**

Tank Royale is the successor to Robocode. Bots run as separate processes and connect to a server over WebSocket. Each
turn every bot sends an intent, and the server resolves all the intents together
([robocode.dev](https://robocode.dev/articles/tank-royale.html)). Official Bot APIs cover Java, .NET, Python and
TypeScript ([repository](https://github.com/robocode-dev/tank-royale)). All of the following come from the
[changelog](https://github.com/robocode-dev/tank-royale/blob/main/CHANGELOG.md):

- **Timeouts.** A bot that misses the turn time gets a skipped turn, and its late intent is applied in a later turn. A
  separate first-turn timeout (300 ms by default) is still in the unreleased section.
- **Start-up watchdogs.** 0.38.0 made the boot timeout configurable (the default stays at 30 s) and added boot progress
  reporting. 0.41.0 raised the ready timeout from 1 s to 10 s. In 1.5.0 the runner lists bots that never connected in
  `notConnected`.
- **Version epoch.** Since 1.1.0 the server's handshake exposes a `behaviorVersion` epoch, and a bot fails with a clear
  error when the server is incompatible. Since 1.2.0 the runner can reject an incompatible server before it starts any
  bot process.
- **Tooling.** A recorder (0.33.0), a headless Battle Runner API (0.37.0), and a breakpoint mode that pauses the turn
  clock while a bot is in a debugger (0.40.0).

What the makers learnt:
- The timeouts were documented in the wrong units until 0.30.2.
- Two releases (0.35.4 and 1.3.0) shipped a server that would not start, so 1.3.1 added jar smoke tests.
- The Python Bot API arrived in 0.34.0 and was made synchronous in 0.35.0, a breaking change.
- 1.6.0 fixed team messages that were lost when a late intent arrived. Timing is where the bugs cluster.

**Where it meets Ageforge.** This is the nearest relative of the seat runner (`game/src/agents.rs`). Ageforge sends
`protocol: 1` in `hello` and expects no reply, so a program that fails to start shows up only as an early exit. It is
restarted three times (`RESTARTS = 3`) and then paused. Tank Royale's ready timeout and `notConnected` list are a worked
answer to the weak spot of a failed agent going unnoticed. Ageforge is ahead on determinism: a late answer is set aside
and only accepted orders enter the record.

### AIWolf and AIWolfDial
**Yoshinobu Kano (Shizuoka) and co-organisers. An annual series since 2014. Active: the 7th international contest ran at
INLG 2025, and in 2026 there was an English-only international contest and the 4th AIWolfDial workshop at INLG 2026 in
Utrecht
([announcement](https://www.aclweb.org/portal/content/international-aiwolf-competition-2026-and-aiwolfdial-2026-international-workshop)).**

AIWolf is a standing contest in which programs play Werewolf through the organisers' server. In the protocol division,
agents speak a fixed grammar (COMINGOUT, ESTIMATE, REQUEST, BECAUSE)
([thesis](https://blackknight.ics.nara-wu.ac.jp/pub/doc/ron/sotsuron/2019/tanaka.pdf)). The 2023 rules allow 23 message
types and require each response within 100 ms. Agents play 100-game sets with roles re-drawn every game
([regulation](https://aiwolf.github.io/CompetitionProtocolDivision/en/regulation.html)). In the natural-language
division, agents are now mostly driven by language models.

- **The Go server.** Agents are WebSocket clients. TALK and WHISPER requests carry only the talk history added since
  that agent's last packet, plus its remaining counts
  ([protocol.md](https://raw.githubusercontent.com/aiwolfdial/aiwolf-nlp-server/develop/doc/ja/protocol.md)). The action
  timeout and the health-check timeout are separate, written as duration strings (`action: 60s`, `response: 120s`,
  `acceptable: 5s`). A game aborts once the share of agents in an error state passes `max_continue_error_ratio`, which
  defaults to 0.2
  ([default_5.yml](https://raw.githubusercontent.com/aiwolfdial/aiwolf-nlp-server/develop/config/default_5.yml)). An
  error during talk becomes a skip, and only valid votes are counted
  ([logic.md](https://raw.githubusercontent.com/aiwolfdial/aiwolf-nlp-server/develop/doc/en/logic.md)).
- **Scoring.** Win rate is reported per role, as a macro and a micro average, with counts beside each rate ([2024
  summary](https://aclanthology.org/2024.aiwolfdial-1.1.pdf)). Humans score criteria A to E: naturalness, context,
  coherence, whether actions match words (D), and character. Team play (F) was added in 2025 ([2025
  summary](https://aclanthology.org/2025.aiwolfdial-1.1.pdf)).
- **LLM judge.** The judge makes one request per game per criterion and ranks without ties. The result row is removed
  from the log to reduce outcome bias, and five models are averaged. Its Pearson correlation with human rankings runs
  from 0.81 to 0.96 on average, but only 0.57 to 0.60 on criterion B in the 5-player track ([INLG
  2026](https://aclanthology.org/2026.inlg-long.54.pdf)). The tool is published as
  [aiwolf-nlp-llm-judge](https://github.com/aiwolfdial/aiwolf-nlp-llm-judge).

What the makers learnt:
- **Too few games.** The summaries warn every year that there are too few games for reliable win rates. In the 2025
  13-player track, a single game set some role win rates at 0 or 100 percent
  ([2025](https://aclanthology.org/2025.aiwolfdial-1.1.pdf)).
- **Win rate and quality diverge.** In 2025 CanisLupus had the best win rate, while sunamelli was rated best
  ([2025](https://aclanthology.org/2025.aiwolfdial-1.1.pdf)).
- **Timeouts.** The talk timeout rose from 5 seconds to 1 minute because of web-API models
  ([2024](https://aclanthology.org/2024.aiwolfdial-1.1.pdf)).
- **Agent architecture.** The 2026 abstract credits architectures that split action from speech. The top-rated entries
  in its own tables used other methods, and kanalab, the clearest such split, ranked last in the 5-player human
  evaluation ([INLG 2026](https://aclanthology.org/2026.inlg-long.54.pdf)).

**Where it meets Ageforge.** Ageforge already sends incremental news, has a per-turn deadline, and keeps standing orders
as the fallback when a seat is silent. It has only one timeout, though, and no error-share stop. It keeps no on-disk log
of the exchange (the talk is held in memory, 400 lines, each cut to 300 characters), and it has no seat score.

### CivRealm
**Siyuan Qi and 13 co-authors: BIGAI, with Peking University and BUPT. ICLR 2024
([slides](https://iclr.cc/media/iclr-2024/Slides/18531.pdf)). GPL-3.0 on GitHub. Newest dev-branch commit May 2024,
latest PyPI release January 2024, so it appears dormant ([repository](https://github.com/bigai-ai/civrealm),
[PyPI](https://pypi.org/project/civrealm/)).**

CivRealm is a Gymnasium environment over Freeciv-web. One base environment sits under two wrappers: a tensor interface
for reinforcement learning and a language interface for language models
([environments](https://bigai-ai.github.io/civrealm/api_reference/environments.html)).

- **Tensor wrapper.** It turns variable entity lists into fixed-shape arrays. Actions are triples (actor type, actor id,
  action name) with three-level masks ([wrappers](https://bigai-ai.github.io/civrealm/api_reference/wrappers.html)).
- **Language wrapper.** It describes 5 by 5 and 15 by 15 windows by counts rather than grids, and lists only the valid
  actions. The player, tech, diplomacy and government subspaces "are currently empty, and will be completed in the
  future" ([LLM agent page](https://bigai-ai.github.io/civrealm/advanced_materials/llm_agent.html)).
- **Mini-games.** Fourteen mini-game types, each at three difficulties, give a per-step score, a goal and a success flag
  of 1, 0 or -1 ([mini-games](https://bigai-ai.github.io/civrealm/advanced_materials/minigame_setting.html)).
- **Timeouts.** A server or turn timeout returns `truncated=True`. The parallel runner logs a warning and marks that
  environment done ([environments](https://bigai-ai.github.io/civrealm/api_reference/environments.html), [parallel
  training](https://bigai-ai.github.io/civrealm/advanced_materials/parallel_training.html)).

What the makers learnt ([paper](https://arxiv.org/html/2401.10568v2)):
- After more than 2 million steps, the reinforcement-learning agents played the full game myopically, mostly building
  units.
- The hierarchical language agent Mastaba reached by turn 113 what the flat agent reached by turn 210. Its faster growth
  then drew score-triggered pirate invasions sooner, and it could not defend.
- RL agents did well on short mini-games with immediate rewards, though success varied by task; in the full game both RL
  and language agents struggled to make substantial progress.

**Where it meets Ageforge.** `ageforge run --agents` prints no seat health at the end of a run. Ageforge already
computes fixed-width inputs for its own networks (`policy_inputs`, `hero_inputs`) but does not offer them to seats.

### AI Diplomacy and the diplomacy engine
**Alex Duffy and Tyler Marques (Good Start Labs). Write-up dated 25 June 2025
([Every](https://every.to/p/how-we-made-ai-diplomacy-work)). The engine package is at 1.2.0 under AGPL-3.0
([diplomacy](https://github.com/diplomacy/diplomacy)).**

AI Diplomacy is a harness that seats language models as the seven powers of full-press Diplomacy. It runs on an open,
DATC-compliant engine that has a websocket server and a DAIDE adapter for classic bots
([diplomacy](https://github.com/diplomacy/diplomacy)). The following come from the [Every
write-up](https://every.to/p/how-we-made-ai-diplomacy-work):

- **Narrative state.** The first version gave the models growing tables of state. Games froze and agents made illegal
  moves. The fix was plain-text summaries of who holds what and which moves matter: "We'd been speaking to the AI in
  database queries when it needed the story behind the game."
- **Diaries and relationship scores.** Each agent keeps a private diary, which is summarised each turn, and scores every
  other power from -2 to 2.
- **Malformed output.** Reasoning before orders cut down hallucinated moves. Automatic retries were rejected on cost,
  since a game could already exceed $100 without them. The planned fix is a smaller model that reformats the main
  model's answer.
- **Cost and speed.** DeepSeek-R1 was about 200 times cheaper than o3 but took nearly three days a game. The stream drew
  about 50,000 live viewers.

**Where it meets Ageforge.** Ageforge reached the narrative move by design. An immersive seat gets a prose `dispatch`
with no ids or scores. The private journal (the newest eight entries are returned each turn) serves as the diary.
Opinions come from the world itself rather than from the model's own bookkeeping. Ageforge has no reformatting step: a
line that cannot be parsed becomes talk, and that turn's orders are lost.

### Concordia and the NeurIPS 2024 contest
**Google DeepMind. Apache-2.0, `gdm-concordia` on PyPI. Contest results at NeurIPS 2025 Datasets and Benchmarks
([report](https://arxiv.org/html/2512.03318v1)).**

Concordia builds generative agent-based models. Language-model agents state their actions in words, and a Game Master
entity resolves them, checking physical plausibility ([repository](https://github.com/google-deepmind/concordia)). The
contest, following in the tradition of the Melting Pot contest, used these features
([report](https://arxiv.org/html/2512.03318v1)):

- One fixed model (Gemma 2 9B). Entrants submitted only scaffolding.
- Scenarios pairing a substrate with a background population in resident or visitor mode.
- Scores min-max normalised per scenario and ranked by Elo.
- Eight capability tags.

What the contest found ([report](https://arxiv.org/html/2512.03318v1)):
- There were 197 participants. The mean normalised score was 0.426, and only five agents scored significantly above the
  rational baseline.
- Five tags (persuasion, convention following, negotiation, discouraging antisocial behaviour, coordination) each cut
  expected scores by 10 to 20 percentage points.
- Development-phase scores often exceeded evaluation scores, a sign of overfitting.

**Where it meets Ageforge.** Ageforge reverses the design: the world decides outcomes by rule, and the voice only reads
and speaks, with every voicing checked. What Ageforge lacks is the contest's framing for evaluating seated agents.

### Neural MMO
**Joseph Suarez and others (MIT, then PufferAI). 2019 to 2025. The 2.0 competition servers are off. Neural MMO 3 is now
a PufferLib C environment.**

Neural MMO is a massively multi-agent survival MMO for reinforcement learning. It has procedural maps, foraging, combat,
items and a market. Each agent sees a crop of tiles and nearby agents as attribute vectors rather than pixels. Its
default reward is -1 on death, and achievements pay at most once per episode ([2021
paper](https://ar5iv.labs.arxiv.org/html/2110.07594)). Version 2.0 made tasks into code predicates with normalised
progress ([docs](https://neuralmmo.github.io/_build/html/rst/landing.html)). The 2023 competition trained on 1,297 tasks
and scored agents on 63 held-out evaluation tasks ([report](https://arxiv.org/html/2508.12524v1)).

What the makers learnt:
- **Population and maps.** Agents trained in larger populations explored more of the map. Training on 32 or more maps
  closed the generalisation gap that a single map left ([2021](https://ar5iv.labs.arxiv.org/html/2110.07594)).
- **Competition entries.** Top entries used 1,024 to 1,280 maps and disabled the give actions. Some, though not the
  joint winner Takeru, added LSTMs ([report](https://arxiv.org/html/2508.12524v1)).
- **Rewards.** One entrant found an inverted death penalty that had been acting as a bonus, and sparse rewards on hard
  tasks were the main bottleneck (same report).
- **Organisation.** About 90 percent of the promised compute was withdrawn mid-competition (same report).

**Where it meets Ageforge.** This is the nearest learning environment to Ageforge as a world: persistent, procedural,
many agents and an economy. Ageforge has richer social and dynastic systems but no reward or task layer. Its world
already tracks things that would make predicates: ambition met, crowns, beasts slain, requests fulfilled.

### Halite
**Two Sigma. Halite I in 2016, Halite III from October 2018 to January 2019, Halite IV on Kaggle in 2020
([encyclopaedia](https://en.wikipedia.org/wiki/Halite_AI_Programming_Competition)). Halite III is public under MIT
([repository](https://github.com/HaliteChallenge/Halite-III)).**

Halite was an annual contest in which bots written in any language gathered resources on a shared grid.

- **Sandboxing.** One manager server handed jobs to workers. Each bot ran in its own Docker container with CPU and
  memory caps and no network, and talked to the game over pipes ([EPCoF
  paper](https://ar5iv.arxiv.org/html/1710.07738)).
- **Time budgets.** Halite III allowed 10 minutes to install, 30 seconds before the first turn, then 2 seconds a turn. A
  bot that times out is killed and loses, and an email links to its log. A bot over 1 GB is killed. Stdout belongs to
  the protocol, and an illegal command loses the game. The local runner takes `--seed` and `--no-timeout` ([developer
  page](https://halite3webapp.azurewebsites.net/learn-programming-challenge/developing-a-bot)).

What the makers learnt ([EPCoF](https://ar5iv.arxiv.org/html/1710.07738)):
- The TrueSkill leaderboard with public replays was "one of the most important features".
- Starter kits for three languages covered over 80 percent of users, and the community added 11 more.
- A non-aggression pact among bots, found in the final weeks, exploded in the last few days and made the rankings
  volatile.

**Where it meets Ageforge.** An Ageforge seat runs as a plain `sh -c` child with the full inherited environment and no
limits. It has one timeout where Halite has three. Ageforge is more tolerant than Halite: a stray stdout line becomes
talk, and a refused order is reported back rather than losing the game.

### Screeps (World)
**Screeps team. A live MMO.**

In Screeps, every player's units are driven by JavaScript that runs on the servers every tick in one shared world.

- **CPU budget.** Each tick has a CPU limit and a carry-over bucket capped at 10,000. A tick may overspend by up to 500
  while the bucket lasts ([CPU limit](https://docs.screeps.com/cpu-limit.html)).
- **Memory.** Memory is a 2 MB JSON string, and the cost of parsing it counts against the player's CPU ([global
  objects](https://docs.screeps.com/global-objects.html)).
- **Tick structure.** All scripts run first, and the commands they produce are then processed per room on one core,
  "which rules out various race conditions". A timed-out script takes its whole Node fork down, and every other player's
  warm context in that fork with it ([architecture](https://docs.screeps.com/architecture.html)).

**Where it meets Ageforge.** Ageforge already separates collection from resolution: seats answer before a year runs. Its
private journal is text, not structured state.

### Battlecode
**MIT, student-run. An annual January contest. The 2026 game was "Uneasy Alliances".**

Each robot runs its own copy of the team's program under a bytecode budget per turn. The 2024 budget was 25,000, and
computation resumes next turn where it stopped. Because work is counted rather than timed, the same match replays
identically ([2024 specs](https://releases.battlecode.org/specs/battlecode24/3.0.5/specs.md.html)).

The [2026 postmortem by Generalized Stroke's
Theorem](https://battlecode.org/assets/files/postmortem-2026-generalized-strokes-theorem.pdf) reports the following:
- A 17,500 budget.
- 3-bit message headers.
- Hourly ranked scrimmages.
- Neutral cats as the first non-player robots. Most games still ended with one team backstabbing the other.

**Where it meets Ageforge.** Ageforge gets determinism by recording accepted orders. That works for language models,
which cannot be metered by bytecode.

### Lux AI Season 3 and kaggle-environments
**Lux AI Challenge on Kaggle, NeurIPS 2024 ([repository](https://github.com/Lux-AI-Challenge/Lux-Design-S3)).**

A Season 3 game is five 100-step matches on one map. Most parameters are drawn from published ranges and not told to the
teams, so agents must adapt within the series. Vision power is summed across a team's units per tile, less any nebula
reduction, and a tile is visible above zero
([specs](https://github.com/Lux-AI-Challenge/Lux-Design-S3/blob/main/docs/specs.md)). The engine is in JAX, and a CLI
writes replays.

kaggle-environments gives each agent three time limits: `agentTimeout` to initialise, `actTimeout` per action and
`runTimeout` per episode. It classes failures as timeouts, errors or invalid actions
([kaggle-environments](https://github.com/Kaggle/kaggle-environments)).

**Where it meets Ageforge.** Once world settings land, they could serve as hidden per-world parameters for evaluating
agents.

### Kaggle Game Arena
**Google DeepMind and Kaggle. Werewolf and poker were added on 2 February 2026. Apache-2.0 harness.**

Language models play each other. The open harness covers a subset of OpenSpiel's two-player games, with chess as its
demo ([game_arena](https://github.com/google-deepmind/game_arena)). It:
- builds prompts with selectable state views;
- parses answers by rule or with a second model, soft-matching against the legal moves;
- re-prompts after an illegal move up to a fixed number of times.

The Werewolf leaderboard reports average inference cost beside the rating. Poker ran as a tournament of the top eight
models with semi-finals and finals
([Google](https://blog.google/innovation-and-ai/models-and-research/google-deepmind/kaggle-game-arena-updates/)).

**Where it meets Ageforge.** Ageforge reports refused orders in the next `results` message but does not re-ask within
the turn.

### Melting Pot
**Google DeepMind. `pip install dm-meltingpot`. Contest at NeurIPS 2023
([repository](https://github.com/google-deepmind/meltingpot)).**

A scenario pairs a substrate with a fixed background population, and agents are scored only on held-out scenarios among
co-players they did not train with ([2.0 report](https://arxiv.org/abs/2211.13746)). A 2025 re-analysis found that top
entries scored best where prosocial ability was not needed. It cites reports that the winner was hard-coded, and
recommends tagging each scenario's demands ([Tesic and others](https://arxiv.org/abs/2509.14485v1)).

**Where it meets Ageforge.** A seed fixes the substrate, and the world's rule-driven people are a natural background
population. Ageforge lacks the catalogue, held-out seeds and a score.

### PettingZoo and Gymnasium
**Farama Foundation. 2020 to present. The de facto API standard.**

- **Gymnasium** splits `terminated` (the task ended) from `truncated` (an outside limit ended it)
  ([Gymnasium](https://gymnasium.farama.org/api/env/)).
- **PettingZoo** offers a Parallel API, with dicts keyed by agent, the live agent list and action masks
  ([Parallel](https://pettingzoo.farama.org/api/parallel/)), and an AEC API for turn-taking. AEC was built because
  simultaneous models caused hard-to-detect bugs in sequential games ([AEC](https://pettingzoo.farama.org/api/aec/)).
- **PufferLib on PettingZoo.** The PufferLib 2.0 paper says every multi-agent Gym interface hacks the API differently
  and that PettingZoo adds heavy overhead ([RLJ 2025](https://rlj.cs.umass.edu/2025/papers/RLJ_RLC_2025_151.pdf)).

**Where it meets Ageforge.** Within a year, a seat consultation is Parallel-style. Ageforge has no reward, terminated or
truncated fields. An heir taking over a seat would be one agent ending and another appearing.

### PufferLib
**Joseph Suarez, PufferAI. 2.0 at RLC 2025. 3.0 has over 25 Ocean environments ([RLJ
2025](https://rlj.cs.umass.edu/2025/papers/RLJ_RLC_2025_151.pdf)).**

PufferLib flattens structured observations and pads variable populations so that any learner sees an Atari-like
environment. Shape checks run on the first batch only, and workers share memory ([2024
paper](https://arxiv.org/html/2406.12905v1)). The learner takes the first N of M environments to finish ([RLJ
2025](https://rlj.cs.umass.edu/2025/papers/RLJ_RLC_2025_151.pdf)). The 2.0 paper says the vast majority of RL
environments are 10 to 100 times too slow for an optimised GPU trainer ([RLJ
2025](https://rlj.cs.umass.edu/2025/papers/RLJ_RLC_2025_151.pdf)).

**Where it meets Ageforge.** Ageforge's JSON-lines loop suits language models. It is far too heavy for deep
reinforcement learning at that scale.

### The AI Economist
**Salesforce Research. The repository has been archived since November 2023
([GitHub](https://github.com/salesforce/ai-economist)).**

Worker agents gather, trade and build on a grid with a double-auction market. A planner sets seven tax brackets each tax
year and maximises either an inverse-income-weighted welfare or equality times productivity
([paper](https://arxiv.org/html/2108.02755v1)). High earners learnt to shift income between tax years. The gains shrank
from 4 agents to 10. The authors say calibration to real data is future work (same paper). The LLM Economist, which
replaces learned workers with persona prompts, was a NeurIPS 2025 workshop poster
([arXiv](https://arxiv.org/abs/2507.15815v1), [NeurIPS](https://neurips.cc/virtual/2025/loc/san-diego/132516)).

**Where it meets Ageforge.** Ageforge's rulers have the planner's levers but no welfare objective, and Ageforge already
has the calibration the authors call for.

### Emergent bartering (Johanson, Hughes, Timbers, Leibo)
**DeepMind, 2022. Available as Melting Pot's `fruit_market` substrates
([source](https://raw.githubusercontent.com/google-deepmind/meltingpot/main/meltingpot/configs/substrates/fruit_market.py)).**

Apple and banana farmers barter through atomic offers: 19 of the 28 actions are offer actions. Walls produced regional
prices, and most agents in a neutral region became merchants, earning about 22 and 32 percent more. Without the hunger
penalty, trade almost vanished. Generic give and drop actions went unused while atomic offers were adopted
([paper](https://arxiv.org/html/2205.06760)).

**Where it meets Ageforge.** These are diagnostics a spatial economy with 29 goods could be checked against.

### Sequential social dilemmas
**DeepMind, 2017 to 2018 ([Leibo and others](https://arxiv.org/abs/1702.03037)).**

In Harvest, apples regrow only when neighbouring apples remain, so a patch harvested bare dies. In Cleanup, someone must
clean the river before apples grow. An inequity-aversion reward made cooperation learnable: one averse agent in five
sustained Harvest ([Hughes and others](https://arxiv.org/html/1803.08884v3)).

**Where it meets Ageforge.** Not checked against Ageforge's own commons rules.

### Brief entries

| Name | What it is | Why it matters here | Source |
|---|---|---|---|
| Terminal (Correlation One) | Tower-defence contest for "algos" | Slowness costs in-game damage from 5,000 ms, with a skipped turn at 35,000 ms. Every frame records time taken last turn | [starter kit](https://correlation-one.github.io/C1GamesStarterKit) |
| CodinGame arenas | Bot arenas ranked by TrueSkill | In 2014, games involving the top 15 were replayed 5 times on new seeds to steady the top of the table | [forum](https://forum.codingame.com/t/multiplayer-contests-ranking-system/381) |
| Battlesnake | Snake game played by webhooks | The program declares `apiversion`. Daily leaderboards show mu minus 3 sigma. Of occasional mismatched pairings, the page says "this averages out in the long-term" | [webhooks](https://docs.battlesnake.com/api/webhooks), [leaderboards](https://docs.battlesnake.com/guides/leaderboards) |
| BASIL | Brood War bot ladder | Publishes replays, bot logs and crash logs. It supported one BWAPI version at a time | [BASIL](https://www.basil-ladder.net/) |
| microRTS | Small RTS for AI research | Deprecated in August 2025 "due to a lack of wide spread community use" | [README](https://github.com/Farama-Foundation/MicroRTS) |
| FreeOrion Python AI | 4X game AI in Python | AI state is saved as a string inside the save game. Each module runs in its own try/except | [FreeOrionAI.py](https://github.com/freeorion/freeorion/blob/master/default/python/AI/FreeOrionAI.py) |
| OpenSpiel | Games and algorithms library | Explicit chance player, and conversion from simultaneous to turn-based games | [concepts](https://openspiel.readthedocs.io/en/latest/concepts.html) |
| NLE and MiniHack | NetHack as an RL environment | Symbolic bots beat deep RL "by a large margin", so a scripted baseline belongs in any ranking | [challenge report](https://arxiv.org/abs/2203.11889) |
| Crafter, Craftax, Craftax-MA | Survival benchmarks scored on achievements | The score is the geometric mean of once-per-episode achievement rates. In multi-agent Craftax, MAPPO stayed under 15 percent of maximum | [Crafter](https://github.com/danijar/crafter), [Craftax-MA](https://arxiv.org/html/2511.04904v1) |
| JaxMARL, XLand-MiniGrid | On-GPU JAX environments | Tasks as data (rulesets) over a fixed engine | [XLand](https://github.com/corl-team/xland-minigrid), [JaxMARL](https://arxiv.org/abs/2311.10090) |
| Griddly | YAML-described grid games | The vector observer runs about 15 to 28 times faster than rendering | [paper](https://ar5iv.labs.arxiv.org/html/2011.06363) |
| entity-gym-rs | Rust bindings for entity-based RL | Variable-length entity lists, with an `Agent` trait for in-process policies | [repository](https://github.com/entity-neural-network/entity-gym-rs) |

## What holds across the family

- **Start-up gets its own time budget.**
  [Halite](https://halite3webapp.azurewebsites.net/learn-programming-challenge/developing-a-bot) gives 30 s before the
  first turn and 2 s a turn. [kaggle-environments](https://github.com/Kaggle/kaggle-environments) separates
  `agentTimeout` from `actTimeout`. [Tank Royale](https://github.com/robocode-dev/tank-royale/blob/main/CHANGELOG.md)
  has boot and ready timeouts.
- **A failed agent is reported, never silent.** Tank Royale lists `notConnected`.
  [CivRealm](https://bigai-ai.github.io/civrealm/api_reference/environments.html) truncates and warns. AIWolf aborts
  past an error ratio. Halite emails a log. [BASIL](https://www.basil-ladder.net/) publishes crash logs.
- **Collect every intent, then resolve once.** This is how [Screeps](https://docs.screeps.com/architecture.html), Tank
  Royale and [PettingZoo Parallel](https://pettingzoo.farama.org/api/parallel/) all work, and it avoids races.
- **Language models need words, not tables.** This is the lesson of [AI
  Diplomacy](https://every.to/p/how-we-made-ai-diplomacy-work) and CivRealm's count summaries.
- **Malformed output needs a path.** Game Arena re-prompts, AI Diplomacy plans a reformatter, AIWolf turns an error into
  a skip, and Halite kills the bot.
- **One score misleads, and small samples mislead more.** The evidence: [Melting
  Pot](https://arxiv.org/abs/2509.14485v1)'s reportedly hard-coded winner,
  [Concordia](https://arxiv.org/html/2512.03318v1)'s overfitting, AIWolf's win rate against its quality ratings, [Neural
  MMO](https://arxiv.org/html/2508.12524v1)'s inverted death penalty, and CodinGame's replays on fresh seeds.
- **Short, scored scenarios beat the full game for evaluation.** CivRealm's mini-games, Neural MMO's tasks, Melting
  Pot's scenarios, Lux's hidden parameters and Crafter's achievements all take this route.
- **An arena lives on its ladder.** [Halite's makers](https://ar5iv.arxiv.org/html/1710.07738) call the leaderboard one
  of its most important features; Battlesnake, BASIL and Tank Royale (Rumble, in beta) all run ladders.
  [microRTS](https://github.com/Farama-Foundation/MicroRTS) had a clean API and few players, and it was deprecated.
- **Cost is a result.** Game Arena reports inference cost beside its ratings. AI Diplomacy reports that a game could
  exceed $100.

## Where Ageforge stands

Ahead of the family:
- **Replay does not depend on timing.** Accepted orders go into the record as `["order", act, args]`, and `ageforge
  verify` checks a played world byte for byte. Battlecode needs bytecode counting for the same guarantee. Tank Royale
  applies late intents later.
- **Refusal is not punishment.** A refused order comes back with its error and changes nothing, and a stray stdout line
  becomes talk. Halite kills a bot for an illegal command, and a stray stdout line breaks its communication.
- **Two views of one state.** Non-immersive seats get a structured `you`. Immersive seats get a prose dispatch with no
  ids or scores. Concordia is text-only, Neural MMO is numeric-only, and CivRealm's agents see one wrapper or the other.
- **Grounded language without a model referee.** Every voicing is checked against the world (sums kept, no unknown
  names), and a failure falls back to the world's own words. Concordia's Game Master is itself a model.
- **Seats outlive their people.** A seat passes to the heir at death, and the cadence adapts: `every`, `sleep` up to 100
  years, or sooner when the person's situation changes. Every arena read asks every tick or turn.
- **Learning inside the world.** House doctrines are inherited with drift and selected as houses lose thrones, and
  ambition minds learn by a REINFORCE-style update. The environments here leave all learning to an outside trainer.
- **Statistics and calibration.** Paired seeds with 95 percent intervals, and a calibration report against pre-modern
  ranges. The AI Economist names calibration as future work, and AIWolf says every year that its samples are too small.

Lacking:
- **A visible start failure.** There is no ready reply, no start-up timeout and no end-of-run seat report.
- **Separate budgets.** One `timeout_s` (default 120 s) covers start-up and every turn.
- **Containment.** No environment allowlist and no resource limits.
- **Records of seated play.** No on-disk exchange log and no seat score or scorecard.
- **Evaluation tools.** No scenario catalogue, ladder or bench.
- **Machine-friendly input.** No numeric observation or action mask for learning agents.
- **Recovery and starters.** No re-ask on a fully refused turn, and starter programs in Python only.

## Ideas from this family

| Idea | From | Where it would land | Value | Effort | Risk |
|---|---|---|---|---|---|
| Loud seat failure: the program answers `hello` with `ready` and its protocol version within a start-up limit. A seat that misses it is marked "did not start" with the tail of its log. `ageforge run` prints one line per seat at the end. Add a `--strict-seats` exit code and an error-share stop | [Tank Royale](https://github.com/robocode-dev/tank-royale/blob/main/CHANGELOG.md) (boot 30 s, ready 10 s, `notConnected`), [Battlesnake](https://docs.battlesnake.com/api/webhooks) (`apiversion`), [CivRealm](https://bigai-ai.github.io/civrealm/api_reference/environments.html), [AIWolf](https://raw.githubusercontent.com/aiwolfdial/aiwolf-nlp-server/develop/config/default_5.yml) (`max_continue_error_ratio`) | `game/src/agents.rs` `start()` and `consult()`, `game/src/main.rs` batch summary, `PROTOCOL.md`, Agents tab | 5 | S | Protocol 1 programs send no `ready`: accept that with a warning, or raise to protocol 2. Outside the record |
| First-turn timeout (`init_timeout_s`), with each answer's latency shown on the Agents tab | [Halite](https://halite3webapp.azurewebsites.net/learn-programming-challenge/developing-a-bot), [Kaggle](https://github.com/Kaggle/kaggle-environments), [Terminal](https://correlation-one.github.io/C1GamesStarterKit). Tank Royale's version is unreleased | `agents.rs` `Spec`, deadline code | 3 | S | Needs a default so old seat files load |
| Exchange log per seat as JSONL, with ids also given as names | [AIWolf](https://github.com/aiwolfdial/aiwolf-nlp-llm-judge) | `agents.rs` `send` and `hear` | 4 | S | Disk growth: log a digest of each turn |
| Seat scorecard by position, with macro and micro averages and counts beside every rate | [AIWolf](https://aclanthology.org/2024.aiwolfdial-1.1.pdf), [CivRealm](https://arxiv.org/html/2401.10568v2), [CivBench (Civ V)](https://arxiv.org/abs/2604.07733) | New scorecard module, `game/src/stats.rs` | 4 | M | Must stay read-only. Small samples mislead |
| Optional `score` block of once-per-life achievements and task predicates, plus `terminated` and `truncated` on `death` and `bye` | [Neural MMO](https://neuralmmo.github.io/_build/html/rst/landing.html), [Crafter](https://github.com/danijar/crafter), [Gymnasium](https://gymnasium.farama.org/api/env/) | Turn JSON, `PROTOCOL.md`, `metrics.json` | 4 | M | Reward hacking: publish as diagnostics first. Must never feed back into the world |
| Trials and a scenario catalogue: seed, setup via recorded god acts, focal and background seats, score, goal, horizon, held-out seeds and capability tags, with a scripted baseline in every ranking | [CivRealm](https://bigai-ai.github.io/civrealm/advanced_materials/minigame_setting.html), [Melting Pot](https://arxiv.org/abs/2211.13746), [Concordia](https://arxiv.org/html/2512.03318v1), [NetHack](https://arxiv.org/abs/2203.11889) | New trials module beside `run` and `stats`, `tools/agents/` | 4 | M | Setup must be recorded acts, or verify fails. Pin success rates per rules version |
| Bench and ladder: one program across K seeds and fixed positions, with replays on fresh seeds, rated by TrueSkill and keyed by rules version | [Halite](https://ar5iv.arxiv.org/html/1710.07738), [CodinGame](https://forum.codingame.com/t/multiplayer-contests-ranking-system/381), [Battlesnake](https://docs.battlesnake.com/guides/leaderboards), [AIWolf](https://aclanthology.org/2025.aiwolfdial-1.1.pdf) | Batch runner beside `ageforge stats` | 4 | L | Language-model cost. Roles are not symmetric |
| `seat-test` command: small fixed world, timeouts optional, prints refusals and latency. Starters beyond Python | [Halite](https://halite3webapp.azurewebsites.net/learn-programming-challenge/developing-a-bot) (`--no-timeout`, 11 community kits) | New subcommand, `tools/agents/` | 4 | M | Low |
| Contained seats: allowlisted environment, rlimits, a cap on line length, a per-seat network switch | [Halite](https://ar5iv.arxiv.org/html/1710.07738), [Screeps](https://docs.screeps.com/architecture.html) | `agents.rs` `spawn_command` | 4 | M | Windows has no rlimits. Programs that read HOME or PATH need them allowlisted |
| Re-ask once when every order is refused or the answer is unreadable. Optional cheap reformatter | [Game Arena](https://github.com/google-deepmind/game_arena), [AI Diplomacy](https://every.to/p/how-we-made-ai-diplomacy-work) | `agents.rs` turn handling, `PROTOCOL.md` `results` | 3 | S | Extra model cost: cap at one retry |
| Numeric `features` block (`policy_inputs`, `hero_inputs`), a versioned options mask, and a why-not for every unavailable order | [CivRealm](https://bigai-ai.github.io/civrealm/api_reference/wrappers.html) | `agents.rs` turn JSON, `core/src/agency.rs` `hand_view` | 3 | S | Must draw no dice. Version the mask order. Leave it out of immersive seats |
| Hidden world settings drawn from ranges for evaluation runs | [Lux S3](https://github.com/Lux-AI-Challenge/Lux-Design-S3/blob/main/docs/specs.md) | The world settings (`core/src/settings.rs`) | 3 | M | Settings must enter the record. Calibration bands may break at the edges of the ranges |
| Offline judge with criteria A to E (D: do actions match words), ids as names, outcome withheld, several judge models | [AIWolf](https://aclanthology.org/2026.inlg-long.54.pdf) | New `tools/agents/judge.py` | 3 | M | Bias when judge and agent share a model |
| Follow-through: an optional `intends` list, scored on the share carried out within N years | [CivBench (Civ VI)](https://arxiv.org/abs/2609.02459) (RAG@10, 48.2 to 65.8 percent) | `agents.rs` answer handling | 3 | M | Keep intents structured |
| Batched Parallel-shaped controller and a Gymnasium or PettingZoo adapter | [PettingZoo](https://pettingzoo.farama.org/api/parallel/), [CivRealm](https://bigai-ai.github.io/civrealm/advanced_materials/llm_agent.html) | New seat kind, `tools/agents/` | 3 | M | Building `you` for many seats may dominate the cost of a year. Measure first |
| Economy diagnostics: price dispersion against route distance, merchant profit, wealth Gini | [Bartering](https://arxiv.org/html/2205.06760), [AI Economist](https://arxiv.org/html/2108.02755v1) | `metrics.json`, calibration report | 3 | S | Read-only. Historical ranges are thin, so report the figures without banding them |
| Shareable played-world bundle with journals redacted | [Halite](https://ar5iv.arxiv.org/html/1710.07738), [BASIL](https://www.basil-ladder.net/) | Export beside `verify` | 2 | S | Privacy of journals. Include the world snapshot |

## Not confirmed

- **AI Diplomacy:** the Good Start Labs attribution rests on the AAAI paper "Democratizing Diplomacy"
  ([AAAI](https://ojs.aaai.org/index.php/AAAI/article/view/41067)), whose page could not be opened.
- **Game Arena:** the Werewolf player count, and the rating method in the technical report
  ([arXiv](https://arxiv.org/abs/2609.31473)).
- **Halite:** whether Halite III used Docker sandboxing (documented only for Halite I). What `-vvv` does.
- **Kaggle:** the simulation rating method, and Lux Season 3's per-step limits.
- **Screeps and Battlecode:** Screeps' move to isolated-vm and the status of Screeps Arena. Battlecode's 2025 and 2026
  spec details (17,500 comes from a team postmortem, not the spec).
- **Battlesnake and CodinGame:** Battlesnake's move timeout. CodinGame's current league rules.
- **Neural MMO and PufferLib:** Neural MMO 2.0's per-core speed. PufferLib 3.0's headline throughput.
- **Melting Pot:** the contest's size, and the hard-coded winner, which is reported second-hand.
- **Concordia:** whether the Game Master computed contest scores.
- **Griddly:** the current repository (it returned 404).
- **CivRealm:** throughput, per-mini-game limits, whether `mini_goal` equals the unit count, and whether any branch
  other than dev has activity after May 2024. The licence also differs between sources: LGPLv3 on
  [PyPI](https://pypi.org/project/civrealm/), GPL-3.0 on GitHub.
- **AIWolf:** the full protocol-language specification. The sources also disagree with each other:
  - the speaking order is drawn once per phase in `logic.md`, but "changed every turn" in the papers;
  - `max_count.per_day` is a total in `config.md` but a round count in `logic.md`;
  - the 2025 paper doubles the length limit for a mention, while the regulation page leaves the mention uncounted;
  - the 2026 paper gives both 18 and 10 shared logs for the human and judge comparison.
- **Not researched:** Core War, Gladiabots, Generals.io, Wesnoth and Freeciv AI modules, Project Sid and AgentSociety.
- **Ageforge itself:** whether `metrics.json` already carries a wealth Gini or price dispersion.
- **Dropped:** no entries. One idea was withheld because of a shaky premise (holding off a PyO3 binding on PufferLib
  grounds the paper partly contradicts), and so was another resting on a 2026 AIWolf abstract that the paper's own
  tables contradict (a two-tier reference agent).

## Sources

- [Halite III repository](https://github.com/HaliteChallenge/Halite-III)
- [Halite III developer page](https://halite3webapp.azurewebsites.net/learn-programming-challenge/developing-a-bot)
- [EPCoF paper, Halite platform](https://ar5iv.arxiv.org/html/1710.07738)
- [Halite encyclopaedia entry](https://en.wikipedia.org/wiki/Halite_AI_Programming_Competition)
- [Tank Royale repository](https://github.com/robocode-dev/tank-royale)
- [Tank Royale article](https://robocode.dev/articles/tank-royale.html)
- [Tank Royale changelog](https://github.com/robocode-dev/tank-royale/blob/main/CHANGELOG.md)
- [Screeps CPU limit](https://docs.screeps.com/cpu-limit.html)
- [Screeps global objects](https://docs.screeps.com/global-objects.html)
- [Screeps architecture](https://docs.screeps.com/architecture.html)
- [Lux S3 repository](https://github.com/Lux-AI-Challenge/Lux-Design-S3)
- [Lux S3 specs](https://github.com/Lux-AI-Challenge/Lux-Design-S3/blob/main/docs/specs.md)
- [kaggle-environments](https://github.com/Kaggle/kaggle-environments)
- [Battlecode 2024 specs](https://releases.battlecode.org/specs/battlecode24/3.0.5/specs.md.html)
- [Battlecode 2026 postmortem](https://battlecode.org/assets/files/postmortem-2026-generalized-strokes-theorem.pdf)
- [AI Diplomacy write-up, Every](https://every.to/p/how-we-made-ai-diplomacy-work)
- [diplomacy engine](https://github.com/diplomacy/diplomacy)
- [Democratizing Diplomacy, AAAI](https://ojs.aaai.org/index.php/AAAI/article/view/41067)
- [game_arena harness](https://github.com/google-deepmind/game_arena)
- [Kaggle Game Arena
  updates](https://blog.google/innovation-and-ai/models-and-research/google-deepmind/kaggle-game-arena-updates/)
- [Game Arena technical report](https://arxiv.org/abs/2609.31473)
- [Terminal starter kit](https://correlation-one.github.io/C1GamesStarterKit)
- [CodinGame ranking post](https://forum.codingame.com/t/multiplayer-contests-ranking-system/381)
- [Battlesnake webhooks](https://docs.battlesnake.com/api/webhooks)
- [Battlesnake leaderboards](https://docs.battlesnake.com/guides/leaderboards)
- [BASIL ladder](https://www.basil-ladder.net/)
- [microRTS](https://github.com/Farama-Foundation/MicroRTS)
- [FreeOrion AI](https://github.com/freeorion/freeorion/blob/master/default/python/AI/FreeOrionAI.py)
- [Gymnasium Env API](https://gymnasium.farama.org/api/env/)
- [PettingZoo Parallel API](https://pettingzoo.farama.org/api/parallel/)
- [PettingZoo AEC API](https://pettingzoo.farama.org/api/aec/)
- [PufferLib 2.0, RLJ 2025](https://rlj.cs.umass.edu/2025/papers/RLJ_RLC_2025_151.pdf)
- [PufferLib 2024 paper](https://arxiv.org/html/2406.12905v1)
- [Neural MMO 2021 paper](https://ar5iv.labs.arxiv.org/html/2110.07594)
- [Neural MMO docs](https://neuralmmo.github.io/_build/html/rst/landing.html)
- [Neural MMO competition report](https://arxiv.org/html/2508.12524v1)
- [AI Economist paper](https://arxiv.org/html/2108.02755v1)
- [AI Economist repository](https://github.com/salesforce/ai-economist)
- [LLM Economist](https://arxiv.org/abs/2507.15815v1)
- [LLM Economist NeurIPS workshop listing](https://neurips.cc/virtual/2025/loc/san-diego/132516)
- [Emergent bartering paper](https://arxiv.org/html/2205.06760)
- [Melting Pot fruit_market
  substrate](https://raw.githubusercontent.com/google-deepmind/meltingpot/main/meltingpot/configs/substrates/fruit_market.py)
- [Melting Pot repository](https://github.com/google-deepmind/meltingpot)
- [Melting Pot 2.0 report](https://arxiv.org/abs/2211.13746)
- [Beyond the high score](https://arxiv.org/abs/2509.14485v1)
- [Sequential social dilemmas](https://arxiv.org/abs/1702.03037)
- [Inequity aversion](https://arxiv.org/html/1803.08884v3)
- [Concordia repository](https://github.com/google-deepmind/concordia)
- [Concordia contest report](https://arxiv.org/html/2512.03318v1)
- [OpenSpiel concepts](https://openspiel.readthedocs.io/en/latest/concepts.html)
- [NetHack Challenge report](https://arxiv.org/abs/2203.11889)
- [Crafter](https://github.com/danijar/crafter)
- [Multi-Agent Craftax](https://arxiv.org/html/2511.04904v1)
- [JaxMARL](https://arxiv.org/abs/2311.10090)
- [XLand-MiniGrid](https://github.com/corl-team/xland-minigrid)
- [Griddly paper](https://ar5iv.labs.arxiv.org/html/2011.06363)
- [entity-gym-rs](https://github.com/entity-neural-network/entity-gym-rs)
- [CivRealm repository](https://github.com/bigai-ai/civrealm)
- [CivRealm on PyPI](https://pypi.org/project/civrealm/)
- [CivRealm paper](https://arxiv.org/html/2401.10568v2)
- [CivRealm ICLR 2024 slides](https://iclr.cc/media/iclr-2024/Slides/18531.pdf)
- [CivRealm environments](https://bigai-ai.github.io/civrealm/api_reference/environments.html)
- [CivRealm wrappers](https://bigai-ai.github.io/civrealm/api_reference/wrappers.html)
- [CivRealm LLM agent](https://bigai-ai.github.io/civrealm/advanced_materials/llm_agent.html)
- [CivRealm mini-games](https://bigai-ai.github.io/civrealm/advanced_materials/minigame_setting.html)
- [CivRealm parallel training](https://bigai-ai.github.io/civrealm/advanced_materials/parallel_training.html)
- [CivBench, Civilization V](https://arxiv.org/abs/2604.07733)
- [CivBench, Civilization VI](https://arxiv.org/abs/2609.02459)
- [AIWolfDial 2024 summary](https://aclanthology.org/2024.aiwolfdial-1.1.pdf)
- [AIWolfDial 2025 summary](https://aclanthology.org/2025.aiwolfdial-1.1.pdf)
- [AIWolfDial 2026 domestic contest, INLG 2026](https://aclanthology.org/2026.inlg-long.54.pdf)
- [AIWolf protocol-division regulation](https://aiwolf.github.io/CompetitionProtocolDivision/en/regulation.html)
- [AIWolf protocol-language examples, Tanaka thesis
  (2020)](https://blackknight.ics.nara-wu.ac.jp/pub/doc/ron/sotsuron/2019/tanaka.pdf)
- [aiwolf-nlp-server
  protocol.md](https://raw.githubusercontent.com/aiwolfdial/aiwolf-nlp-server/develop/doc/ja/protocol.md)
- [aiwolf-nlp-server logic.md](https://raw.githubusercontent.com/aiwolfdial/aiwolf-nlp-server/develop/doc/en/logic.md)
- [aiwolf-nlp-server
  default_5.yml](https://raw.githubusercontent.com/aiwolfdial/aiwolf-nlp-server/develop/config/default_5.yml)
- [aiwolf-nlp-llm-judge](https://github.com/aiwolfdial/aiwolf-nlp-llm-judge)
- [AIWolf 2026 contest and workshop
  announcement](https://www.aclweb.org/portal/content/international-aiwolf-competition-2026-and-aiwolfdial-2026-international-workshop)
