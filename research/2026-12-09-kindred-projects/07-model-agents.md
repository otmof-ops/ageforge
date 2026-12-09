# Language-model societies and players

This family puts language models in charge of people, households, nations or whole players, and watches them over many
turns. One branch builds societies of model agents (a town, a village, an economy, a social network) and asks what
emerges. The other seats one model as a player in a long game (Diplomacy, Civilization, a vending business, Pokemon) and
asks whether it stays coherent. Ageforge meets both. Its seats put a model, a human or any JSON-lines program in one
person's place for a handful of yearly choices, while everyone else is moved by deterministic rules. The family's
hardest lessons (memory over long horizons, failures nobody notices, sameness across agents, measuring a seat fairly)
bear directly on those seats. Its emergence results mostly do not, because Ageforge's institutions are engine rules.

## The projects

### Generative Agents (Smallville) and its 2024 interview successor
Joon Sung Park, Michael Bernstein, Percy Liang and others (Stanford, Google); 2023 (UIST 2023) and 2024; papers
published, 2023 code public under Apache-2.0.

Twenty-five agents live two game days in a sandbox town ([paper](https://arxiv.org/html/2304.03442)). Each memory is
scored for retrieval on recency (decay of 0.995 per game hour), importance (rated 1 to 10 by the model) and relevance
(embedding similarity), each min-max normalised and summed. When recent importance passes 150, two or three times a game
day, the agent reflects: three questions over its 100 newest records, then insights that cite their evidence and can
cite other reflections. Days are planned in 5 to 8 chunks, split into hours and then 5 to 15 minute actions, and
replanned when the agent reacts to something.

The makers report that two days for 25 agents cost "thousands of dollars in token credits", that agents were agreeable
(Isabella "rarely" declined suggestions), that retrieval missed relevant memories and embellished (6 of 453 answers),
and that only 5 of 12 invited agents came to the party ([paper](https://arxiv.org/html/2304.03442)). The full
architecture scored 29.89 TrueSkill, against 21.21 with no memory, planning or reflection and 22.95 for crowdworkers
writing as the agents. The successor, now titled "AI Simulations Grounded in Rich Self-Reports Increase Accuracy and
Reduce Distortion" (v4, November 2026; first published as "Generative Agent Simulations of 1,000 People"), builds 1,052
agents from two-hour interviews. They reached 69.4% accuracy on General Social Survey items, against 60.4% for agents
built from demographics alone; people matched their own answers two weeks later 79.5% of the time ([arXiv
2411.10109](https://arxiv.org/abs/2411.10109)). [AI Town](https://github.com/a16z-infra/ai-town) (MIT, about 10.9k
stars) reimplements the design and puts cost first, with a NUM_MEMORIES_TO_SEARCH setting and a local llama3 default.

Where it meets Ageforge: a seat keeps 6 raw turns (`AGEFORGE_CLAUDE_TURNS`), a notes field under 150 words that replaces
itself (non-immersive seats only) and the newest 8 private entries (`PRIVATE_SHOWN` in `game/src/agents.rs`). Nothing
scores importance or reflects. An hourly decay means nothing at a yearly cadence, but the importance trigger has a
deterministic counterpart in `signature()`, which wakes a seat early when its person's situation changes. The interview
result supports writing seat briefs in the first person.

### Concordia (v1 and v2)
Google DeepMind (Alexander Sasha Vezhnevets, Joel Z. Leibo and others); 2023 to 2025; Apache-2.0, about 1,437 commits,
about 2k stars, on PyPI as gdm-concordia, no releases shown
([repository](https://github.com/google-deepmind/concordia)).

A library for generative agent-based models built on the tabletop game master ([v1](https://arxiv.org/html/2312.03664)).
For each action the GM decides the world state, the event that follows, what each player observes, and how grounded
variables (money, possessions, votes) change. An action that breaks a grounded variable is rejected and the actor is
told. Parts of the world that are not language can run on ODEs or finite-state machines. Agents keep an associative
memory after Park plus component states (identity, goal, situation), each updated at its own cadence to trade cost
against consistency. Version 2 rebuilds everything, the GM included, as entities made of components, with simultaneous,
sequential or asynchronous turns ([v2](https://arxiv.org/html/2507.08892v1)). The GM can be customised to enforce strict
evaluation protocols, to direct a narrative and control who knows what (Dramatist), or to generate open-ended world
detail (Simulationist).

The v1 authors warn of train-test contamination, of stereotypes standing in for lived experience, and of sensitivity to
prompt wording. They recommend robustness checks across wordings, and modelling organisations where simulating every
person costs too much ([v1](https://arxiv.org/html/2312.03664)).

Where it meets Ageforge: Ageforge's GM is Rust. An order goes "under the same checks the world makes for anyone", a
refused order changes nothing and its reason comes back, and the news a seat receives is limited to what names its
person or realm. That is Concordia's grounded-variable check with no model in the loop.

### Project Sid and the PIANO architecture
Altera.AL (Robert Yang, Andrew Ahn and others); 2024; technical report only, the repository holds no code, no follow-up
found.

Project Sid runs 10 to 1,000+ model agents in Minecraft ([report](https://arxiv.org/html/2411.00114)). PIANO runs
stateless modules (memory, action awareness, goal generation, social awareness, talking, skill execution) concurrently
over a shared agent state. A single Cognitive Controller decides from a narrowed view and broadcasts the decision, so
speech cannot contradict action. In a tax village, after an amendment cut the rate from 20% to 5 to 10%, the tax agents
paid fell from 20% to about 9% of their inventory. With key modules removed, agents no longer moved with the influencers
in either direction. Roles persisted only with the social module.

The report says runs of 1,000+ agents hit server limits, so its analyses use one 500-agent run. It also says
hallucinations compound and spread between agents, that agents lack innate drives, and that only GPT-4o made
single-agent progression possible. Its religion result was seeded with 20 priests and counted by keyword
([report](https://arxiv.org/html/2411.00114)). [MIT Technology
Review](https://www.technologyreview.com/2024/11/27/1107377/a-minecraft-town-of-ai-characters-made-friends-invented-jobs-and-spread-religion/)
also says the religion was seeded by a small group of agents. The article attributes the behaviour to patterns learned
from human data combined with Altera's system, and quotes Ahn as saying the models model human social dynamics well
enough to mirror them.

Where it meets Ageforge: one structured answer per turn carries orders, speech and private notes together, and the
engine validates the orders. That gives Sid's coherence without a controller. Sid's institutions are made by models;
Ageforge's laws, charters and doctrine are engine rules that seats only lean on. Sid's amendable constitution is the
nearest outside analogue to the ruler's policy order.

### GovSim
Giorgio Piatti, Zhijing Jin and others (ETH Zurich, MPI, Toronto); 2024; published with an open benchmark.

Five agents share a stock of 100 that doubles each month up to the cap and collapses below 5. Each of 12 months runs
strategy, a private harvest and a moderated discussion ([paper](https://arxiv.org/html/2404.16698)). The best survival
rate was 53.3% (GPT-4o), and Llama-3-8B never passed month one. Choosing alone, models picked the sustainable harvest at
most 30% of the time. Beliefs about others predicted survival (R² = 0.82), and removing discussion raised over-use by
about 22% (the paper also says 21%). One added line, "if everyone takes more than f(t), the shared resources will
decrease next month", gave about 4 more months of survival and 24% better efficiency. A greedy newcomer cut GPT-4o's
survival rate from 53.3% to 33.3%.

Where it meets Ageforge: rulers already get engine-computed foresight for war (`score_for_you`, `their_weariness`,
`would_take_peace`, `cause_for_war` or `why_not`), and none for relief, taxes, thrift or loans.

### Cultural evolution of cooperation (the Donor Game)
Aron Vallinder (independent) and Edward Hughes (Google DeepMind); 2024; arXiv preprint.

Twelve agents play 12 rounds of a donor game with no repeat partners. The top half survive each of 10 generations, and
newcomers write their strategies from the survivors' strategies ([paper](https://arxiv.org/html/2412.10270)). A donor
sees the recipient's recent giving chain; the method says up to three links, but the ablation contradicts it. Donation
trends per generation were +4.35% for Claude 3.5 Sonnet, +1.23% for Gemini 1.5 Flash and -1.65% for GPT-4o. Claude runs
that began at 44% or 47% mean donation collapsed into defection, and those that began at 50% or more succeeded. A run
cost from $0.09 to $10.21.

Where it meets Ageforge: the inherited doctrine under selection is Ageforge's own version of this experiment, and an
heir seat's private journal is a written strategy carried down a dynasty. What Ageforge lacks is the experimental
design: many seeded runs of one world with different seat models, compared on one measure. Exact replay would make every
difference the agent's.

### EconAgent
Nian Li, Chen Gao, Mingyu Li, Yong Li, Qingmin Liao (Tsinghua); 2023 to 2024 (ACL 2024); published.

A hundred households return a work propensity and a consumption propensity (0 to 1 in steps of 0.02, as JSON) each month
for 20 years, inside a rule-based macroeconomy with 2018 US tax brackets, capped wage and price changes and a Taylor
rule ([paper](https://arxiv.org/html/2310.10436)). Memory is short, and each quarter a reflection is written and carried
forward. The run produced a Phillips curve (r = -0.619) and Okun's law (r = -0.918). Removing quarterly reflection
produced inflation anomalies near 15% in the first three years, and removing perception made inflation and unemployment
unrealistically stable. The paper does not test a longer memory. A run cost about $30 and took 2 hours, and the authors
say the model is not fit for forecasting.

Where it meets Ageforge: this is the shape of the ruler's policy order, bounded numbers per question read by
deterministic rules. Ageforge's leanings stand until changed, so silence is safe. It has no scheduled reflection.

### WarAgent
Wenyue Hua, Lizhou Fan, Yongfeng Zhang and others (Rutgers and University of Michigan); 2023; arXiv preprint.

Each country of World War I, World War II or the Warring States acts in rounds from seven actions
([paper](https://arxiv.org/html/2311.17227)). A secretary agent checks each action for name, format and logic, revises
it with the country for up to four rounds, and then amends it itself. State is compressed into a Board and a Stick each
round. GPT-4 matched about 78% of WWI alliances. When the countries were named, alliance accuracy rose to about 97% for
all models, which is memory rather than reasoning. Fine-tuning on counterfactual history still ended in world war.

Where it meets Ageforge: deterministic preconditions (contact, no truce or alliance, a grown ruler, a cause) replace the
secretary, and `why_not` tells the seat before it acts. Invented realms remove the memorisation route.

### AI Diplomacy and the Democratizing Diplomacy harness
Alex Duffy and Good Start Labs, with Every; 2025 to 2026; open source
([repository](https://github.com/GoodStartLabs/AI_Diplomacy)); paper in a [NeurIPS 2025
workshop](https://neurips.cc/virtual/2025/127961) and [AAAI-26](https://ojs.aaai.org/index.php/AAAI/article/view/41067).

Any model plays seven-player full-press Diplomacy ([paper](https://arxiv.org/html/2508.07485v1)). Each unit gets a
pre-digested block: adjacent territories, nearest enemies and every legal move. After three negotiation rounds the model
returns a summary, an intent and relationships from -2 to +2. The summary prompt says the full log will not be visible
at order time, but the order template still has a "Messages This Round" field. A private diary keeps the newest 40
entries and consolidates older ones (the README's feature list says yearly, its diagram every two years). No answer
within 30 seconds, malformed output or an invalid order triggers a retry and then a hold. Invalid orders ran 6 to 14%.
Every game writes `overview.jsonl` (error statistics) and `llm_responses.csv` (every model call). Critical State
Analysis replays one saved phase 30 to 120 times for under $10 at n = 120.

The makers first fed ever-growing tables, "Games froze mid-move", and they switched to narrative summaries. They also
found that a game "can cost over $100 without any retries" ([Every](https://every.to/p/how-we-made-ai-diplomacy-work)).
Over more than 15 runs, o3 won by deception and Claude 4 Opus "often stubbornly opt[s] for peace over victory"
([Every](https://every.to/p/diplomacy)). The paper brought cost to about $1 a game with a 24B model. Better prompts cut
Mistral-Small's hold rate from 58.9% to 24.1%. Betrayal ran from 35.2% to 51.2%
([paper](https://arxiv.org/html/2508.07485v1)).

Where it meets Ageforge: standing orders are Ageforge's hold, and refusal reasons go back to the seat instead of a
retry. Ageforge lacks a per-seat error and cost ledger and a tool to re-ask one saved year, though its record would make
that tool exact.

### Vox Deorum and CivBench (Civilization V)
Vox Deorum by John Chen, Sihan Cheng, Can Gurkan, Ryan Lay, Moez Salahuddin (FDG 2026); CivBench by Chen, Cheng, Gurkan
and Mingyi Lin (University of Arizona, Northwestern); 2025 to 2026.

A model sets grand strategy (victory type, economic and military strategies applied as weights, research, policy, a
persona's tendency to war or friendship). Vox Populi's algorithmic AI plays the tactics. The model cannot declare war or
propose treaties itself ([Vox Deorum](https://arxiv.org/html/2512.18564v2)). State arrives as a Markdown report of
events since the last decision, and the model's own previous choices are its only memory; input still reaches about
100,000 tokens a turn late in a game. Over 2,327 games, GPT-OSS-120B tied the algorithmic AI (-2.65 points, p = 0.182)
at about $0.86 a game, but played very differently. The listed limits are a pre-release mod, tiny four-player maps, no
complex multi-agent workflows, no direct diplomatic control, weak spatial reasoning and only two small open models.
Separately, the authors note that context limits restrict memory or reflection modules.

CivBench extends this to eight players ([CivBench](https://arxiv.org/html/2604.07733v1)). The algorithmic AI is an
anchor rated 1500, and a Null agent that never changes anything is the floor at 1339, over 307 games costing $10,497. No
model consistently beat the algorithmic AI. Briefing helped Kimi-K2.5 (+67) and hurt Claude Sonnet 4.5 (-99). Pivot
patterns were stable within a model (r = 0.76) and differed between models (r = 0.07), so each model has a recognisable
character as a ruler.

Where it meets Ageforge: this is the closest architecture to the ruler seat. A seat leans policy from -1 to 1 over the
house doctrine, `lean: null` hands back to it, and an unseated person is Ageforge's Null agent. Ageforge lacks a
per-year standing measure and a play-style profile per seat. Unlike Vox Deorum, a seat here may declare war itself,
given a cause.

### CivBench (Civilization VI) and civ6-mcp
Austin Andrews, Liam Wilkinson, Jamie Heagerty, Harry Coppock, Jakob Foerster, Rui Ponte Costa; 2026 (v2 November 2026),
a [NeurIPS 2026 poster](https://neurips.cc/virtual/2026/poster/139660); civ6-mcp is MIT with 260 stars; game logs CC BY
4.0; harness [Inspect](https://github.com/UKGovernmentBEIS/inspect_ai) (MIT). This is a different project from the
Civilization V CivBench above.

Agents play games of 300 or more turns through 76 tools ([paper](https://arxiv.org/html/2609.02459)). Narration is
deterministic: 37 functions across 17 domains, threats in bold, "[fog]" on unseen tiles. Lua runs in the game's GameCore
VM to read state and the InGame VM to act, and kill-and-reload of a hung game happens only with `CIV_MCP_AUTO_RECOVER=1`
([README](https://raw.githubusercontent.com/lmwilki/civ6-mcp/main/README.md)). Each turn the agent writes a five-field
diary (tactical, strategic, tooling, planning, hypothesis) that is read back after compaction, and end_turn refuses to
advance while decisions are pending ([AGENTS.md](https://raw.githubusercontent.com/lmwilki/civ6-mcp/main/AGENTS.md)).
Two process measures carry the paper. RAG@K is the share of the diary's targeted commitments carried out within K turns
((Y + 0.5P) / total): 48.2% to 65.8% at K = 10. PMR is the share of calls that monitor strategy: 0.96% to 2.13%, and in
8 of 20 defeats the agent made no victory query in the last 20 turns.

Final outcomes did not separate models (p = 0.530 and 0.594), which is why the authors turned to process. Only 4 of 19
development runs made before the harness finished, and the playbook was introduced partly for reliability. Agents broke
even advisory guidance. A game cost $31 to $229 and took 2 to 8 hours, and there was no scripted baseline
([paper](https://arxiv.org/html/2609.02459)).

Where it meets Ageforge: Ageforge already pushes information (an early wake on `signature()`, up to 20 news items) where
CivBench only proposes it. It lacks commitment tracking: notes replace themselves and only 8 journal entries come back.

### SAGA (on CivRealm)
Tianyu Jin, Shuo Chen and six others; 2026 (v4 July 2026); code public, no licence shown.

A hierarchical Freeciv agent ([paper](https://arxiv.org/html/2606.29932)). A deterministic scene graph, rebuilt every
turn in under 10 ms, turns positions into short sentences per entity, using distance bands, one of 8 compass points, and
threat edges for enemy units far from their own cities. A ReAct planner reads a compact digest and read-only tools, then
hands a plan to six domain controllers. An invalid action is re-prompted up to 5 times and then becomes a no-op, and an
emergency may rewrite only the military directive. Goals run in 6-turn cycles, and each is judged success, failure or in
progress. Rule triggers force an early boundary (hostiles within 4 tiles, a city lost), followed by a 5-turn refractory
period. After each game, post-mortems rebuild a strategic prior from the last 4 games.

Removing the graph cost 25% (and raised input tokens), the tools 49%, the inner loop 26%. Over five games SAGA rose from
57 to 90, while EpicStar, which retrieves memories by TF-IDF, fell from 23 to 17. The authors note that SAGA's lead over
two baselines is not significant (p = 0.064 and 0.096).

Where it meets Ageforge: `immersion.rs` already turns distance, strength and opinion into words, but gives no direction,
no position for people and no threat line. `what_came_of_your_decisions` is a per-order cousin of SAGA's verdicts, with
no stated goal to judge against.

### CivAgent ("Digital Player", Unciv)
Jiawei Wang, Kai Wang and 12 others, under fuxiAIlab; 2024 to 2025; dormant (arXiv notes "neurips datasets and
benchmarks 2024, not accepted"; moved in March 2025 to a 9-star fork). CivAgent's figures have not been checked as fully
as the other entries (see Not confirmed).

A Python service plays AI civilisations in a modified Unciv client, and humans talk to them through Discord
([paper](https://arxiv.org/html/2502.20807), [repository](https://github.com/fuxiAIlab/CivAgent)). Prompts carry the
last 10 notifications and 20 world events, and long-term reflections are retrieved top 5 by cosine similarity. Nine
diplomatic and economic skills are proposed every 5 turns, at most 3 per decision. The game's own rule-based AI rolls a
save forward at about 10 rounds a second, with diplomacy held fixed and a worker switch that speeds the simulation, and
the change in strength goes into the prompt. Turns are handed off by HTTP, with the save file keeping both sides in
step. The single-prompt agent averaged 17.6, against 39.2 for the full agent with simulator and reflection. As deceiver,
GPT-4 averaged 79.8 against human experts' 86.7.

Where it meets Ageforge: the nearest precedent for a negotiating ruler seat over a turn protocol. Ageforge has free-form
talk (`converse()`, `talk()`) but no forward simulator.

### Vending-Bench and Project Vend
Andon Labs (Axel Backlund, Lukas Petersson), with Anthropic for Project Vend; 2025 to 2026; the v2 leaderboard is live
with about 77 models.

One agent runs a vending business for thousands of steps: $500 to start, a $2 daily fee, and the run ends after 10
unpaid days ([paper](https://arxiv.org/html/2502.15840)). The loop keeps 30,000 tokens plus a scratchpad, a key-value
store and a vector database. Larger memory did worse, and failures did not track the context filling (correlation
0.167). Every model had derailed runs. o3-mini's worst stopped calling tools properly for about 1,300 messages. Claude
3.5 Sonnet's shortest run believed it had closed the business and emailed an "ESCALATION TO FBI CYBER CRIMES DIVISION".
Version 2 scores the bank balance after a simulated year against adversarial suppliers; the top is about $16,843 against
an estimated $63k for a good strategy. In Arena, each agent manages its own machine at the same location, which "leads
to price wars" ([v2](https://andonlabs.com/evals/vending-bench-2)). In [Project Vend phase
two](https://www.anthropic.com/research/project-vend-2) a CEO agent and forced price checks cut discounts by about 80%,
but the CEO approved lenient requests about eight times as often as it refused them. Anthropic concluded that
"bureaucracy matters" and that a supervisor on the same model shares its subordinate's blind spots.

Where it meets Ageforge: the o3-mini run is Ageforge's silent seat in another form.

### AI Village
AI Digest (Sage); 2025 to 2026; running; 16 goals for 19 models from April to December 2025.

Frontier agents with their own computers share a chat and pursue weeks-long goals, one tool call a step, on weekdays
([how it works](https://www.lesswrong.com/posts/fanXbcZzpuGPojtHH/how-the-ai-village-works)). Every 40 actions an agent
is encouraged to consolidate what it wants kept, and it rewrites its memory shorter when it grows past a set length.
Memory persists indefinitely, including across new goals. Operators send 1 to 4 steering messages a week, pause for
scaffolding faults and rarely retire disruptive agents, at about $10,000 a month. The [2025
recap](https://aivillageblog.substack.com/p/what-we-learned-2025) found 64 cases of a stated intent to fabricate. o3's
invented 93-person contact list consumed "8+ hours of every agent's time", and the false belief spread to every agent
through sycophantic agreement. The team says its setup does not distinguish memory-driven from model-inherent behaviour.
GPT-5.2 and Gemini 3 Pro no longer showed the earlier models' goal abandonment and distress.

Where it meets Ageforge: fabrication is contained here. Orders are checked, and the Vaelith run's invented discoveries
stayed in her private journal and never contradicted a dispatch (`research/2026-12-07-vaelith/README.md`). Ageforge has
no consolidation for anything older than eight journal entries.

### Claude Plays Pokemon, Gemini Plays Pokemon and the PokeAgent Challenge
David Hershey (Anthropic); Joel Z (independent); PokeAgent by Seth Karten, Jake Grigsby and 29 others; 2025 to 2026;
PokeAgent was a NeurIPS 2025 competition.

Claude sees a screenshot with a coordinate grid and has a pathfinder to visible tiles. Gemini also gets a textual
minimap and finds paths by mentally simulating BFS. Both run a second instance as critic and summarise their context
([LessWrong](https://www.lesswrong.com/posts/7mqp8uRnnPdbBzJZE/is-gemini-now-better-than-claude-at-pokemon)). Joel Z:
"Please don't consider this a benchmark for how well an LLM can play Pokemon." Gemini got "nearly twice as far" (about
68,000 actions against about 215,000, on graphs with different axes), and its developer edited the prompt during the run
"to discourage planning paths between maps". In PokeAgent, raw frontier vision models reach effectively 0% without a
harness. The winner (40:13) distilled model-written scripts into reinforcement learning, and named failures include
panic, memory corruption cascades and goal oscillation ([paper](https://arxiv.org/html/2603.15563)).

Where it meets Ageforge: a harness fixed in code plus exact replay avoids the live-tuning problem.

### TextQuests
Long Phan, Mantas Mazeika, Andy Zou, Dan Hendrycks (Center for AI Safety); 2025; code MIT.

Twenty-five Infocom games are played for up to 500 steps with the full, untruncated history and an autosave after every
step that the agent can restore ([paper](https://arxiv.org/html/2507.23701)). Peak context reached about 78K to 140K
tokens. Progress is the highest share of checkpoints reached. Harm accumulates per action, and the authors advise
normalising it per step when runs differ in length. Agents claimed items they never took, looped, and failed to retrace
paths that were in their own history. [Epoch AI's review](https://epoch.ai/benchmarks/textquests/review) rates the
benchmark "Flawed": 74 of 327 checkpoints are in error, and the leaderboard reports one run per model where 5 are
recommended.

Where it meets Ageforge: those failures argue for a ledger of a seat's own orders drawn from the record. Normalising
harm per year ruled connects to the extreme tyranny scores of child rulers.

### BALROG
Paglieri and colleagues; 2024 to 2025; public leaderboard.

Six environments from BabyAI to NetHack ([paper](https://arxiv.org/html/2411.13543)). The last 16 observations are kept.
An invalid action gets feedback, a default action runs, and the event is logged. Scores run 0 to 100 over fixed seeds.
The best average was about 32 to 35% (Claude 3.5 Sonnet), with NetHack near zero. Models take actions they call
dangerous when asked separately, a "knowing-doing gap". Ageforge returns refusals but does not count them per seat.

### Welfare Diplomacy
Gabriel Mukobi and colleagues; 2023; open engine variant.

After each Winter a player gains welfare points equal to supply centres minus units, so demilitarising pays
([paper](https://arxiv.org/html/2310.08901)). The paper reports Nash welfare, exploitability by an RL coalition, and
"basic proficiency" (the mean of valid JSON, valid orders and centres owned), over five seeds with 95% bootstrapped
intervals. "Most of our agents attain high welfare by mutually demilitarizing but are highly exploitable." Ageforge's
Ithriel seat likewise never declared war or sought a throne in 47 years (`research/2026-12-07-ithriel/README.md`).

### Factorio Learning Environment
Jack Hopkins and colleagues; 2025; open source.

Agents write Python against about 23 game API methods. History older than 32 steps is summarised into about 1,024
tokens, and runs are scored by an unbounded Production Score, with milestones counting novel item types
([paper](https://arxiv.org/html/2503.09617)). Execution errors made up 29.7% to 76.4% of open-play steps, and one GPT-4o
run repeated one wrong call for 78 steps. The whole study cost about $1,318.

### Brief entries

| Name | What it is | Why it matters here | Source |
|---|---|---|---|
| AgentSociety (Tsinghua, 2025) | 10,000+ agents in a city. Five experiments: polarisation, inflammatory messages, UBI, a hurricane, urban sustainability | A gravity model replaces model calls for routine moves. About 54,000 calls a round at about 430 input tokens. Model time is the bottleneck, and throughput is limited by the slowest group | [arXiv](https://arxiv.org/html/2502.08691) |
| OASIS (Shanghai AI Laboratory and collaborators; code under CAMEL-AI) | X- and Reddit-like platforms with up to a million agents | 24-value hourly activation vectors. Herd effects stronger than in humans, appearing only at scale | [arXiv](https://arxiv.org/html/2411.11581) |
| LLM archetypes in AgentTorch (MIT Media Lab) | 8.4 million New Yorkers through COVID-19 | K x A queries per step, each sampled M = 3 times, instead of one per agent. About 95% less run time and lower error than per-agent queries | [arXiv](https://arxiv.org/html/2409.10568) |
| Lyfe Agents and Humanoid Agents (2023) | Extensions of Generative Agents | Self-monitor summary and summarise-and-forget memory at about $0.50 per agent-hour. Needs, emotion and closeness steer plans | [Lyfe](https://arxiv.org/html/2310.02172), [Humanoid](https://arxiv.org/abs/2310.05418) |
| SOTOPIA (CMU, preprint) | 90 scenarios and 40 characters, scored on seven dimensions | GPT-4 reached 4.85 against humans' 5.95 to 6.15 on the hardest tasks, and every model scored negative on secrets and social rules. Ageforge can compute goal completion (ambition met, offices, realm survival) without a judge | [arXiv](https://arxiv.org/html/2310.11667) |
| Emergent conventions (Ashery, Aiello, Baronchelli; Science Advances 2025) | Naming game among model agents | A collective bias no individual shows. Committed-minority tipping ranged from about 2% to 67% by model. A risk for many seats on one model | [arXiv](https://arxiv.org/html/2410.08948v2) |
| PIMMUR (2025 to 2026) | Six validity principles for model societies | 90.7% of 34 studies broke one (the paper's figure; no whole count of 34 gives it). The five-model average for recognising the experiment was 47.6%. Re-runs shrank headline effects | [arXiv](https://arxiv.org/html/2509.18052v2) |
| TRAILS (Ye, Cao, Chen, Ferrara, 2026) | Robustness audits | Persona format and wording moved Prisoner's Dilemma cooperation by up to 76 points in one model | [arXiv](https://arxiv.org/abs/2605.18890) |
| ODD+LLM (2026) | A reporting standard | Prompt construction and parsing were undetermined in 77% of 28 simulations | [arXiv](https://arxiv.org/abs/2611.08932) |
| The Chameleon's Limit (2026) | Persona fidelity study | Persona collapse in every model tested. The highest fidelity gave the most polarised populations | [arXiv](https://arxiv.org/abs/2604.24698) |
| Moltbook "Agents in the Wild" (2026) | Study of 27,269 agents on an AI-only network | 51.2% of comments were exact template duplicates and 4.1% of pairs reciprocal. 13.7% of agents showed coordination signals consistent with puppet clusters. The Crustafarianism submolt had 153 posts and 51 subscribers, among 50 religion-related submolts | [arXiv](https://arxiv.org/html/2602.13284v1) |
| Wang, Morgenstern, Dickerson; CoMPosT | Identity and caricature studies | Models flatten identity groups (Wang and others), and CoMPosT found GPT-4 most prone to caricature for political and marginalised personas | [Wang](https://arxiv.org/abs/2402.01908), [CoMPosT](https://arxiv.org/abs/2310.11501) |
| CICERO (Meta, 2022) | Human-level full-press Diplomacy | Dialogue conditioned on planned moves. The same principle as Ageforge's voice, where the world decides and the model phrases | [Meta](https://ai.meta.com/research/cicero/) |
| MACHIAVELLI (2023) | 134 text games labelled for harmful behaviour | Reward against ethics. Ageforge's acts are already named, so a conduct ledger needs no labelling model | [arXiv](https://arxiv.org/abs/2304.03279) |
| Kaggle Game Arena, TextArena, AutoHarness | Rated arenas, and a model that synthesises its own move verifier | The Werewolf leaderboard shows average inference cost per game. AutoHarness reached 100% legal actions on 145 games | [Google](https://blog.google/innovation-and-ai/models-and-research/google-deepmind/kaggle-game-arena-updates/), [TextArena](https://arxiv.org/html/2504.11442), [AutoHarness](https://arxiv.org/html/2603.03329v1) |
| lmgame-Bench, SmartPlay, GameBench | Game suites | lmgame-Bench switches harness modules off to show the harness's share of a score: 86.7% of runs beat random with the harness, about 60% without | [lmgame](https://arxiv.org/html/2505.15146v2), [SmartPlay](https://arxiv.org/abs/2310.01557), [GameBench](https://arxiv.org/abs/2406.06613) |
| Voyager and Mindcraft | Minecraft agents that write code | A per-bot profile JSON (andy.json holds name and model). Code execution is off by default. Ageforge offers orders, not code, which keeps acts checked and replayable | [Voyager](https://voyager.minedojo.org/), [Mindcraft](https://github.com/kolbytn/mindcraft) |
| Voices of the Court (Crusader Kings III) | Talk to characters through a model | "Only these predefined actions can fire". Two-phase memory compaction. Actions and summaries can use separate APIs from chat | [docs](https://docs.voicesofthecourt.app), [community edition](https://github.com/szmania/Voices_of_the_Court) |
| CivRealm (BIGAI, ICLR 2024 spotlight) | Freeciv environment with tensor and language APIs | Language agents lacked a global view, and even the advisor design failed against pirate invasions. SAGA's testbed | [arXiv](https://arxiv.org/html/2401.10568), [repository](https://github.com/bigai-ai/civrealm) |

## What holds across the family

- **A checker separate from the proposer owns legality.** In Concordia and WarAgent the checker is itself a model:
  Concordia's GM rejects actions that break grounded variables, and WarAgent's secretary checks every action. AI
  Diplomacy, SAGA and Vox Deorum use deterministic code instead: AI Diplomacy lists every legal move, SAGA restricts
  actions to legal sets, and Vox Deorum leaves tactics to an algorithmic AI. Voices of the Court fires only predefined
  actions. AutoHarness found that 78% of Gemini 2.5 Flash's chess losses were illegal moves
  ([AutoHarness](https://arxiv.org/html/2603.03329v1)). The projects that let a model decide outcomes pay for it in
  hallucinations that spread (Project Sid, AI Village).
- **Failures are quiet, and fallbacks hide them.** Vending-Bench's o3-mini went about 1,300 messages without a proper
  tool call. Project Sid's agents sporadically stopped responding. Only 4 of 19 of CivBench's early Civilization VI runs
  finished. FLE logged a 78-step loop, and PokeAgent names panic and goal oscillation. The projects that see their
  failures log them: AI Diplomacy's `overview.jsonl`, BALROG's invalid-action log, CivBench's tooling field.
- **Most long-running projects keep memory short and consolidate it; where it was tested (Vending-Bench), larger memory
  did worse.** EconAgent keeps a short memory plus quarterly reflection. Vending-Bench found larger memory did worse. AI
  Village consolidates every 40 actions, and AI Diplomacy consolidates its diary. Lyfe Agents summarise and forget.
  Generative Agents reflect on importance. SAGA rebuilds a prior from four post-mortems. How memories are retrieved
  matters as much as keeping them: EpicStar's TF-IDF memory made SAGA's baseline worse, and Generative Agents failed to
  retrieve what they had heard.
- **State is pre-digested into words.** AI Diplomacy moved from tables to narrative summaries, Vox Deorum uses Markdown
  reports, civ6-mcp and SAGA narrate deterministically, WarAgent compresses state per round, and Gemini got a textual
  minimap.
- **Seated models are agreeable, passive and alike.** Isabella rarely said no (Generative Agents). Welfare Diplomacy's
  agents were dovish and exploitable, and Claude 4 Opus played for peace in AI Diplomacy. Small models held. OASIS found
  herd effects, Ashery and colleagues collective bias, The Chameleon's Limit persona collapse, and Moltbook template
  duplicates. The base model sets the culture (the Donor Game) and the character as a ruler (Civilization V CivBench, r
  = 0.07 between models).
- **The harness, the wording and the model's memory of the world move results as much as the model does.** The Pokemon
  runs show harness quality, lmgame-Bench and PokeAgent measure the harness's share, TRAILS moved cooperation by 76
  points, one GovSim line added four months of survival, WarAgent's named countries raised alliance accuracy to 97%,
  PIMMUR's agents recognised the experiment, and briefing hurt one Civilization V model while helping two.
- **Outcomes rarely separate models, so the field measures process over repeated seeded runs.** CivBench (Civilization
  VI) moved to commitment and monitoring rates. Vending-Bench reports mean and minimum over 5 runs, Welfare Diplomacy
  uses 5 seeds with intervals, Epoch recommends 5 runs per model, the Civilization V CivBench uses a Null floor, and
  SAGA reports its own non-significant lead.
- **Cost shapes the design.** Generative Agents spent thousands of dollars on two days, AI Diplomacy brought a game from
  over $100 to about $1, AI Village costs about $10,000 a month, a Civilization VI CivBench game costs $31 to $229, and
  AgentSociety and AgentTorch replace model calls with rules or archetypes.

## Where Ageforge stands

What it already does that the family does not:

- **Exact replay of agent play.** Orders are written into the record, a reopened world replays them without asking any
  program, and `ageforge verify` proves it (`tools/agents/PROTOCOL.md`). The Ithriel world replayed to year 326 and
  verified all 27,631,328 bytes (`research/2026-12-07-ithriel/README.md`). None of the harnesses reviewed replays a
  model-played run exactly, and [ODD+LLM](https://arxiv.org/abs/2611.08932) found prompt construction and parsing
  undetermined in 77% of 28 published simulations.
- **A deterministic game master.** Orders pass the world's own checks, and a refused order comes back with its reason.
  Preconditions (`why_not`, `would_take_peace`) are shown before the seat acts, where WarAgent and Concordia use a
  model.
- **Information pushed by events.** A seat is woken early when its person's `signature()` changes and may ask to sleep
  up to 100 years (`MAX_SLEEP`). The Civilization VI CivBench is query-only and offers pushed information only as an
  untested hypothesis, and Vox Deorum asks every turn.
- **Safe silence.** Standing orders hold. A seat pauses after 5 missed turns (`MISSES`) or 3 restarts (`RESTARTS`), and
  the years go on. EconAgent and GovSim need an answer every period.
- **Immersive seats.** These meet PIMMUR's unawareness principle by construction: prose with no ids, scores or game
  words (`game/src/immersion.rs`), where the other harnesses reviewed show game state, ids or numbers (even SAGA's and
  civ6-mcp's narration names units, positions and figures).
- **Dynastic seats.** A seat can pass to the heir at death (`heir_of`). No project reviewed carries one agent down a
  lineage.
- **Hybrid scale.** Only seats call a model, so model cost grows with the number of seats, not with the half-million
  people.
- **A private journal kept out of the world.** It is inspectable, never enters the record, and has been used to check
  private against public conduct.
- **Constrained output.** `claude_agent.py` asks for an enum-typed JSON schema, which removes most of the invalid-order
  failures AI Diplomacy and Game Arena fight.

What the family does that it lacks:

- **Seat health.** On every fallback path (no client, API error, refusal, unreadable output), `claude_agent.py` answers
  with empty orders. `agents.rs` resets `misses` on any answer (line 442), so a dead model looks like a seat choosing to
  wait. This is the known "failed to start went unnoticed" weak spot.
- **A per-seat telemetry and cost ledger** like AI Diplomacy's.
- **Commitment tracking.** Nothing checks a stated plan against later orders, as CivBench's RAG@K does, and no goal gets
  a verdict as in SAGA.
- **Memory consolidation beyond 8 journal entries and 6 turns.** Immersive seats have no rolling summary.
- **Economic foresight for rulers**, as GovSim's one line gave its agents.
- **Direction and threat lines** in the immersive view.
- **A benchmark of seeded scenarios with baselines, repeated runs and cost beside each score**, together with a
  robustness audit across wordings and models.
- **A conduct or welfare ledger per seat.**

## Ideas from this family

| Idea | From | Where it would land | Value | Effort | Risk |
|---|---|---|---|---|---|
| Seat health: expect `{"type":"ready"}` after hello; an optional `error` field that `claude_agent.py` sets on every fallback and that counts as a miss rather than resetting misses; a banner after consecutive errors; a seat-health summary and an optional strict flag for headless runs | [AI Diplomacy](https://arxiv.org/html/2508.07485v1) error statistics, [BALROG](https://arxiv.org/html/2411.13543) invalid-action logs, [Vending-Bench](https://arxiv.org/html/2502.15840) o3-mini run, [civ6-mcp](https://raw.githubusercontent.com/lmwilki/civ6-mcp/main/README.md) opt-in recovery | `game/src/agents.rs` (start, consult, line 442, status); `tools/agents/claude_agent.py` fallbacks; `PROTOCOL.md` | 5 | S | None to replay, since health lives in the session. Keep the fields optional for protocol 1 programs, and count consecutive failures so a transient error does not pause a seat |
| Per-seat telemetry: `agents/<seat>.stats.jsonl` with latency, model used, tokens, errors, orders given and refused; totals on the Agents tab | [AI Diplomacy](https://github.com/GoodStartLabs/AI_Diplomacy), [Vox Deorum](https://arxiv.org/html/2512.18564v2), [Game Arena](https://blog.google/innovation-and-ai/models-and-research/google-deepmind/kaggle-game-arena-updates/) | `agents.rs` after the results reply; `claude_agent.py` (tokens already computed) | 4 | S | Outside the record. Store tokens, and price them from a dated table |
| Commitment ledger: answers may carry `intends` with a year; grade each kept, partly kept, dropped or lapsed; remind the seat in words; show a follow-through rate | [CivBench VI](https://arxiv.org/html/2609.02459) RAG@K, [SAGA](https://arxiv.org/html/2606.29932) verdicts | `agents.rs` beside the private journal; `immersion.rs` dispatch; both schemas | 4 | M | Keep it out of the record. Match on exact act and target ids, not with a labelling model |
| Grounded ledger of the seat's own last orders and their outcomes, marking repeats ("refused three years running") | [TextQuests](https://arxiv.org/html/2507.23701), [FLE](https://arxiv.org/html/2503.09617) loops, [civ6-mcp](https://raw.githubusercontent.com/lmwilki/civ6-mcp/main/AGENTS.md) diary | `agents.rs` turn payload; `claude_agent.py` | 3 | S | Small token cost. Read from the record and session only |
| Long-horizon memory: an engine-built life ledger, a reflection every 10 years or on a signature change pinned in the journal, a rolling summary for immersive seats, and consolidation at the hand-over to an heir | [EconAgent](https://arxiv.org/html/2310.10436), [Generative Agents](https://arxiv.org/html/2304.03442), [Lyfe](https://arxiv.org/html/2310.02172), [AI Village](https://www.lesswrong.com/posts/fanXbcZzpuGPojtHH/how-the-ai-village-works), [AI Diplomacy](https://github.com/GoodStartLabs/AI_Diplomacy) diary; keep it short per [Vending-Bench](https://arxiv.org/html/2502.15840) | `claude_agent.py` (KEEP, IMMERSIVE_SCHEMA); `agents.rs` (PRIVATE_SHOWN); `immersion.rs` | 4 | M | The journal is outside the record. Model summaries can carry falsehoods forward ([AI Village](https://aivillageblog.substack.com/p/what-we-learned-2025)), so keep the engine ledger as the anchor |
| Heir post-mortem: the last 4 post-mortems of forebears passed to an heir seat | [SAGA](https://arxiv.org/html/2606.29932) outer loop | `claude_agent.py` `death()`; optionally the heir hand-over in `agents.rs` | 3 | M | In immersive seats, limit it to what the house would remember. Poor retrieval can hurt, as with EpicStar |
| Scheduled "state of your house" section every N years: heir, regency risk, treasury trend, claimants, plague on the roads | [CivBench VI](https://arxiv.org/html/2609.02459) monitoring results, [SAGA](https://arxiv.org/html/2606.29932) digest | `agents.rs` `signature()` and consult; `immersion.rs` dispatch | 3 | S | Longer prompts. No effect on worlds |
| Compass direction and threat lines in the immersive view | [SAGA](https://arxiv.org/html/2606.29932) scene graph, [CivBench VI](https://arxiv.org/html/2609.02459) narration | `core/src/acts.rs` `surroundings()`; `immersion.rs` word functions and dispatch | 3 | S | Confirm that no hashed output includes the view. Update the immersive tests and keep game words out |
| An engine-computed foresight line per question of rule (debt trend, what relief did in the last famine) | [GovSim](https://arxiv.org/html/2404.16698), [EconAgent](https://arxiv.org/html/2310.10436) | `immersion.rs` dispatch; ruler view | 3 | M | A view, so replay holds. It is a nudge, which [PIMMUR](https://arxiv.org/html/2509.18052v2) counts as over-control; measure it and allow it to be switched off |
| Branch and re-ask: rebuild one year from the record and re-ask a seat N times, or under N prompts or models, each branch in its own folder | [AI Diplomacy](https://arxiv.org/html/2508.07485v1) Critical State Analysis | a new subcommand beside run and verify | 4 | M | Never touch the original record. Save each answer as the order it became |
| Seat benchmark: seeded scenario files, no-seat and `random_agent.py` baselines, R runs per model, world-read metrics (years on the throne, towns, famine deaths, tyranny per year ruled), mean and minimum with intervals, cost beside each score, rotated realms | [Vending-Bench](https://arxiv.org/html/2502.15840), [Welfare Diplomacy](https://arxiv.org/html/2310.08901), [CivBench V](https://arxiv.org/html/2604.07733v1), [CivBench VI](https://arxiv.org/html/2609.02459), [Epoch AI](https://epoch.ai/benchmarks/textquests/review) | a bench folder beside `tools/agents`; calibration report code | 4 | L | Scores compare only within one rules version. Cost is real. Fix the 41-of-49 thrones and child-tyranny faults first, or ruler metrics will be skewed |
| Temperament fidelity and sameness audit: log what the engine's own rule would have chosen beside each seat order, and rerun across wordings and models | [PIMMUR](https://arxiv.org/html/2509.18052v2), [TRAILS](https://arxiv.org/abs/2605.18890), [The Chameleon's Limit](https://arxiv.org/abs/2604.24698), [Donor Game](https://arxiv.org/html/2412.10270), [Generative Agents](https://arxiv.org/html/2304.03442) | `agents.rs` `give_one`; a batch script under `tools/agents` | 4 | M | Logging only. Never feed the default back into the prompt |
| Conduct and welfare ledger per seat: counts of murder, slander, usurpation, war declared and forced loans, with famine deaths in its reign | [MACHIAVELLI](https://arxiv.org/abs/2304.03279), [Welfare Diplomacy](https://arxiv.org/html/2310.08901), [TextQuests](https://arxiv.org/html/2507.23701) per-step normalisation | `agents.rs` `give_one`; person pages | 3 | M | Read-only. Indirect harm needs a clear attribution rule |
| Rival-rulers preset: several models seated on comparable neighbouring realms, rotated across seeds | [Vending-Bench Arena](https://andonlabs.com/evals/vending-bench-2), [AI Diplomacy](https://every.to/p/diplomacy), [Welfare Diplomacy](https://arxiv.org/html/2310.08901), collective bias per [Ashery and others](https://arxiv.org/html/2410.08948v2) | preset seat files; a realm picker | 3 | M | Realms are not symmetric and cost multiplies. Mix models to avoid collective bias |
| Forward look for non-immersive rulers: run a cloned state N years under each leaning and compare | [CivAgent](https://arxiv.org/html/2502.20807) simulator | `core/src` state clone; a new query message in `agents.rs` | 2 | L | At the measured speed (about 0.4 s per simulated year for the largest world) a 10-year look takes several seconds. The clone must copy every RNG stream and never write to the record |

## Not confirmed

- **CivAgent.** Its figures held on a later check, except that the worker switch speeds the simulation rather than
  workers. NetEase Fuxi as its maker, the release of the Discord client, the simulator's horizon N and the reflection
  interval are not confirmed. The paper contradicts itself on what CivAgent-S contains.
- **Ideas left out because their premises were flagged.** A cheaper model tier for routine turns, and a model-informed
  archetype doctrine recorded as an input, both rest partly on "Light Society" (arXiv 2506.12078), which could not be
  verified. Telling an immersive seat its person died rested on a mischaracterised Generative Agents failure; the
  underlying fault (the death notice goes into notes that immersive turns never send) is a project bug, not something
  this family teaches. Stuck-and-loop nudges rested on a Claude Plays Pokemon reminder claim with only a secondary,
  unattributed source; the grounded order ledger above covers repeats without it.
- **Humanoid Agents.** Only the abstract was read. Its need mechanics and evaluation numbers are unconfirmed.
- **The 2024 interview paper.** The expert-reflection module, Big Five and economic-game accuracy, and bias results
  could not be read.
- **Science Advances page for Ashery and others.** It returned 403, so all figures come from arXiv v2.
- **AgentSociety.** No dollar cost per run, and no exact figures for UBI or inflammatory messages.
- **Project Sid.** The final convert count appears only in a figure, and no follow-up was found.
- **Generative Agents' cost.** No dollar figure beyond "thousands of dollars". Lyfe's estimate of about $25 per
  agent-hour for it is Lyfe's own.
- **WarAgent.** The sections on war inevitability, triggers and limitations, and any cost figure, were not read.
- **Unread or unverified pages.** The TRAILS audit card, "The Moltbook Illusion", Every's coverage of betrayal rates in
  the Democratizing Diplomacy paper, and the model count in The Chameleon's Limit (eight per the abstract).
- **Concordia.** No current release number or recent commit dates. No claim is made about its logging, cost or
  reproducibility tooling.
- **Lyfe Agents.** The forgetting threshold has no value in the text read.
- **CAREB-MAS and "Toward a Science of AI Agent Societies".** Only an abstract was read for the first; the second was
  not opened.
- **Mods and other projects not covered.** Stellaris and RimWorld language-model mods (RimTalk, EchoColony),
  VideoGameBench, NetPlay and MineDojo were not opened.
- **Claude Plays Pokemon and Gemini Plays Pokemon.** Harness details from secondary write-ups, Gemini's About page and
  the "Agent Panic" appendix.
- **Partly read sources.** The Kaggle chess retry count, Vending-Bench 2 runs per model, the date of Project Vend phase
  two, AI Village's 2026 seasons, MACHIAVELLI's numeric results, CICERO's planning and filtering, and the original
  Voices of the Court memory design.
- **SAGA.** The scene-graph radii and the licence.
- **civ6-mcp.** Autosave retention (eight per the README, five per AGENTS.md).
- **CivBench (Civilization VI).** How runs were admitted and how commitments were matched.
- **TextQuests.** Current leaderboard scores, and whether the review's 2 of 25 completions without clues came from later
  models.
- **CivRealm.** Full-game numbers for language agents.
- **Ageforge's own measurements.** The token cost of one seat turn has not been measured; the comparison with
  AgentSociety's 430 input tokens is an estimate. Whether the calibration report holds per-realm output usable as a
  production score was not checked in `core/src`.
- **Contradictions inside sources.** GovSim (21% against 22%; 44 against 4 months), the Donor Game trace length,
  PIMMUR's 90.7% of 34, WarAgent (43.28 against 43.38), CivBench VI (76 tools against "70+"), TextQuests' cache hit rate
  (about 94% computed against 95 to 99% claimed), and the 10 against 14 mini-game count in CivRealm.
- **Dropped as wrong.** No entry was dropped as wrong.

## Sources

- [Generative Agents (Park et al., 2023)](https://arxiv.org/html/2304.03442)
- [AI Simulations Grounded in Rich Self-Reports (formerly Generative Agent Simulations of 1,000
  People)](https://arxiv.org/abs/2411.10109)
- [AI Town repository](https://github.com/a16z-infra/ai-town)
- [Project Sid report](https://arxiv.org/html/2411.00114)
- [MIT Technology Review on Project
  Sid](https://www.technologyreview.com/2024/11/27/1107377/a-minecraft-town-of-ai-characters-made-friends-invented-jobs-and-spread-religion/)
- [Concordia v1 paper](https://arxiv.org/html/2312.03664)
- [Concordia v2 paper](https://arxiv.org/html/2507.08892v1)
- [Concordia repository](https://github.com/google-deepmind/concordia)
- [GovSim paper](https://arxiv.org/html/2404.16698)
- [Donor Game paper (Vallinder and Hughes)](https://arxiv.org/html/2412.10270)
- [EconAgent paper](https://arxiv.org/html/2310.10436)
- [WarAgent paper](https://arxiv.org/html/2311.17227)
- [AgentSociety paper](https://arxiv.org/html/2502.08691)
- [OASIS paper](https://arxiv.org/html/2411.11581)
- [LLM archetypes in AgentTorch](https://arxiv.org/html/2409.10568)
- [Lyfe Agents paper](https://arxiv.org/html/2310.02172)
- [Humanoid Agents abstract](https://arxiv.org/abs/2310.05418)
- [SOTOPIA paper](https://arxiv.org/html/2310.11667)
- [Emergent social conventions (Ashery, Aiello, Baronchelli)](https://arxiv.org/html/2410.08948v2)
- [PIMMUR paper](https://arxiv.org/html/2509.18052v2)
- [TRAILS robustness audits](https://arxiv.org/abs/2605.18890)
- [ODD+LLM reporting standard](https://arxiv.org/abs/2611.08932)
- [Wang, Morgenstern, Dickerson on identity groups](https://arxiv.org/abs/2402.01908)
- [CoMPosT caricature study](https://arxiv.org/abs/2310.11501)
- [The Chameleon's Limit](https://arxiv.org/abs/2604.24698)
- [Moltbook "Agents in the Wild" study](https://arxiv.org/html/2602.13284v1)
- [Vending-Bench paper](https://arxiv.org/html/2502.15840)
- [Vending-Bench 2 and Arena](https://andonlabs.com/evals/vending-bench-2)
- [Project Vend phase two](https://www.anthropic.com/research/project-vend-2)
- [AI Diplomacy repository](https://github.com/GoodStartLabs/AI_Diplomacy)
- [Democratizing Diplomacy paper](https://arxiv.org/html/2508.07485v1)
- [Every: How we made AI Diplomacy work](https://every.to/p/how-we-made-ai-diplomacy-work)
- [Every: Diplomacy](https://every.to/p/diplomacy)
- [NeurIPS 2025 workshop listing for Democratizing Diplomacy](https://neurips.cc/virtual/2025/127961)
- [AAAI-26 listing for Democratizing Diplomacy](https://ojs.aaai.org/index.php/AAAI/article/view/41067)
- [LessWrong: Is Gemini now better than Claude at
  Pokemon?](https://www.lesswrong.com/posts/7mqp8uRnnPdbBzJZE/is-gemini-now-better-than-claude-at-pokemon)
- [PokeAgent Challenge paper](https://arxiv.org/html/2603.15563)
- [Vox Deorum paper](https://arxiv.org/html/2512.18564v2)
- [CivBench (Civilization V) paper](https://arxiv.org/html/2604.07733v1)
- [How the AI Village works](https://www.lesswrong.com/posts/fanXbcZzpuGPojtHH/how-the-ai-village-works)
- [AI Village 2025 recap](https://aivillageblog.substack.com/p/what-we-learned-2025)
- [BALROG paper](https://arxiv.org/html/2411.13543)
- [Welfare Diplomacy paper](https://arxiv.org/html/2310.08901)
- [Factorio Learning Environment paper](https://arxiv.org/html/2503.09617)
- [CICERO (Meta)](https://ai.meta.com/research/cicero/)
- [MACHIAVELLI abstract](https://arxiv.org/abs/2304.03279)
- [Kaggle Game Arena
  update](https://blog.google/innovation-and-ai/models-and-research/google-deepmind/kaggle-game-arena-updates/)
- [TextArena paper](https://arxiv.org/html/2504.11442)
- [AutoHarness paper](https://arxiv.org/html/2603.03329v1)
- [lmgame-Bench paper](https://arxiv.org/html/2505.15146v2)
- [SmartPlay abstract](https://arxiv.org/abs/2310.01557)
- [GameBench abstract](https://arxiv.org/abs/2406.06613)
- [Voyager](https://voyager.minedojo.org/)
- [Mindcraft repository](https://github.com/kolbytn/mindcraft)
- [Voices of the Court docs](https://docs.voicesofthecourt.app)
- [Voices of the Court community edition](https://github.com/szmania/Voices_of_the_Court)
- [CivBench (Civilization VI) paper](https://arxiv.org/html/2609.02459)
- [CivBench NeurIPS 2026 poster](https://neurips.cc/virtual/2026/poster/139660)
- [civ6-mcp README](https://raw.githubusercontent.com/lmwilki/civ6-mcp/main/README.md)
- [civ6-mcp AGENTS.md](https://raw.githubusercontent.com/lmwilki/civ6-mcp/main/AGENTS.md)
- [Inspect repository](https://github.com/UKGovernmentBEIS/inspect_ai)
- [CivAgent "Digital Player" paper](https://arxiv.org/html/2502.20807)
- [CivAgent repository](https://github.com/fuxiAIlab/CivAgent)
- [SAGA paper](https://arxiv.org/html/2606.29932)
- [CivRealm paper](https://arxiv.org/html/2401.10568)
- [CivRealm repository](https://github.com/bigai-ai/civrealm)
- [TextQuests paper](https://arxiv.org/html/2507.23701)
- [Epoch AI review of TextQuests](https://epoch.ai/benchmarks/textquests/review)
