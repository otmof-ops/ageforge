# Language in simulations: research (2026-12-08)

How other simulations join a language model to a character's dialogue, and
what Ageforge adopted from them. The question was how to make the player's
words heard and the other's words answered, in one composed turn, without
breaking the record-and-replay guarantee. Three bodies of work (shipped games
and mods, papers on generative agents and role-play, and the pre-model craft
of conversation) agree on one shape: the engine owns state, the model speaks
or classifies, and the voicing is checked deterministically before it
reaches the world. Ageforge's `talk()` and voice program were built from
that shape.

## 1. What holds across all three bodies of work

### The engine owns state; the model only speaks or classifies

The systems that have held up in the field all draw a hard line between
state and speech. In [PUBG Ally](https://developer.nvidia.com/blog/how-krafton-built-pubg-ally-a-co-playable-character-powered-by-nvidia-ace/),
the prompt tells the model that its observation tools return the only ground
truth for the match; the model interprets and speaks, but the engine owns
the win condition. In [Hidden Door](https://aigamechangers.substack.com/p/the-machine-is-not-itself-creative),
Mason reports that 16 tasks run per turn and "not all LLMs, by far"; many are
classic classifiers over a Postgres game state. [Inworld](https://docs.inworld.ai/llms.txt)'s
Goals and Actions make the same split: `say_verbatim` renders exact text
supplied by the client and `instruction` lets the model phrase it, but never
both for the same slot. [Concordia](https://arxiv.org/abs/2312.03664)'s
Game Master checks the physical plausibility of any proposed action against
grounded variables and rejects what violates them. Project Sid's
[PIANO](https://arxiv.org/abs/2411.00114) architecture routes every decision
through a Cognitive Controller which then broadcasts to the speaking modules,
so that the chat module cannot say "Sure thing!" while the action module
picks "explore". Façade's architecture made the same choice two decades
earlier: understanding is dialog management, not speech ([Mateas and
Stern 2004](https://www.cp.eng.chula.ac.th/~vishnu/gameResearch/story_november_2005/MateasSternTIDSE04.pdf)).

The counter-example is [Where Winds Meet](https://allthings.how/where-winds-meet-and-ai-how-the-mmos-chatbot-npcs-work/).
Its chat NPCs output text plus a fixed set of in-game flags, and players
drove the flags by typing parenthetical stage directions: an NPC accepts
that a riddle has been solved or a cat has been given, because its chat
layer scored the claim and the engine trusted the score
([PCGamesN](https://www.pcgamesn.com/where-winds-meet/npc-chatbots-gaming),
[Kotaku](https://kotaku.com/where-winds-meet-ai-npc-llm-chatgpt-steam-2000650074)).
[Friends & Fables](https://fables.gg/blog/how-franz-works) runs
"post-processing models" that read the narration and decide state updates,
and its own post admits "the AI can make mistakes". The lesson across the
three bodies of work is that a model-set flag is a bug.

### Plan, then realize

The split appears in the neural generation literature as "plan, then
realize". [Moryossef, Goldberg and Dagan 2019](https://arxiv.org/abs/1904.03396)
show that symbolic planning plus neural realization improves reliability and
adequacy while keeping fluency. [Narayan et al. 2021](https://arxiv.org/abs/2104.07606)
use an entity chain as the plan, so unsupported entities can be deleted
before generation. The games that ship the best dialogue do the same thing.
[Ryan, Mateas and Wardrip-Fruin 2016](https://dl.digra.org/index.php/dl/article/download/798/798)
say it plainly: "the dialogue manager decides what a character will say, an
external content source will decide how". PUBG Ally keeps a stable cache
prefix and only lets "the relevant real-time information" change each turn.
Hidden Door's independent reviewer Ian Bicking, after his
[design review](https://ianbicking.org/blog/2025/08/hidden-door-design-review-llm-driven-game),
puts the fix as "outline before prose, and enforce consistency in code".
Dead Meat's "bully system" is described as
"hyper-directive, author-based control over what AI can do at the point of
generation" ([CoSTAR casebook](https://costar-foresight-lab.github.io/ai-casebook/case-studies/posts/dead-meat/index.html)).

**Conflict flagged:** [Figueiredo and Elumeze 2025](https://arxiv.org/abs/2510.25820)
found no reliable difference between tight and loose scaffolds in a voice
detective game (N = 10, all p > .30), but tight scaffolds scored higher on
"repetitive or unnatural content" (3.43 vs 2.57) and made suspects less
believable. Too much plan hurts an improvising character; the plan has to
be ordered content, not scripted wording. Ageforge's plan is beats and
numbers to keep, not the line itself.

### Verbatim slots for sums, names, and dates

The pre-model craft calls this "verbatim content". [Clark and Brennan 1991](https://collablab.northwestern.edu//CollabolabDistro/nucmc/ClarkAndBrennan-GroundingInCommunication-1991.pdf)
note that numbers and proper nouns travel in conventional groupings, and
that getting them wrong is a common grounding failure. Inworld's
[Goals and Actions](https://docs.inworld.ai/llms.txt) carry the same idea
into the model era: parameters from the client fill placeholders, and
`say_verbatim` is exact text. PUBG Ally reads a curated dictionary of items
and rules through a lookup tool, so the model never guesses the name of a
weapon. Dead Meat points at the same need by its opposite: a free model gets
"stuck in narrative loops" and invents loose paraphrases
([PreMortem](https://premortem.games/?p=4206)). Mantella's docs warn that
smaller models "struggle with summarizing"
([Mantella docs](https://art-from-the-machine.github.io/Mantella/)); every
retelling that is not slotted drifts.

### Deterministic validation and fallback

The systems that keep their characters in the world put a check after the
model, not in front of it, and keep a scripted line ready. SceneCraft
regenerates invalid structured output ([Kumaran et al. 2023](https://par.nsf.gov/servlets/purl/10475059)).
[Dušek, Novikova and Rieser 2019](https://arxiv.org/abs/1901.07931) report
that sequence models "often fail to correctly express a given meaning
representation" without semantic control, and that hand-engineered systems
can win on quality and diversity. [Suck Up!](https://community.openai.com/t/vampire-game-where-you-convince-llm-to-let-you-in/604295)'s
author measured that multi-shot checking against hallucination would cost
"5 to 10 seconds" per reply, which is why a deterministic code check in a
fraction of a second is the standard. Fortnite's AI Darth Vader was given
"three layers of safety filters"; players tricked it into slurs within hours
and Epic hotfixed "this word specifically"
([Decrypt](https://decrypt.co/320500/fortnite-ai-powered-darth-vader-saying-slurs)).
A denylist of bad outputs will always be chased; a whitelist of allowed
content, measured against a plan, is bounded by the plan.

[Sadeq et al. 2024 (RoleFact)](https://arxiv.org/abs/2406.17260) raise
factual precision by 18% and reduce temporal hallucination by 44% through
post-generation checks. [Mian et al. 2026](https://arxiv.org/abs/2611.05427)
map 42 papers and find that only 2 of them have runtime guardrails; this is
the most common gap in the field.

### The thread, and obligations

Pre-model craft has the clearest picture of how a conversation holds
together. [Ryan, Mateas and Wardrip-Fruin 2016](https://dl.digra.org/index.php/dl/article/download/798/798)
puts obligation first, then goal, then a topic or small talk in a lull.
[Threaded Conversation](https://raw.githubusercontent.com/i7/extensions/master/Chris%20Conley/Threaded%20Conversation.i7x)
tracks the current, previous and "grandparent" quip, queues NPC follow-ups
at four precedences, and drops optional ones when the player changes the
subject so a character does not stubbornly revert. Façade's beat goals have
a "gist point" and a "reestablish" line ("So, I was going to say, about
Italy...") so interruption and return are first-class
([Mateas and Stern 2005](https://cdn.aaai.org/AIIDE/2005/AIIDE05-016.pdf)).
Versu's practices "describe a recurring social situation" and provide
continuity; a long pause wipes out conversation state
([Evans and Short 2014](https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf),
[Short](https://emshort.blog/2013/02/26/versu/)).

Agent papers find the same. [Lyfe Agents](https://arxiv.org/abs/2310.02172)
report that without option commitment, conversations ran about three times
shorter (23.8 s vs 70.3 s). Park et al. 2023's planning layer cascades from
a 5-8 chunk day sketch to 5-15 minute actions. Conversation analysis
grounds the rule: an adjacency pair's first part makes the second "conditionally
relevant as the next turn", and an irrelevant next turn is evidence of
misunderstanding (Schegloff, summarized in
[Clark and Brennan](https://collablab.northwestern.edu//CollabolabDistro/nucmc/ClarkAndBrennan-GroundingInCommunication-1991.pdf),
p. 132). "Uh huh" and its cousins are not acceptance; they
"pass an opportunity to produce a full turn" and signal that an extended
unit of talk is underway ([Schegloff 1982](https://conversationanalysis.org/mp-files/discourse-as-interactional-achievement-some-uses-of-uh-huh-and-other-things-that-come-between-sentences.pdf),
p. 81). A continuer under an open request is not a yes.

### Composed turns

One turn, several moves. Ryan's lines "may perform multiple (potentially
very many) dialogue moves" and may obligate the other party to a move on a
later turn. Versu quips are "a text template together with a collection of
possible effects"; one line can communicate a belief, shift an emotion and
count as an act others react to. Comme il Faut's realization string is
chosen among eligible instantiations by salience, "correlated to the
complexity, or strictness" of its precondition
([McCoy et al. 2014](https://cs.uky.edu/~sgware/reading/papers/mccoy2014cif.pdf),
p. 100). Schegloff and Sacks 1973's "Opening Up Closings" shows that a
closing section is one unit with optional components (arrangements,
reinvocation, "Thank you") ending in the terminal exchange, and new topics
enter only by fitting old material
([Schegloff and Sacks 1973](https://conversationanalysis.org/mp-files/opening-up-closings.pdf),
pp. 317-319). An apology, a thanks, and a farewell delivered as three
separate lines read as three bots.

### Repair

Façade's rule is "err on the side of being overly permissive", and it
prefers some response over "some form of 'huh?'". Its catch-all
`DASystemCannotUnderstand` is handled with a tiered mix-in, not silence.
Conversation analysis puts a preference for stronger, more specific
repair initiations
([Kendrick 2015](https://www.frontiersin.org/article/10.3389/fpsyg.2015.00250),
summarizing Schegloff, Jefferson and Sacks 1977): a partial repeat beats a
bare "huh?", and a candidate understanding beats a partial repeat. Event[0]
reduces input to semantic tags, resolves "open it" through short-term
memory, and excuses failure by the fiction
([Game Developer on Event[0]](https://gamedeveloper.com/design/making-a-chatbot-that-drives-a-narrative-in-sci-fi-exploration-game-i-event-0-i-)).
James Ryan's belief system makes repair playable: every belief carries
evidence, a strength and an accuracy flag; a contradicting claim is adopted
only if stronger than the current belief, otherwise kept as a candidate
([Ryan et al. 2015](https://cdn.aaai.org/ojs/12825/12825-52-16341-1-2-20201228.pdf),
pp. 58-60). Dwarf Fortress makes a retold lie believable because NPCs react
to the information they are given ([wiki](https://dwarffortresswiki.org/index.php/Rumor)).

### Repetition

[Threaded Conversation](https://raw.githubusercontent.com/i7/extensions/master/Chris%20Conley/Threaded%20Conversation.i7x)
tracks said-before per person-quip pair; a repeatable quip, once exhausted,
"stops being suggested". CiF stores every exchange with time, labels and
realization in a social-facts database that later lines can quote. Hades
weights lines so a character opens a conversation once a run (search
excerpt of a GDC summary; [Game Developer](https://gamedeveloper.com/design/how-supergiant-weaves-narrative-rewards-into-i-hades-i-cycle-of-perpetual-death)).
The Valve wiki lists `norepeat`, `sequential`, `permitrepeats` and
`applycontext` options on response groups (search excerpt only).
[Lyfe Agents](https://arxiv.org/abs/2310.02172) uses a "Summarize-and-Forget"
memory that drops near-duplicate memories. The common point is that
repetition is a measured property; without measurement, every long-running
system drifts into it.

### Grounding in the world

[Akoury, Yang and Iyyer 2023](https://aclanthology.org/2023.findings-emnlp.151),
on Disco Elysium with GPT-4 fed the game state as Lua script, found that
32% of rated GPT-4 lines were judged illogical by at least one player once
the next line was shown; 61% of judgements preferred the human line, 67% on
flow and 61% on logical consistency. Faithful paraphrases tied. Hidden Door
found character traits dominating output far beyond their weight, and
attributes going unvalidated ("friendly" and "rival" coexist). Park 2023's
agent says a neighbor "authored Wealth of Nations". Inworld's enterprise
"Fourth Wall" draws from configured categories (locations, brands,
scientific knowledge, time periods) to keep characters "only drawing from
knowledge that exists in their world"
([Contextual Mesh](https://inworld.ai/contextual-mesh)). Oblivion's Radiant
Conversations pulled random snippets from one pool shared by chatter and
"Rumors" ([UESP summary](https://en.uesp.net/wiki/Oblivion:Radiant_Conversations),
search excerpt); turns not conditioned on the previous turn produce the
well-known non sequiturs.

### Knowledge bounds by construction

[Ahn et al. 2024 (TimeChara)](https://arxiv.org/abs/2405.18027) is the
clearest study of this. All baselines score at 51% or below on future
questions; naive retrieval made it worse at 33.5%; a "Narrative-Experts"
pipeline with separate temporal and spatial checks reached 94.5%, up from
46.0% for the GPT-4o baseline. Withholding beats retrieval. [Character-LLM](https://arxiv.org/abs/2310.10158)
calls the complement "protective experiences", teaching a character to
profess ignorance (Beethoven asked for Python).

### Register

Every reviewed study on period style finds the same:
[Underwood, Nelson and Wilkens 2025](https://arxiv.org/abs/2505.00030)
report that prompting a modern model with period examples did not produce
period style, and fine-tuning fooled an automated judge but not human
readers. [Chronologic](https://arxiv.org/abs/2609.23178) extends this across
1831-1930 and finds no fully convincing model. [PersonaGym](https://arxiv.org/abs/2407.18416)'s
"Linguistic Habits" was the hardest of its tasks, and larger models did not
fix it. The craft side agrees: Kadish quotes David Mitchell that dialogue
made too accurate "sounds like a pastiche comedy"
([Kadish](https://pshares.org/?p=5272)), and Le Guin that archaism is a
high wire, "one slip spoils all"
(quoted in [Daily Kos](https://dailykos.com/stories/2016/8/22/1562687/-The-Language-of-the-Night-Talking-the-Talk)).
The opposite failure (Sawyer, on Pentiment: "overly formal and stuffy";
search excerpt only) is as common. The practical rules: ban thee, thou,
prithee, forsooth, ye and -eth; no modern institutional or psychological
vocabulary; at most one marked period word per reply; reckon time by season,
feast or reign rather than minutes.

### Memory

[Park et al. 2023](https://arxiv.org/abs/2304.03442) retrieve on three
scores (recency, importance, relevance), min-max normalized at equal
weights, and run reflection when summed importance of the latest 100
records exceeds 150. [SkyrimNet](https://goncalo22.github.io/SkyrimNet-GamePlugin/Memory%20System/memory-recall)
scores 0.35 similarity, 0.20 time, 0.20 actor involvement, 0.10 emotion,
0.10 keyword, 0.05 location, and injects the top five.
[AI Dungeon](https://help.voyage.io/faq/what-goes-into-the-context-sent-to-the-ai)
budgets its context as roughly 25% story cards, 50% history and 25% Memory
Bank, chosen by trigger-word recency. Mantella writes per-conversation
summaries and condenses older ones, with the caveat that small models
struggle. [Lyfe Agents](https://arxiv.org/abs/2310.02172) drop near-duplicate
memories. The Park 2024 result is the cleanest guide: agents built from
two-hour interviews beat agents built from demographics-only descriptions
(69.4% to 60.4% vs a 79.5% human retest), meaning first-person material
beats adjectives for voice.

### Latency and cost

[Mian et al. 2026](https://arxiv.org/abs/2611.05427) report 2.6-15 s across
the 42-paper sample. [Whispers from the Star](https://www.gamescreed.com/reviews/whispers-from-the-star-review)
is reviewed as broken by a 1.5 s lag. Mantella aims under 0.5 s for the
model alone and spends engineering on fast providers, lazy lip-sync and
streaming. PUBG Ally keeps the prompt prefix stable for KV-cache reuse and
runs a distilled 2B model on 8 GB of VRAM. Lyfe Agents estimates about
$0.50 per agent-hour against the authors' own figure of about $25 for
Park 2023 (the paper's stated ratio is internally inconsistent; both
numbers appear). Dead Meat moved to a fine-tuned on-device model after
cloud cost and latency became blocking. The cost argument is settled: for
anything that runs in real time, a small local model is where the field is
heading, and the published distillation recipes work.

### Determinism and replay

[Atil et al. 2024](https://arxiv.org/abs/2408.04667) report that at
"deterministic" settings, accuracy varied by up to 15% across runs, and no
model was repeatable on all tasks. [Chronicle](https://arxiv.org/abs/2609.20625)
records at non-deterministic boundaries; full replay makes zero model calls
and is bit-stable over 20 repetitions, at about 23 µs overhead per
boundary. [Nakajima 2026](https://arxiv.org/abs/2605.21997) makes an
append-only event log the source of truth, with a "determinism contract".
[Liu and Lu 2026](https://arxiv.org/abs/2611.11216) note that replays can
match outputs and verdicts while hidden state differs. Mian 2026 lists
save-state determinism as unsolved in the NPC literature. No reviewed paper
records record-and-replay for a game simulation with model dialogue; the
field has the pieces but no published combined system.

### Evaluation

The best-documented evaluations are Park 2023's TrueSkill ranking of five
ablations (Full 29.89, no reflection 26.88, no reflection or planning
25.64, human crowdworkers 22.95, ablated 21.21; H(4) = 150.29, p < 0.001;
d = 8.16), and Akoury 2023's blind pairwise preference over 1,158
judgements with reason tags and a "seen the next line" second pass.
[Li et al. 2026 (MDPI)](https://www.mdpi.com/2076-3417/16/14/7254) is the
rare between-subjects study with controlled information boundaries: all 81
model replies were hand-checked and none left the fact boundary, satisfaction
rose (3.85 vs 3.35, d = 0.66), but immersion was not significantly
different (p = 0.061). Figueiredo 2025 found players sensitive to technical
breakdowns, which is consistent with Mian 2026's finding that only 7 of 42
papers compared against scripted dialogue. The shared believability
benchmark is the mapping study's top-listed gap.

## 2. The failures others hit, and what prevents them

| Failure | Where it was seen | What prevents it |
|---|---|---|
| Stage-direction exploit: players type "(solves the riddle)" or "(gives the cat)" and the engine accepts the claim | [Where Winds Meet](https://www.pcgamesn.com/where-winds-meet/npc-chatbots-gaming) | Parentheses are read as claims about the world, not events; the engine checks the claim against its own record ([PUBG Ally](https://developer.nvidia.com/blog/how-krafton-built-pubg-ally-a-co-playable-character-powered-by-nvidia-ace/), Hidden Door plausibility) |
| Filter bypass: AI Darth Vader coaxed into slurs within hours despite three layers of safety filters | [Fortnite](https://decrypt.co/320500/fortnite-ai-powered-darth-vader-saying-slurs) | Whitelist by world, not blacklist by word (Inworld Fourth Wall); period-accurate training (Justice Online) |
| Dominating traits: "friendly" and "rival" coexist, and a single trait recurs far beyond its weight | [Hidden Door review](https://ianbicking.org/blog/2025/08/hidden-door-design-review-llm-driven-game) | Explicit world model and consistency enforced in code; outline before prose |
| Non sequiturs: turns not conditioned on the previous turn or the speaker | Oblivion's Radiant Conversations ([UESP summary](https://en.uesp.net/wiki/Oblivion:Radiant_Conversations)) | A dialogue manager with obligation, thread and topic in that order ([Ryan 2016](https://dl.digra.org/index.php/dl/article/download/798/798)); threaded quips ([Threaded Conversation](https://raw.githubusercontent.com/i7/extensions/master/Chris%20Conley/Threaded%20Conversation.i7x)) |
| Over-formal, over-agreeable characters: "can feel overly formal"; Isabella "rarely said no" | [Park et al. 2023](https://arxiv.org/abs/2304.03442) | First-person material not adjectives ([Park 2024](https://arxiv.org/abs/2411.10109)); refusals as plan items the voice cannot soften ([Sharma 2023](https://arxiv.org/abs/2310.13548), [Shah 2026](https://arxiv.org/abs/2604.10733)) |
| Persona drift: "significant instruction drift within eight rounds" in self-chats | [Li et al. 2024](https://arxiv.org/abs/2402.10962) | Stateless per-turn calls that restate the card; measured with an eight-round drift test |
| World-knowledge leakage: an agent cites Adam Smith for Wealth of Nations | [Park et al. 2023](https://arxiv.org/abs/2304.03442) | Knowledge bounds by construction; the voice sees only what the engine says this person knows ([TimeChara](https://arxiv.org/abs/2405.18027): 46.0% to 94.5%) |
| Illogical reveal once the next line is shown: 32% of GPT-4 lines flagged, pronouns dropping the partner | [Akoury 2023](https://aclanthology.org/2023.findings-emnlp.151) | Entity chain as plan; deterministic validator on every voiced line; faithful paraphrases tie, so the grammar is the floor |
| Loops and repetition in a local model | [Dead Meat](https://premortem.games/?p=4206) | Authored directive control ("bully system"); said-before memory per listener |
| "Sure thing!" said while the action module picks explore | [Project Sid](https://arxiv.org/abs/2411.00114) | A Cognitive Controller broadcasts the decided act to the speaking modules; model output never sets a flag |

## 3. What Ageforge adopted

| Ageforge feature | What it serves | Evidence |
|---|---|---|
| Typed beats (`talk()` builds `narration`, `player`, `says` with a kind, `note`), rendered as one turn per exchange | Composed turns; the one-line, one-breath failure at Façade-era scale and [Oblivion](https://en.uesp.net/wiki/Oblivion:Radiant_Conversations)'s non-sequiturs | [Ryan 2016](https://dl.digra.org/index.php/dl/article/download/798/798); [Versu](https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf); [Schegloff and Sacks 1973](https://conversationanalysis.org/mp-files/opening-up-closings.pdf) |
| The reading as an input recorded in the talk order: `gist`, `acts`, `yes`, `question`, `names`, `refers_to`, `given_name`, `from`, `new_here`, `claims`, `tone`, `lean`, `continues`, `stance`, `appeals`, `irony` | Weak spot 1 (reads but does not understand); filters stage directions out of events | [Ruis 2022](https://arxiv.org/abs/2210.14986); [Façade NLU](https://www.cp.eng.chula.ac.th/~vishnu/gameResearch/story_november_2005/MateasSternTIDSE04.pdf); [Heck 2023](https://arxiv.org/abs/2306.01386); Where Winds Meet exploits |
| `apply_reading`: names resolved against the engine's own gazetteer, acts filtered to the known list, fields bounded, parentheses treated as claims never events, irony turning praise into a slight, `echoes`/`continues` set to a continuer | Weak spot 1; enforces the engine's ground truth over any model's reading | [PUBG Ally](https://developer.nvidia.com/blog/how-krafton-built-pubg-ally-a-co-playable-character-powered-by-nvidia-ace/); [Nar 2021](https://arxiv.org/abs/2104.07606); [1001 Nights](https://ar5iv.labs.arxiv.org/html/2308.12915) `isValid` |
| An engine-owned thread per sitting with a continuer rule, request elaboration (`say.need.more.<kind>`), topic reveals, thread done, ask again, and thread back for a reopened request | Weak spot 2 ("go on" drifts); obligations come first | [Threaded Conversation](https://raw.githubusercontent.com/i7/extensions/master/Chris%20Conley/Threaded%20Conversation.i7x); [Ryan 2016](https://dl.digra.org/index.php/dl/article/download/798/798); [Lyfe Agents](https://arxiv.org/abs/2310.02172) 3x longer conversations; [Façade beat goals](https://cdn.aaai.org/AIIDE/2005/AIIDE05-016.pdf); [Schegloff 1982](https://conversationanalysis.org/mp-files/discourse-as-interactional-achievement-some-uses-of-uh-huh-and-other-things-that-come-between-sentences.pdf) |
| Composed reactions: `say.heard.multi` for two or more acts; one closing line on apology, thanks and farewell; grudge sections | Weak spot 3 (stacked replies) | [Schegloff and Sacks 1973](https://conversationanalysis.org/mp-files/opening-up-closings.pdf); [Versu](https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf) quips; [CiF](https://cs.uky.edu/~sgware/reading/papers/mccoy2014cif.pdf) specificity |
| A priority-ordered repair chain: two names, a stranger from here, a false home to one who knows the town's faces, and world claims (a death, a life, a war, a peace, a ruler); true news is taken as news and remembered | Weak spot 1; weak spot 4 (seams) | [Ryan 2015](https://cdn.aaai.org/ojs/12825/12825-52-16341-1-2-20201228.pdf) belief revision; [Kendrick 2015](https://www.frontiersin.org/article/10.3389/fpsyg.2015.00250) strongest specific repair; [Façade](https://www.cp.eng.chula.ac.th/~vishnu/gameResearch/story_november_2005/MateasSternTIDSE04.pdf) permissive catch-all |
| The voicing: a plan to a voice program (card, listener memories, place, sitting, heard, beats with drafts, `keep` numbers and names and question, `names_allowed`), one call per turn | Weak spot 4; latency caps the plan building | [Moryossef 2019](https://arxiv.org/abs/1904.03396); [Narayan 2021](https://arxiv.org/abs/2104.07606); [Sid 2024](https://arxiv.org/abs/2411.00114); [Bicking on Hidden Door](https://ianbicking.org/blog/2025/08/hidden-door-design-review-llm-driven-game) |
| `check_voiced`: every number kept and no other, no world name outside the exchange, the kept question still asked, length bounds, and a MODERN-word ban; one retry, then grammar line | Weak spot 4; validation | [Dušek 2019](https://arxiv.org/abs/1901.07931); [Dziri 2022](https://arxiv.org/abs/2204.07931); [SceneCraft](https://par.nsf.gov/servlets/purl/10475059); Suck Up!'s 5-10 s multi-shot cost; [Fortnite](https://decrypt.co/320500/fortnite-ai-powered-darth-vader-saying-slurs) blocked-word hotfix |
| Verbatim slots: the engine renders numbers, names and deadline words (`deadline_words`: "the year's end", "this time next year"); the model may only place them | Weak spot 4; register | [Inworld](https://docs.inworld.ai/llms.txt) `say_verbatim`; [PUBG Ally](https://developer.nvidia.com/blog/how-krafton-built-pubg-ally-a-co-playable-character-powered-by-nvidia-ace/) lookup; [Clark and Brennan](https://collablab.northwestern.edu//CollabolabDistro/nucmc/ClarkAndBrennan-GroundingInCommunication-1991.pdf) on verbatim |
| Said-before memory per listener (`heard_lines`, last 600), the local flag so a neighbour is not told to mind their purse in their own town, and grounded topic-line preference | Weak spot 4 (seams); grounding | [Threaded Conversation](https://raw.githubusercontent.com/i7/extensions/master/Chris%20Conley/Threaded%20Conversation.i7x); [CiF](https://cs.uky.edu/~sgware/reading/papers/mccoy2014cif.pdf); [Valve response rules](https://developer.valvesoftware.com/wiki/Response_Rules); [Lyfe Agents](https://arxiv.org/abs/2310.02172) Summarize-and-Forget |
| Stateless per-turn voicing: the card restated, the sitting so far quoted, no growing chat | Persona drift | [Li 2024](https://arxiv.org/abs/2402.10962); [Park 2024](https://arxiv.org/abs/2411.10109) first-person material; [PersonaGym](https://arxiv.org/abs/2407.18416) |
| Register rules in the voice prompt and in the check: no thee, thou, prithee, forsooth, ye, -eth; no modern vocabulary; time by season, feast or bell; at most one marked period word; a refusal carries its reason | Register | [Und 2025](https://arxiv.org/abs/2505.00030); [Chronologic](https://arxiv.org/abs/2609.23178); [PersonaGym](https://arxiv.org/abs/2407.18416); [Kadish](https://pshares.org/?p=5272); Le Guin (via [Daily Kos](https://dailykos.com/stories/2016/8/22/1562687/-The-Language-of-the-Night-Talking-the-Talk)) |
| Memory from the record, not from model summaries: each listener's digest built deterministically | Memory; determinism | [Park 2023](https://arxiv.org/abs/2304.03442); [SkyrimNet](https://goncalo22.github.io/SkyrimNet-GamePlugin/Memory%20System/memory-recall); Mantella's small-model summarizing weakness |
| Determinism by construction: the reading is an input recorded in the order; the voicing is a `["voice", ...]` output that changes no state and is never read on replay; RULES_VERSION 29, SNAPSHOT_FORMAT 23 | Determinism; worlds still replay exactly | [Chronicle](https://arxiv.org/abs/2609.20625); [Nakajima 2026](https://arxiv.org/abs/2605.21997); [Liu 2026](https://arxiv.org/abs/2611.11216); [Atil 2024](https://arxiv.org/abs/2408.04667); [Mian 2026](https://arxiv.org/abs/2611.05427) gap |
| Backends: Anthropic SDK (default, `claude-opus-5-5`, structured outputs, cached system prompt, low effort for reading, medium for voicing), Claude Code CLI (opt-in), echo (offline); grammar as the timeout, slow and refusal fallback | Latency; cost | [PUBG Ally](https://developer.nvidia.com/blog/how-krafton-built-pubg-ally-a-co-playable-character-powered-by-nvidia-ace/) KV-cache prefix; [Mian 2026](https://arxiv.org/abs/2611.05427) 2.6-15 s range; [Whispers](https://www.gamescreed.com/reviews/whispers-from-the-star-review) 1.5 s immersion break |
| Grammar is the style corpus and the floor: 12,042 fragments (up from 11,248), 503 symbols; new threads.talk and repairs.talk parts; 93 composed reactions; 48 new farewells | Weak spot 4; voicing | [Hidden Door](https://aigamechangers.substack.com/p/the-machine-is-not-itself-creative) handwritten beats; [Dead Meat](https://premortem.games/?p=4206) needs example dialogue; [Figueiredo 2025](https://arxiv.org/abs/2510.25820) tight-scaffold cost |
| Prompts that never mention a game, a simulation or an NPC | Immersion | Operator rule; [Suck Up!](https://community.openai.com/t/vampire-game-where-you-convince-llm-to-let-you-in/604295); [1001 Nights](https://ar5iv.labs.arxiv.org/html/2308.12915) which hides "the King" is a machine |

## 4. What Ageforge did not adopt, and why

- **Fine-tuning a local model.** [PUBG Ally](https://developer.nvidia.com/blog/how-krafton-built-pubg-ally-a-co-playable-character-powered-by-nvidia-ace/),
  [Dead Meat](https://premortem.games/?p=4206) and
  [Mecha BREAK](https://developer.nvidia.com/blog/deploy-the-first-on-device-small-language-model-for-improved-game-character-roleplay)
  all moved to distilled on-device models. Ageforge has not done this yet.
  The cost argument is strong, but the plan-and-voicing pairs are what would
  be trained on, and those records do not yet exist at scale. The right
  moment is after the grammar and the voice have been played against enough
  sittings to make a useful training set; until then, a hosted model
  behind a stable prefix cache is a simpler floor.

- **Retrieval embeddings for memory.** [SkyrimNet](https://goncalo22.github.io/SkyrimNet-GamePlugin/Memory%20System/memory-recall)
  embeds with MiniLM and ranks with HNSW; [Park 2023](https://arxiv.org/abs/2304.03442)
  uses relevance (cosine) alongside recency and importance;
  [AI Town](https://github.com/a16z-infra/ai-town) exposes a
  `NUM_MEMORIES_TO_SEARCH` setting. Ageforge selects memories
  deterministically from the engine's own records, keyed by listener and by
  the sitting's thread and topic. Embeddings would break record-and-replay
  unless the embedder is pinned, and would introduce a second similarity
  ranking on top of the existing deterministic salience score. The
  TimeChara finding (naive retrieval at 33.5% is worse than no retrieval
  at 46.0%) is further reason not to add one without a test harness.

- **Letting the model set a flag.** The clearest negative examples are
  [Where Winds Meet](https://allthings.how/where-winds-meet-and-ai-how-the-mmos-chatbot-npcs-work/)
  (the chat layer scored replies and players drove the score with parentheses)
  and [Friends & Fables](https://fables.gg/blog/how-franz-works) (post-processing
  models decide state and the post admits mistakes). Patience, trust, quest
  state and money change only from the engine reading the validated reading.
  The voicing is an output that changes no state at all.

- **A model-judged win condition.** [Suck Up!](https://community.openai.com/t/vampire-game-where-you-convince-llm-to-let-you-in/604295)'s
  trust system is given as "a trust system" without published rules;
  [NEO NPC](https://news.ubisoft.com/en-us/article/5qXdxhshJBXoanFZApdG3L/how-ubisofts-new-generative-ai-prototype-changes-the-narrative-for-npcs)
  and [Covert Protocol](https://www.nvidia.com/en-au/geforce/news/nvidia-ace-gdc-gtc-2024-ai-character-game-and-app-demo-videos/)
  put a meter beside the dialogue but do not publish how the meter is
  driven. Ageforge's requests and heart movement are rule-based on the
  validated reading; the model cannot change them.

- **A free-form chat history accumulated per character.** [Li 2024](https://arxiv.org/abs/2402.10962)
  measured instruction drift within eight rounds. Bannerlord's Inworld
  integration loses "all the information you give to AI in previous session"
  ([Nexus](https://nexusmods.com/mountandblade2bannerlord/mods/5273),
  search excerpt). Ageforge's voicing is stateless per turn; the sitting
  so far is quoted as context, the card is restated, and the record is
  what persists.

## 5. What is still open

- **Reading accuracy without a gold set.** The reading schema has 16
  fields and the merge rules are tested on hand-written cases, but no
  gold set of hand-labelled player lines yet exists.
  [Ruis 2022](https://arxiv.org/abs/2210.14986) shows that on implicature,
  only example-level instruction-tuned models scored significantly above
  chance; model choice matters, and the right way to choose is against a
  gold set of a few hundred player lines covering irony, implication and
  contradiction.
- **Latency on the Claude Code CLI backend.** A probe round measured about
  5 s a call on the CLI path, which is above the 1.5 s called immersion-
  breaking in [Whispers](https://www.gamescreed.com/reviews/whispers-from-the-star-review).
  The SDK path with structured outputs and a cached prefix is the default
  for that reason, and the grammar line is the timeout fallback. The CLI
  backend is kept for development, not for play.
- **A voice that knows the world only through the plan.** The voice program
  sees the speaker card, the listener's memories, the place, the sitting
  and the beats. It does not see the world's lore directly. This matches
  the knowledge-bounds result from [TimeChara](https://arxiv.org/abs/2405.18027)
  and [Character-LLM](https://arxiv.org/abs/2310.10158)'s protective
  experiences, but it means the lore has to reach the plan through the
  speaker's memory for the voicing to reach it. The thinness is measured
  but not yet fixed.
- **Period register measured only by word lists.** The MODERN-word ban and
  the archaism ban are deterministic, but [Underwood 2026](https://arxiv.org/abs/2609.23178)
  shows that "no model is fully convincing" even when it avoids anachronism
  by word. A human rubric is the planned next measure, and a fine-tuned
  small voice model on the fragments is the fallback if prompting fails.
- **Record-and-replay for voicing is novel.** No reviewed paper does this
  for a game simulation with model dialogue. [Chaw 2026](https://arxiv.org/abs/2609.20625)
  and [Nakajima 2026](https://arxiv.org/abs/2605.21997) describe the
  pieces; Ageforge is the first system to combine them with a grammar
  floor and a per-turn voicing contract, and the published literature
  does not yet have a shared benchmark for it.
- **Evaluation harness.** Per-line grounding, slot-error, new-entity,
  repeat, anachronism, length, stance-fidelity, fallback and latency are
  specified; a blind A/B against the grammar line on the same plan and a
  TrueSkill ablation ranking are specified; probe suites and an eight-round
  drift test are specified. All are planned; none has run end-to-end yet.

## 6. Measured

**The rule-based path.** Same world and method as the measurement in `research/2026-12-08-dialogue-and-quests/`
(seed 57, grown to year 150, a played newcomer in a capital): `cargo test --release -p ageforge_core --test depth --
--ignored --nocapture`.

| Measure | Before (#72) | After |
|---|---|---|
| "Go on" with a thread open, answered on the thread [11] | turned to the speaker's preoccupation | 30 of 30 |
| Exchanges said in one turn [12] | up to three quotes an exchange | 63 of 63 |
| Planted contradictions caught (new in town, and from it) [13] | none | 17 of 17 |
| The world's own draft passes the check a voicing is held to [14] | n/a | 63 of 63; and every exchange of a four-seed test |
| Topic lines that name something real [4b] | 46% | 84% |
| First word-for-word repeat, same person and topic [5b] | ask 54 (median) | none in 400 asks |
| A question asked back | 27% of exchanges | 35% |
| Grammar | 11,248 fragments; 5.92 million lines | 12,080 fragments in 506 symbols; 5.93 million lines |

**The voice, live.** The voice program ran against `claude-opus-5-5` through the Claude Code CLI backend.
- In scripted conversations through the game's own table (`agents::tests::voiced_conversation_to_read`), every reply
  was voiced and none fell back to the world's own words. A call took about 5 to 7 seconds.
- In batch rounds over the 34 exchanges of the sample conversations (`show_conversations` with `AGEFORGE_PLANS`), all
  34 were voiced in every round. Two voicings needed the program's one retry: a dropped question mark, and a sum the
  exchange did not hold.

**Independent review.** A fresh reviewer each round scored the same 34 exchanges on eight criteria, from 1 to 5. Between
rounds, both the engine and the voice's instructions were changed, each time from the previous review's findings.

| Criterion | Round 1 | Round 3 | Round 4 |
|---|---|---|---|
| Heard: answers what was said or asked | 3.82 | 3.91 | 4.21 |
| Thread: follows what the talk is about | 3.62 | 3.94 | 4.06 |
| One turn | 4.12 | 4.21 | 4.00 |
| Character | 4.18 | 4.29 | 4.24 |
| Register | 4.85 | 4.79 | 4.56 |
| Truth: nothing invented, sums kept | 4.15 | 4.29 | 4.53 |
| Fourth wall | 4.88 | 4.97 | 4.94 |
| Belief: would a reader believe a person said this | 3.53 | 3.76 | 3.53 |

What the reviews agree on:
- The voice is faithful. It improves the world's own words more often than it bends them: it reorders beats, drops
  fillers, and repairs a draft's grammar.
- Most defects left come from the engine's choice of beats. Every exchange of three beats or more scored below every
  exchange of one or two, so a reply that answers one thing reads as a person and a reply that stacks four does not.
- The last round's register slip was contractions that drifted within one speaker. The voice is now given a fixed
  manner for each speaker.

**What is still thin** (from the last review):
- Replies to a bare greeting still carry the speaker's preoccupation at length.
- A request's terms can contradict its deadline line.
- A few grammar lines assume talk that never happened.
- A sentence-opening name the voice makes up is not caught by the check, which reads names inside sentences and the
  world's own index.

## Sources

### Shipped games, mods, and systems

- Mantella prompt definitions: https://raw.githubusercontent.com/art-from-the-machine/Mantella/main/src/config/definitions/prompt_definitions.py
- Mantella docs: https://art-from-the-machine.github.io/Mantella/
- Mantella real-time NPCs: https://art-from-the-machine.github.io/Mantella/pages/real_time_npcs.html
- Mantella installation (snippet only): https://art-from-the-machine.github.io/Mantella/pages/installation.html
- HerikaServer: https://github.com/Dwemer-Dynamics/HerikaServer
- Herika Nexus (snippet only): https://www.nexusmods.com/skyrimspecialedition/mods/89931
- CHIM Nexus (snippet only): https://nexusmods.com/skyrimspecialedition/mods/126330
- SkyrimNet FAQ: https://goncalo22.github.io/SkyrimNet-GamePlugin/FAQ
- SkyrimNet memory recall: https://goncalo22.github.io/SkyrimNet-GamePlugin/Memory%20System/memory-recall
- Inworld docs: https://docs.inworld.ai/llms.txt
- Inworld Goals (snippet only): https://docs.inworld.ai/docs/tutorial-basics/goals
- Inworld Contextual Mesh (snippet only): https://inworld.ai/contextual-mesh
- Inworld configurable safety (snippet only): https://inworld.ai/blog/introducing-configurable-safety
- Inworld Calradia (snippet only): https://nexusmods.com/mountandblade2bannerlord/mods/5273
- Ubisoft NEO NPC: https://news.ubisoft.com/en-us/article/5qXdxhshJBXoanFZApdG3L/how-ubisofts-new-generative-ai-prototype-changes-the-narrative-for-npcs
- Game Developer on NEO NPC: https://gamedeveloper.com/design/how-do-ubisoft-s-ai-driven-npcs-handle-dynamic-player-interactions-
- NVIDIA PUBG Ally blog: https://developer.nvidia.com/blog/how-krafton-built-pubg-ally-a-co-playable-character-powered-by-nvidia-ace/
- NVIDIA inZOI, Mecha BREAK (ACE): https://www.nvidia.com/en-us/geforce/news/nvidia-ace-naraka-bladepoint-inzoi-launch-this-month/
- NVIDIA Mecha BREAK dev blog: https://developer.nvidia.com/blog/deploy-the-first-on-device-small-language-model-for-improved-game-character-roleplay
- NVIDIA ACE GDC/GTC 2024 (snippet only): https://www.nvidia.com/en-au/geforce/news/nvidia-ace-gdc-gtc-2024-ai-character-game-and-app-demo-videos/
- TechRadar on Covert Protocol (snippet only): https://techradar.com/gaming/a-new-nvidia-tech-demo-features-real-time-ai-characters-that-react-to-player-decisions
- Where Winds Meet, AllThings.How: https://allthings.how/where-winds-meet-and-ai-how-the-mmos-chatbot-npcs-work/
- Where Winds Meet, PCGamesN: https://www.pcgamesn.com/where-winds-meet/npc-chatbots-gaming
- Where Winds Meet, Kotaku: https://kotaku.com/where-winds-meet-ai-npc-llm-chatgpt-steam-2000650074
- Justice Online Mobile: https://gameworldobserver.com/2023/02/16/netease-chatgpt-justice-online-mobile-dialogue-generation
- Justice Online DeepSeek: https://technode.com/2025/02/14/neteases-martial-arts-game-justice-mobile-introduces-deepseek-powered-character/
- Whispers from the Star review: https://www.gamescreed.com/reviews/whispers-from-the-star-review
- Suck Up! forum post: https://community.openai.com/t/vampire-game-where-you-convince-llm-to-let-you-in/604295
- Vaudeville pre-mortem (snippet only): https://www.gamedeveloper.com/press-release/vaudeville-a-pre-mortem
- 1001 Nights paper: https://ar5iv.labs.arxiv.org/html/2308.12915
- Dead Meat PreMortem: https://premortem.games/?p=4206
- Dead Meat CoSTAR casebook: https://costar-foresight-lab.github.io/ai-casebook/case-studies/posts/dead-meat/index.html
- AI Dungeon context budget: https://help.voyage.io/faq/what-goes-into-the-context-sent-to-the-ai
- AI Dungeon memory (snippet only): https://help.aidungeon.com/faq/the-memory-system
- AI Dungeon 2021 filter: https://www.theregister.com/2021/10/08/ai_game_abuse/
- AI Dungeon moderation case study: https://archive.techdirt.com/articles/20211117/15225347965/content-moderation-case-study-game-developer-deals-with-sexual-content-generated-users-own-ai-2021.shtml
- Hidden Door interview: https://aigamechangers.substack.com/p/the-machine-is-not-itself-creative
- Hidden Door design review (Bicking): https://ianbicking.org/blog/2025/08/hidden-door-design-review-llm-driven-game
- Friends & Fables, "How Franz Works": https://fables.gg/blog/how-franz-works
- AI People alpha: https://blog.marekrosa.org/2024/09/ai-people-alpha-officially-released/
- AI People long-term memory: https://goodai.com/ai-people-long-term-memory
- Fortnite AI Darth Vader slurs: https://decrypt.co/320500/fortnite-ai-powered-darth-vader-saying-slurs
- Fortnite AI Darth Vader PC Gamer: https://pcgamer.com/games/battle-royale/fortnite-added-an-ai-powered-darth-vader-and-surprise-players-immediately-tricked-him-into-saying-slurs
- The Interview study (Figueiredo and Elumeze 2025): https://arxiv.org/html/2510.25820

### Papers

- [Park23] Generative Agents: https://arxiv.org/abs/2304.03442
- [Park24] 1,000 People: https://arxiv.org/abs/2411.10109
- [Sid24] Project Sid / PIANO: https://arxiv.org/abs/2411.00114
- [Conc23] Concordia: https://arxiv.org/abs/2312.03664
- [AIT] AI Town: https://github.com/a16z-infra/ai-town
- [Lyfe23] Lyfe Agents: https://arxiv.org/abs/2310.02172
- [Gal24] LLMs and Games survey: https://arxiv.org/abs/2402.18659
- [Akoury23] Disco Elysium player perceptions: https://aclanthology.org/2023.findings-emnlp.151
- [Kum23] SceneCraft: https://par.nsf.gov/servlets/purl/10475059
- [LiMDPI26] LLM vs script-based NPCs: https://www.mdpi.com/2076-3417/16/14/7254
- [Chr24] Presence with LLM NPCs (abstract): https://dl.acm.org/doi/fullHtml/10.1145/3641825.3687716
- [Hoch26] Beyond Pre-Defined Scripts (abstract): https://dl.acm.org/doi/pdf/10.1145/3742413.3789221
- [Fig25] Symbolically Scaffolded Play: https://arxiv.org/abs/2510.25820
- [Mian26] LLM-based NPCs mapping study: https://arxiv.org/abs/2611.05427
- [Li24] Instruction instability: https://arxiv.org/abs/2402.10962
- [CharLLM23] Character-LLM: https://arxiv.org/abs/2310.10158
- [PGym24] PersonaGym: https://arxiv.org/abs/2407.18416
- [Sharma23] Sycophancy: https://arxiv.org/abs/2310.13548
- [Shah26] Too Nice to Tell the Truth: https://arxiv.org/abs/2604.10733
- [Rein24] LLM style variation: https://arxiv.org/abs/2410.16107
- [Ahn24] TimeChara: https://arxiv.org/abs/2405.18027
- [Sadeq24] RoleFact: https://arxiv.org/abs/2406.17260
- [Dziri22] Hallucinations in conversational models: https://arxiv.org/abs/2204.07931
- [Mory19] Step-by-Step: https://arxiv.org/abs/1904.03396
- [Nar21] Entity prompts: https://arxiv.org/abs/2104.07606
- [Dusek19] E2E NLG Challenge: https://arxiv.org/abs/1901.07931
- [Tam24] Let Me Speak Freely: https://arxiv.org/abs/2408.02442
- [Geng23] Grammar-constrained decoding: https://arxiv.org/abs/2305.13971
- [Ruis22] Pragmatic understanding: https://arxiv.org/abs/2210.14986
- [Heck23] Zero-shot DST: https://arxiv.org/abs/2306.01386
- [Atil24] Non-Determinism of deterministic LLMs: https://arxiv.org/abs/2408.04667
- [Chaw26] Chronicle: https://arxiv.org/abs/2609.20625
- [Naka26] The Log is the Agent: https://arxiv.org/abs/2605.21997
- [Liu26] Replay Fidelity: https://arxiv.org/abs/2611.11216
- [Und25] Anachronism: https://arxiv.org/abs/2505.00030
- [Und26] Chronologic: https://arxiv.org/abs/2609.23178

### Craft and conversation analysis

- Façade NLU (Mateas and Stern 2004): https://www.cp.eng.chula.ac.th/~vishnu/gameResearch/story_november_2005/MateasSternTIDSE04.pdf
- Façade beats (Mateas and Stern 2005): https://cdn.aaai.org/AIIDE/2005/AIIDE05-016.pdf
- Versu (Evans and Short 2014): https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf
- Versu conversation implementation (Short): https://emshort.blog/2013/02/26/versu/
- Comme il Faut (McCoy et al. 2014): https://cs.uky.edu/~sgware/reading/papers/mccoy2014cif.pdf
- Talk of the Town (Ryan et al. 2015): https://cdn.aaai.org/ojs/12825/12825-52-16341-1-2-20201228.pdf
- Dialogue manager (Ryan, Mateas and Wardrip-Fruin 2016): https://dl.digra.org/index.php/dl/article/download/798/798
- Valve response rules (search excerpts only): https://developer.valvesoftware.com/wiki/Response_Rules
- Ruskin GDC 2012 slides (too large to fetch): https://cdn.fastly.steamstatic.com/apps/valve/2012/GDC2012_Ruskin_Elan_DynamicDialog.pdf
- Short on Ruskin's talk: https://emshort.blog/2012/03/16/gdc-2012-talk-on-dynamic-dialogue/
- Short, Beyond Branching: https://emshort.blog/2016/04/12/beyond-branching-quality-based-and-salience-based-narrative-structures/
- Threaded Conversation source: https://raw.githubusercontent.com/i7/extensions/master/Chris%20Conley/Threaded%20Conversation.i7x
- Hades (Game Developer): https://gamedeveloper.com/design/how-supergiant-weaves-narrative-rewards-into-i-hades-i-cycle-of-perpetual-death
- Disco Elysium micro-reactivity: https://gamedeveloper.com/business/understanding-the-meaningless-micro-reactive-and-marvellous-writing-of-i-disco-elysium-i-
- Oblivion Radiant Conversations (search excerpts only): https://en.uesp.net/wiki/Oblivion:Radiant_Conversations
- Event[0] (Game Developer): https://gamedeveloper.com/design/making-a-chatbot-that-drives-a-narrative-in-sci-fi-exploration-game-i-event-0-i-
- Dwarf Fortress rumor: https://dwarffortresswiki.org/index.php/Rumor
- Clark and Brennan, Grounding in Communication (1991): https://collablab.northwestern.edu//CollabolabDistro/nucmc/ClarkAndBrennan-GroundingInCommunication-1991.pdf
- Schegloff, Discourse as an Interactional Achievement (1982): https://conversationanalysis.org/mp-files/discourse-as-interactional-achievement-some-uses-of-uh-huh-and-other-things-that-come-between-sentences.pdf
- Schegloff and Sacks, Opening Up Closings (1973): https://conversationanalysis.org/mp-files/opening-up-closings.pdf
- Kendrick on repair (2015): https://www.frontiersin.org/article/10.3389/fpsyg.2015.00250
- Jefferson 1984 record: https://cambridge.org/core/books/structures-of-social-action/on-stepwise-transition-from-talk-about-a-trouble-to-inappropriately-nextpositioned-matters/EDEBD88DA5B593E628C19C6D1A9EC8E6
- Grice cooperative principle: https://en.wikipedia.org/wiki/Cooperative_principle
- Brown and Levinson politeness: https://en.wikipedia.org/wiki/Politeness_theory
- Kadish, Compassing the Truth: https://pshares.org/?p=5272
- Le Guin on archaism (Daily Kos reproduction): https://dailykos.com/stories/2016/8/22/1562687/-The-Language-of-the-Night-Talking-the-Talk
- Sawyer on Pentiment (search excerpt only): https://gamesradar.com/how-a-parchment-of-ideas-evolved-into-the-rpg-work-of-art-that-is-pentiment
