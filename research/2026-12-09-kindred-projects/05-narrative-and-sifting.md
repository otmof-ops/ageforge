# Emergent narrative, story sifting and social simulation

This family covers three kinds of work. Some projects simulate people and let stories come out of what they do. Some
find the few tellable stories in a long run ("story sifting"). Some decide how and when to show those stories to a
reader or player. Ageforge sits across all three. It simulates half a million named people with traits, opinions,
memories, vendettas and ambitions. It writes a chronicle and nineteen books from what really happened. It already does
some curation by hand: a news desk weighs entries by a table of leads, watched runs stop on chosen kinds of event, and a
followed house is told as a saga. Where it differs from most of the family is the record. Ageforge keeps its history as
sentences with a coarse kind tag. The family's sifters work on structured events that carry actors, targets and causes.

## The projects

### Chroniqueur ("Narrative Gold Digging")

*Jonathan Lessard, Stephen Friedrich, Samuel Paré-Chouinard and Leila Kosseim (Concordia University, LabLabLab).
Simulation 2020 to 2024; paper at FDG 2026 (August 2026), CC BY 4.0.*

Chroniqueur simulates a neolithic island over hundreds of years. It keeps "causal bookkeeping": every event is recorded
with its agents, its effects and its causes. The [paper](https://www.pcgworkshop.com/archive/lessard2026narrative.pdf)
sifts the causal chains with heuristics taken from narratology. Six sifted stories were each narrated twice, once by a
human writer and once by GPT-4, and tested on 24 readers.

- **Chains are the unit of sifting.** The test world ran 61 in-game years and produced 228K unique events in 27K chains.
  An interface lists the chains by first and last event, sorts them by iterability, improbability, impact and dramatic
  situation, and links every event to an encyclopaedia of the world ([Lessard et
  al.](https://www.pcgworkshop.com/archive/lessard2026narrative.pdf)).
- **Schmid's eventfulness criteria were tried one at a time.** Relevance only works relative to a chosen protagonist.
  Improbability was modelled with Markov chains over the event space. Irreversibility was dropped because there is no
  general way to measure it. Rarity of event kinds gave results close to improbability. Counting an event's effects
  always favoured the same classes, such as clan migrations ([Lessard et
  al.](https://www.pcgworkshop.com/archive/lessard2026narrative.pdf)).
- **Polti's dramatic situations as event signatures.** Ten of Polti's 36 situations are defined this way. Supplication
  is any Plea event. Revolt is a successful Chiefdom Independence war ([Lessard et
  al.](https://www.pcgworkshop.com/archive/lessard2026narrative.pdf)).

**What they learnt.** None of the heuristics made a measurable difference to readers' enjoyment, and the control story
(neither improbable nor a dramatic situation) was the clear favourite. Over longer runs, improbability returned very
long, rare chains that "did not necessarily amount to much narrative interest". A sequence that was rare in the world
read as irrelevant, while an ordinary one (a gift, then a confided affair) was the best liked. Narration moved the same
events a long way: the human version of the meteor story ranked 3rd of 12 and the GPT-4 version 12th. Readers generally
preferred the human narrations, although two GPT-4 stories scored above several human ones. The authors conclude that a
world's departures from its own norms are visible only to people who know that world, so sifting serves players who
already know theirs ([Lessard et al.](https://www.pcgworkshop.com/archive/lessard2026narrative.pdf)).

**Where it meets Ageforge.** This is the closest analogue in form: a long-run world, a chronicle, and an encyclopaedia
of pages. Ageforge writes causes into its prose (`core/src/criers.rs` tells a price only together with a cause found in
the world). It keeps no links from one event to another, though, so it could not build Chroniqueur's list of chains
today.

### Talk of the Town, Bad News, Sheldon County: Ryan's curationist argument

*James Ryan, with Summerville, Samuel, Mateas and Wardrip-Fruin (UC Santa Cruz). 2015 to 2018; the dissertation (2018)
is open access.*

Ryan named story sifting. His argument is that a simulation overgenerates events, and a human or a second system must
recount the few that make stories ([Short's
review](https://emshort.blog/2019/05/21/curating-simulated-storyworlds-james-ryan/)).

- **Beliefs with provenance.** In Talk of the Town, each character holds a mental model of each person and place, built
  from belief facets. A facet stores its owner, its subject, its value, its predecessor (the belief it replaced), a list
  of evidence, a strength and an accuracy. There are nine evidence types in four groups ([Ryan et al.
  2015](https://cdn.aaai.org/ojs/12825/12825-52-16341-1-2-20201228.pdf)):
  - origination: reflection, observation, transference, confabulation, lie;
  - propagation: statement, eavesdropping;
  - deterioration: mutation;
  - termination: forgetting.

  Because each belief carries the chain by which it arrived, the path of a rumour can be traced after play.
- **Decades simulated before play.** In the 2015 design, the town is simulated from its founding to the founder's death
  seventy years later, by which time about 200 NPCs live there ([Ryan et al.
  2015](https://cdn.aaai.org/ojs/12825/12825-52-16341-1-2-20201228.pdf)). Neighborly describes Talk of the Town as
  simulating 100 to 140 years with more than 200 residents. It splits days into day and night timesteps, simulates only
  a share of the days, and interpolates the changes across the skipped ones ([Johnson-Bey et al.
  2022](https://www.kmjn.org/publications/Neighborly_CoG22.pdf)). The two sources probably describe different versions.
- **Sifting by code and by hand.** Sheldon County's sifter wrote each pattern as a block of Python over Hennepin's
  chronicle. In Bad News, a hidden "wizard" used a Python console over the town's data and relayed findings to an actor
  in real time ([Felt paper](https://mkremins.github.io/publications/Felt_SimpleStorySifter.pdf)). Hennepin revised
  event causality "to provide a more explainable environment for emergent narratives"
  ([Neighborly](https://www.kmjn.org/publications/Neighborly_CoG22.pdf)).

**What they learnt.** Ryan argues that the raw run of a simulation "will almost always lack story structure", and that
the form works like nonfiction because emergent stories actually happen. He lists eight appeals, among them the actual,
the uncanny, the improbable and the vast. Short's review disagrees that a generator's worth depends on curation, and
points to interlocking systems, stakes and polysemous components instead
([Short](https://emshort.blog/2019/05/21/curating-simulated-storyworlds-james-ryan/)). Johnson-Bey, Nelson and Mateas
report that Talk of the Town hard-coded its setting, so even moving it to a space colony needed significant rewrites;
they rebuilt it as Neighborly for that reason ([Neighborly](https://www.kmjn.org/publications/Neighborly_CoG22.pdf)).

**Where it meets Ageforge.** Ageforge's chronicle is nonfiction in Ryan's sense, and an immersive seat is told only what
its person would know. No belief in Ageforge carries a provenance chain, and curation is done by the hand-written leads
in `game/src/news.rs`.

### Felt

*Max Kreminski, Melanie Dickinson and Noah Wardrip-Fruin (UC Santa Cruz). ICIDS 2019. Superseded in the authors' own
work by Winnow.*

Felt stores every event as an entity in a DataScript (Datalog) database and finds stories with logic queries. The same
patterns also decide what characters may do next ([Kreminski et al.
2019](https://mkremins.github.io/publications/Felt_SimpleStorySifter.pdf)).

- **Events.** An event holds a timestamp, a type, a template string, its effects, and an optional ID for its direct
  cause. A recursive `causalRelationship` rule matches both direct and indirect causes, so a story can be traced even
  though each event stores only its direct cause.
- **Patterns.** A pattern is a set of logic variables plus constraints. A not-join says that no matching event falls in
  between. The paper's example: the same impulsive character betrays someone twice, with no event by that character
  between the two betrayals.
- **Actions.** An action is a pattern, a weight function and an event constructor. Internal (reflection) actions read
  past events and emit tokens for intents or motives; external actions consume those tokens and change the world. This
  separation is what lets the Cozy Mystery Construction Kit answer "who had a motive to harm this character?". Immutable
  snapshots let it perform actions speculatively and roll them back.

**What they learnt.** Felt's first version, built for Starfreighter, used ad-hoc retrieval functions with no
unification. Not every instance of a pattern could be found, authors had to wait for the lead developer to write new
functions, and failed matches were hard to debug. Starfreighter was temporarily suspended, and much of its content is
being rewritten in a modern Felt. The paper's stated reason for moving to a real query language is that a library of
preauthored functions could not anticipate every question an author might ask ([Felt, section
5.1](https://mkremins.github.io/publications/Felt_SimpleStorySifter.pdf)). The later Winnow paper calls Felt's not-join
syntax "a significant pain point" ([Winnow](https://mkremins.github.io/publications/Winnow_AIIDE2021.pdf)).

**Where it meets Ageforge.** `State.log` is `Vec<(i64, bool, String)>`, with a parallel `log_kind` that holds one of the
17 coarse kinds in `prose::KINDS` (`core/src/state.rs`). Pages find a person's lines by recognising names in the text.
There are no actor, target or cause fields to match against.

### Winnow

*Kreminski, Dickinson and Mateas. AIIDE 2021. Open source ([repository](https://github.com/mkremins/winnow)).*

Winnow patterns match while a story is still unfolding ([Kreminski et al.
2021](https://mkremins.github.io/publications/Winnow_AIIDE2021.pdf)).

- **Patterns.** A pattern is a kernel of event clauses that must match in order, with any number of unrelated events
  between them. Shared variables bind the same entity across clauses. `unless-event` clauses kill the match if a
  matching event falls between two named events. The README's example, `violationOfHospitality` (called
  `breakHospitality` in the paper), is a guest who enters a town, a communalist host who shows hospitality, and then the
  host harming the guest, unless the guest left in between ([README](https://github.com/mkremins/winnow)).
- **A pool of partial matches.** For each new event and each partial match there are three outcomes:
  - if the event hits an active unless-constraint, the match dies;
  - if it advances the kernel, a child copy is pushed and the parent stays, so other ways of advancing remain open;
  - otherwise the match passes unchanged.

  Complete matches leave the pool. Each test is a small Datalog query with the bound variables already filled in.
- **Prospective narration.** In an example built on Blaseball data, a commentator can call a likely "fatal error" once
  the match reaches the point where the team loses its lead. If the team then wins, that speculative comment is recorded
  and can be retold as error and redemption.
- **Retrospective use.** Patterns translate automatically into lower-level Felt patterns
  ([README](https://github.com/mkremins/winnow)).

**What they learnt.** Earlier sifters were retrospective and could not foreshadow. Hand-writing partial variants of each
pattern takes substantially more authoring effort to create and maintain, and every variant must be re-run on every
event ([Winnow](https://mkremins.github.io/publications/Winnow_AIIDE2021.pdf)).

**Where it meets Ageforge.** Watched runs stop on single leads (the 8 keys of `STOPS` in `news.rs`), and `Follow` tracks
one house's head. Nothing holds an unfinished thread open until it pays off, such as the vengeance sworn at line 89 of
`research/2026-12-07-vaelith/world/chronicle.md`.

### Select the Unexpected (StU)

*Kreminski, Dickinson, Wardrip-Fruin and Mateas. ICIDS 2022.*

StU ranks the many matches of a single pattern by how rare their properties are ([Kreminski et al.
2022](https://mkremins.github.io/publications/StU_ICIDS2022.pdf)).

- **Property signatures.** Each match gets one property per event type and per event tag, one per notable trait of a
  matched character, one per relationship between matched characters, and one when a single person fills two roles.
- **Algorithm 1.** The likelihood of a property is the number of matches that have it divided by the number of matches.
  A match's score is the mean likelihood of its properties, and the lowest scores are shown first. Counts are taken per
  pattern, so a meet-cute in a graveyard stands out inside a romance pattern.
- **Evaluation.** Five patterns and 45 pairwise judgements: raters agreed with the heuristic in 38 of 45 (84.44%). The
  top matches had globally uncommon events, characters related more than the pattern needed (rivals who had been
  childhood friends), contradictory relations, and characters acting against type.
- **Scale.** One Felt pattern can return anywhere from a handful of matches to tens of thousands. Because Felt runs in
  browser JavaScript, it generally bogs down beyond that.

**What they learnt.** The authors call their test a worst case, because raters saw bare text with no knowledge of the
simulation. When Lessard et al. tried improbability at world scale, it needed heavy adjustment ([Lessard et
al.](https://www.pcgworkshop.com/archive/lessard2026narrative.pdf)).

**Where it meets Ageforge.** `news.rs` weighs an entry by an exact table of 34 leads, plus a fallback for leads ending "
is no more". Every "A new dynasty" therefore weighs the same. In the Vaelith chronicle, line 111 is a dynasty with
legitimacy 62 and line 192 is a nobody raised up with legitimacy 30. Year 1 opens with a long run of "War." entries: 18
of the 19 lines from 40 to 58, and the run continues past line 58.

### Loose Ends

*Kreminski, Dickinson, Wardrip-Fruin and Mateas. 2022: AIIDE 2022 (best artifact), In2Writing at ACL 2022, and ICIDS
2022 ([publication list](https://mkremins.github.io/)). Playable in a browser and open source.*

Loose Ends is a storytelling toy in which a player and a rules-based AI build a story together. Its storytelling goals
are Winnow partial matches ([Kreminski et al. 2022](https://mkremins.github.io/publications/LooseEnds_AIIDE2022.pdf)).

- **Goals.** There are 12 goal templates, each parametrised by character, so several instances of one template can run
  at once. A goal advances when a matching event arrives and is cut off when an unless-constraint fires.
- **Automatic promotion.** The system tracks partial matches the player has not chosen. Once one passes 33% completion,
  it is promoted to a goal and shown translucent as a suggestion, which the player can adopt or delete.
- **Action ranking.** An action scores the number of active goals it would advance, plus 0.5 if it comes from the
  dynamic pool, plus a random 0 to 0.5 to break ties. There are 32 action types. Hovering over an action shows every
  goal it would advance or cut off.
- **Dormant threads.** Older threads return to the top once a more pressing subplot completes.

**What they learnt.** Four of five playtesters of the earlier *Why Are We Like This?* reported feeling directionless at
least once. None of five expert evaluators of Loose Ends did (direction 4.0 of 5). The evaluation was small: the five
experts were all acquaintances of the first author.

**Where it meets Ageforge.** The Tracked tab tells what has happened to a followed house but shows no open threads.
Examples it could show: a vengeance sworn, a claimant still alive, a dragon bounty posted (line 143 of the Vaelith
chronicle), a curse of return waiting for its age (`legends.rs`).

### Evaluating AI-based games through retellings

*Kreminski, Samuel, Melcer and Wardrip-Fruin. AIIDE 2019.*

The authors coded 40 "wild" Reddit retellings of Civilization VI and Stellaris. They also recruited two undergraduates
to write their own retellings and interviewed them, and ran an ablation study on Prom Week ([Kreminski et al.
2019](https://mkremins.github.io/publications/EvaluatingViaRetellings.pdf)).

- **Codebook.** Ten codes, with saturation reached after 20 retellings per game.
- **Four story types.**

| Story type | Civilization VI | Stellaris |
|---|---|---|
| Unstructured chronicle | 16 | 9 |
| Demarcated period (a war, a federation) | 3 | 6 |
| Biography of a named character | 1 | 4 |
| A day in the life | 0 | 1 |

  Thirteen Civilization VI retellings and seven Stellaris retellings named no individual.
- **Reversals.** Anecdotally, retellings with no reversals read as a steady rise, up to three felt more compelling, and
  more than that began to feel incoherent.
- **Storyful events.** In Stellaris retellings, these appeared especially often: scripted events with named leaders, a
  named leader gaining a trait, building tension between rival factions, and large decisive battles.

**What they learnt.** Stellaris supported storytelling better, with more story types and more named characters who were
not rulers. The two students produced only unstructured chronicles. The authors put this down to inexperience: neither
had played Stellaris before.

**Where it meets Ageforge.** `chronicle.md` is the unstructured type. The dynasty and person pages are closer to
biographies. Nothing produces the demarcated-period type, and calibration measures demographics but no story qualities.

### Caves of Qud sultan histories

*Jason Grinblat and C. Brian Bucklew (Freehold Games). The system shipped on 23 December 2016; paper at FDG 2017.*

The generator writes the lives of five ancient sultans ([Grinblat and Bucklew
2017](https://pcgworkshop.com/archive/grinblat2017subverting.pdf)).

- **Random lives.** Each sultan starts with a domain (glass, ice, stars, and others) and lives through about twelve
  random events, then a generic death.
- **Causes written after the fact.** No logic chooses the events. A Tracery-like grammar writes each event's "gospel" so
  that it reads as caused by the sultan's state. When the state offers no suitable cause, the event changes the state to
  create one, so the effect comes before its cause.
- **Recurring domains.** A sultan of ice sacks a city and renames it, then wields a frosty hammer. The recurring domain
  is what holds the disjoint events together.
- **Accounts, not simulation.** Players meet the gospels out of order on shrines and paintings, as accounts from a
  limited point of view. The authors chose apophenia as a principle and contrast their approach with Dwarf Fortress.

**What they learnt.** History was a tertiary system and could not get Dwarf Fortress-scale resources, so they generated
five mythic rulers rather than a simulated world history.

**Where it meets Ageforge.** Ageforge takes the opposite stance. `criers.rs` says "a price with none of these is not
news". What does transfer is the recurring motif (curses of return in `legends.rs`) and accounts carried by artefacts
(chronicle works with copies held in towns, `works.rs`).

### Ledger of Ages

*Primemode Studios. Listed on Steam in 2026 as "Coming soon", with no date or price; Windows only, English only.
Everything below is a store-page claim about a game no one can play yet.*

Ledger of Ages is a history sandbox: you set up a world, watch it run, and then the game presents its story ([Steam
page](https://store.steampowered.com/app/5399180/Ledger_of_Ages/?l=english)).

- **Setup.** A seed, one of three land shapes (continents, an archipelago, one great landmass), and two to six peoples.
  Nine named rules can be set: wars, sea trade, plagues, swindlers, rebellions, gold finds, inflation, prophets and
  diplomacy. The page does not say how they are set. History runs for 100, 150, 200 or 300 years.
- **The story at the end.** "When the years run out" the game finds the story. Its examples: "the empire that took half
  the world, the richest family, the general who seized the throne, the swindler who vanished with everyone's gold". No
  algorithm is published.
- **Film.** The story is shown as a vertical short of about a minute or a film of several minutes, which can be watched
  or saved as a video. The narrator's voice comes from Kokoro-82M running locally and reading only template lines the
  game builds; nothing is sent online. The developer says generative tools helped write the templates. Kokoro-82M has
  82M parameters, Apache 2.0 weights, and v1.0 was released on 27 January 2025 ([Hugging
  Face](https://huggingface.co/hexgrad/Kokoro-82M)).
- **Battles.** Each battle gets "a name and a reason they were won: numbers, cavalry, archers, gunpowder, hills, rivers
  or the better commander".
- **The world.** 58 inventions across six ages, each with a named inventor; seven wonders; 17 resources; plagues that
  travel with traders; eight god powers; and any person can be followed.

**What can be learnt.** Nothing yet: there are no reviews, devlog or news posts.

**Where it meets Ageforge.** The setup closely matches Ageforge's world settings. On main the new-world form
(`game/src/ui.rs`) asks only for a name, a seed and a size; the world-settings pull request
([#102](https://github.com/otmof-ops/ageforge/pull/102), rules 45) adds settings, presets and a land file. Nothing in
Ageforge picks a world's main story at the end of a run. `core/src/war.rs` names every battle with one of three wordings
chosen by hash, but never says what decided it.

### SimpleNLG and Reiter's data-to-text pipeline

*Albert Gatt and Ehud Reiter (University of Aberdeen), with community ports. SimpleNLG paper 2009; last code change and
v4.5.0 in June 2020, dormant since; current licence MPL 2.0 ([repository](https://github.com/simplenlg/simplenlg)).*

- **SimpleNLG.** It builds a sentence as a tree of phrase specs with features (tense, number, passive, interrogative),
  and canned strings may sit inside the tree. Lexicon and morphology are kept separate from the syntax. Ill-formed input
  gives "infelicitous, though comprehensible" output rather than a crash. A medium-length text of several paragraphs
  renders in under a second in most cases, on 2009 hardware ([Gatt and Reiter
  2009](https://aclanthology.org/W09-0613.pdf)).
- **Reiter's four stages.** Signal analysis turns numbers into patterns. Data interpretation turns events into
  "messages", gives each an importance, and links them by cause, part-of or associated-with. Document planning picks the
  few messages a text can hold, often 5 to 25 out of hundreds or thousands. Microplanning and realisation write the
  text. Each stage runs only when it is needed ([Reiter 2007](https://aclanthology.org/W07-2315.pdf)).
- **BT-45.** Production rules give each message an importance from 0 to 100. A bradycardia is weighed mainly by its
  duration (5 seconds unimportant, 5 minutes very important). Following Hallett and Scott, the event graph is split into
  clusters, small clusters are dropped, and the rest are mapped onto a "report spine" of central events. The document
  planner sets paragraph boundaries ([Reiter 2007](https://aclanthology.org/W07-2315.pdf)).
- **Rules written by a model, offline.** Llama 3 70B wrote 3,408 Python rules (plus about 110k from synthetic data),
  each accepted only if its output was within Levenshtein distance 5 of the reference. Results on WebNLG ([Warczyński et
  al. 2025](https://arxiv.org/html/2502.20609v1)):

| System | BLEU | Major hallucinations |
|---|---|---|
| Induced Python rules | 42.51 | 0.13 |
| Prompted Llama 3 | 38.26 | 0.07 |
| Fine-tuned BART | 53.28 | 0.33 |

  The rules ran the test set in 0.003 s on one CPU, 83 times faster than BART on a GPU.

**What they learnt.** Reiter found templates "clumsy and repetitive on paper", and calls document planning "perhaps the
least-understood aspect" of data-to-text ([Reiter 2007](https://aclanthology.org/W07-2315.pdf)). Each language port was
its own engineering project with its own test corpus: a treebank for [Dutch](https://aclanthology.org/W18-6508/), TIGER
for [German](https://aclanthology.org/W19-8651/). Thompson, Baig, Reiter and Yi compared UK and Nigerian driver-coaching
systems and found that content selection, the events reported and the style all differed with local knowledge, risks,
regulation, infrastructure and data availability ([INLG 2026](https://aclanthology.org/2026.inlg-long.60/)).

**Where it meets Ageforge.** `core/src/prose.rs` is a small English realiser (plurals, articles, agreement, lists), and
`prose::pick` varies wording by year and IDs without drawing from the world's dice. What Ageforge lacks is Reiter's
messages layer. `State::say()` is called from 384 sites in 36 core files, and each formats English inline. Everything
downstream recovers facts from the prose: news weighing, `metrics::times_told`, and the story on each page. The golden
fingerprint hashes the chronicle text, so any change of wording counts as a rules change.

### Versu

*Richard Evans and Emily Short (Linden Lab). 2012 to 2014. No longer supported after February 2014
([Short](https://emshort.blog/2014/02/20/post-linden/)).*

Versu is a text-based interactive drama in which every character is an autonomous agent ([Evans and Short
2014](https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf)).

- **Social practices.** A practice (a meal, a game of whist) offers actions to whoever fills its roles, and many
  practices run at once. Practices "merely provide suggestions" (abstract). Reactive practices are short-lived: each
  "destroys itself if anything more recent happens, to prevent agents reacting to 'old news'" (section IX.D).
- **Choosing actions.** Each agent scores its available actions and executes the highest. The authors' design rule
  follows from this: each action should change several qualities, or varied preferences will not produce varied
  behaviour.
- **Emotions.** An emotion remembers both its target and the event that caused it, and the interface shows both when a
  portrait is clicked.
- **Beliefs.** There is one shared world model, with per-agent beliefs only for chosen issues. General misunderstandings
  therefore "cannot be implemented fully".
- **The story manager.** It is itself a practice, and "it is rare indeed for the DM to override the characters'
  autonomy" (section II).

**What they learnt.**
- A 20-minute episode took about two months to write, and over 1,000 parameterised actions were written in a year.
- Holding all state as sentences made it inspectable. The authors call poor visibility of state the main obstacle to
  better AI.
- Characters controlled by the computer never take an option their desires would not prefer.

**Where it meets Ageforge.** Ageforge also scores choices per person and has no central manager. `opinion()` returns
only a number, though, where Versu keeps the cause beside each emotion. Ageforge goes past the limit Versu names: any
person can act against their nature at a stress cost (`core/src/heart.rs`, `reluctance`).

### Comme il Faut and Prom Week

*Josh McCoy, Mike Treanor, Ben Samuel, Aaron Reed, Michael Mateas and Noah Wardrip-Fruin (UC Santa Cruz). CiF from 2009;
Prom Week released free; paper 2014.*

Comme il Faut is a "social physics" engine ([McCoy et al.
2014](https://www.cs.uky.edu/~sgware/reading/papers/mccoy2014cif.pdf)).

- **Social exchanges.** An exchange has an intent, preconditions, an influence rule set for the initiator and another
  for the responder, and authored instantiations. The most salient instantiation whose preconditions hold is performed.
- **Volition.** Weights of the rules that hold are summed for each pair of characters. Rules are grouped into
  microtheories, each unified by a precondition over one or more predicates and consulted only when it holds. Prom Week
  had over 5,000 influence rules, 34 statuses and 44 traits.
- **Social facts database (SFDB).** Every exchange is stored with a time, a performance string and labels such as
  "cruel". Rules query it in three modes: true now, true in history (within n turns, m times in n turns, or ever), and
  times true. Time-ordered rules match sequences. In the "knight in shining armour" rule, A was wronged by B, then C was
  mean to B, so A wants to befriend C. Backstory carries negative timestamps, and dialogue recalls the past through
  templates such as `%SFDB_(cruel,i,r,7)%`.
- **Trigger rules.** These run after every exchange. Anyone dating two people becomes a "two-timer".

**What they learnt.** A big bag of rules becomes redundant and contradictory, and microtheories were the answer. Labels
were added to the SFDB to shrink the search space. The Kismet authors judge that Ensemble, CiF's successor, demands
significant authoring effort before characters come alive ([Summerville and Samuel
2020](https://mkremins.github.io/casual-creators-workshop/papers/ICCC20_paper_190.pdf)).

**Where it meets Ageforge.** `opinion.rs` is a CiF-like sum of conditional terms: shared trait +10, kin +20, spouse +25,
friend or rival ±60. Its memories are a light SFDB, but they have no labels, no counts and no ordered patterns. They
also fade, and are dropped once their subject dies. Peace is a flat yearly chance, not an offer the other side weighs.

### Façade

*Michael Mateas and Andrew Stern (Procedural Arts). GDC paper 2003; released free in 2005
([Wikipedia](https://en.wikipedia.org/wiki/Façade_(video_game))).*

Façade is a real-time 3D interactive drama: the player visits a couple, Grace and Trip, whose marriage is failing
([Mateas and Stern 2003](https://faculty.cc.gatech.edu/~isbell/classes/reading/papers/MateasSternGDC03.pdf)).

- **Beat sequencing.** A drama manager picks "beats", each with preconditions and effects, to follow a desired arc of
  story values. Evans and Short summarise the policy as choosing the beat that most closely matches the intended tension
  ([Versu paper](https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf)).
- **Joint behaviours.** Each beat is built from beat goals, and each step is a pair of joint behaviours, one for Grace
  and one for Trip.
- **Discourse acts.** Player input is reduced to discourse acts (36 in Table 1) and read in the context of the current
  beat.

**What they learnt.** The 2003 design aimed at a pool of about 200 beats. Evans and Short report that only 27 were
authored, in "three plus years"; Wikipedia says the work took over five years. Players could not see where they stood in
the "head games", and could feel "like she is fighting the parser" ([Versu
paper](https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf)).

**Where it meets Ageforge.** A sequencer that matches tension chooses events to fit an arc. That runs against a world
that is honest about cause, and it would need draws of its own. What transfers is choosing which true events to show,
and when.

### RimWorld

*Tynan Sylvester, Ludeon Studios. 2013 to present. The mechanics come from the community wiki, not from Ludeon.*

- **Storytellers.** An AI storyteller schedules incidents. A population curve scales the chance of events that add
  colonists (8.0 at no colonists, 1.0 at five, 0.0 at twelve). Raid points scale with difficulty from 10% to 220%
  ([wiki](https://rimworldwiki.com/wiki/AI_Storytellers)).
- **Opinion.** Opinion comes from relations and timed memories ([wiki](https://rimworldwiki.com/wiki/Social)):
  - a deep talk is +15 for 20 days;
  - being slighted is -5 and being insulted -15;
  - these three stack up to 10 times at ×0.9, while other memories have their own limits;
  - friend and rival bands are ±20 to ±100, and relations are one-directional;
  - a social fight starts on 4% of insults.
- **Story generator.** Sylvester's GDC 2017 talk frames RimWorld as a story generator, with features left out so that
  players "engage with features and story elements that aren't actually there" ([GDC
  Vault](https://gdcvault.com/play/1024232/)).

**What they learnt.** Randy's event density was cut to roughly match Cassandra's, and the wiki warns that "he will
sometimes send extremely difficult or unfair groups of events at you"
([wiki](https://rimworldwiki.com/wiki/AI_Storytellers)).

**Where it meets Ageforge.** Ageforge has no storyteller, by design: its incidents come from causes. Its memories decay
linearly, and the stronger memory of the same name wins, with no stacking. Friends and rivals need the two opinions to
sum above +60 or below -40. Commoners never fight over social slights.

### The Nemesis system

*Monolith Productions / Warner Bros. Shadow of Mordor 2014, Shadow of War 2017. US patent 10,926,179 B2 was granted on
23 February 2021. Google Patents lists it as active with an adjusted expiry of 11 August 2036, which it marks as an
assumption rather than a legal conclusion ([patent](https://patents.google.com/patent/US10926179B2/en)).*

- **Hierarchy.** An overlord sits over warchiefs, captains and soldiers. Ranks change with mission thresholds, and a
  power level sets base strength.
- **Traits and scars.** Traits are gained and lost as a nemesis rises. Scars follow from how the character was defeated,
  and after the NPC itself has been killed more than a set number of times, a "bag covering face" applies.
- **Remembered encounters.** Event records keep the outcome of past encounters, with a dialogue identifier, so later
  showdowns pick lines from them. A Player Interaction Score rises with each meeting.
- **Claims.** As summarised, claim 1 covers a player-operated avatar, an opposing NPC, and a detected event that changes
  a second NPC's parameters. Claims 19 and 36 are apparatus and means-plus-function forms. Dependent claims cover:
  - rank hierarchies: 4, 16, 22, 34;
  - status changes: 3, 10, 15, 21, 23, 33;
  - dialogue chosen from the event: 13, 31.

**What they learnt.** WB closed Monolith in February 2025 and cancelled its Wonder Woman game
([Pushsquare](https://pushsquare.com/news/2025/02/warner-bros-games-closes-multiple-studios-wonder-woman-cancelled)).
That game had been announced with a Nemesis System ([Screen
Rant](https://screenrant.com/wonder-woman-game-nemesis-system-middle-earth-confirmed/)). The cheap part of the idea is
that encounters are stored as data plus a dialogue ID, not as free text.

**Where it meets Ageforge.** Dragons already carry Nemesis-like grudges with no player involved: `Grudge {realm, town,
who, year, due, why}`, coming due 15 to 60 years later (`core/src/dragons.rs`). People hold vendettas too. What Ageforge
lacks is promotion driven by encounters, and scars or epithets earned by surviving. Anything shaped like promotion and
tied to a seated person should be checked by counsel before release.

### Watch Dogs: Legion

*Ubisoft Toronto. 2020.*

Any Londoner in the game can be recruited and played ([Game
Developer](https://gamedeveloper.com/design/how-watch-dogs-legion-s-play-as-anyone-simulation-works)).

- **Uprezzing.** Characters the player engages are given full detail ("uprezzed"), along with family or friends who have
  some active involvement with them. Hundreds are active at once, and older characters the player has not engaged are
  cycled out.
- **Propagating memories.** Memories of the player's actions propagate to friends and enemies, change loved ones'
  schedules, and can trigger revenge missions.
- **Census.** A tag knowledge base generates citizens by spreading outward from one fact along a web of constraints.
- **Pacing.** A player attention system makes missions wait for a quiet moment, and narrative cooldowns stop operatives
  over-commenting.

**What they learnt.** Fully generated missions fell short of the quality the team wanted, so they shipped authored beats
with locations chosen at runtime.

**Where it meets Ageforge.** Townsfolk are not people of the world until met. Deeds propagate more narrowly than in
Legion: `remember_kin` reaches only children, parents and spouse.

### The Sims

*Maxis / Electronic Arts. 2000 onward; story progression in The Sims 3 (2009).*

- **Advertisements.** Every object advertises which needs its behaviours satisfy, and autonomous Sims choose the
  behaviour that "maximizes their current happiness" ([Forbus and
  Wright](https://qrg.northwestern.edu/papers/Files/Programming_Objects_in_The_Sims.pdf)).
- **Extensibility.** The notes credit the interpreted Edith environment with making it possible to extend the simulation
  drastically by adding objects.
- **Story progression.** Households the player is not running marry, divorce, have children, change jobs, move and die
  on their own ([fan wiki](https://www.thesimswiki.com/wiki/Story_progression)).

**What they learnt.** The fan wiki records complaints that story progression is "notorious for emigrating random Sims at
any time whenever the town is considered to be overpopulated".

**Where it meets Ageforge.** Ageforge runs everyone at full rules every year, with no off-screen shortcut.

### Thousand Year Old Vampire

*Tim Hutchings. PDF 2019, hardcover 2020. Sold on itch.io from USD 15 ([itch.io](https://timhutchings.itch.io/tyov)).
Won IndieCade 2020 and ENNIE 2020 Gold ([Wikipedia](https://en.wikipedia.org/wiki/Thousand_Year_Old_Vampire)). A sequel
was crowdfunded in 2024.*

A solo journaling game: the player writes a vampire's life over centuries.

- **The memory budget.** The vampire holds at most 5 Memories, each of up to 3 Experiences, and an Experience is one
  sentence ([Wikipedia](https://en.wikipedia.org/wiki/Thousand_Year_Old_Vampire)). When all five slots are full, the
  player must forget a whole Memory or move one into the Diary
  ([play-through](https://www.enworld.org/threads/thousand-year-old-vampire-a-play-through.686881/)).
- **The Diary.** It holds 4 Memories and is itself a Resource. Memories in it cannot be recalled, and if the Diary is
  lost or stolen, every Memory in it is gone.
- **Prompts.** Play is a d10 minus d6 walk through about 80 numbered prompt pages. Each page holds one to three prompts,
  taken in turn on revisits
  ([play-through](https://enworld.org/threads/thousand-year-old-vampire-guillaume-dorl%C3%A9ans.693645/)).
- **Skills and Resources.** Skills are checked once and Resources are lost. If neither is available when demanded, "the
  game is over".
- **Struck through, not erased.** Forgotten Memories are struck through but stay visible.
- **The sequel.** It has "mechanics that make established facts untrue", and a hidden Death Die that the player checks
  against accumulated skulls ([Soloist](https://soloist.substack.com/p/thousand-year-old-vampire-sequel)).

**What they learnt.** In his October 2018 interview, Hutchings said "Memories are the core of the game" and that "What
will you choose to forget?" is the central decision ([EN
World](https://www.enworld.org/threads/thousand-year-old-vampire-arises-on-kickstarter.665830)). He was "trying to make
a two-person game" in which "the character you play has other ideas" ([Think Like A Game
Designer](https://justingarydesign.substack.com/p/tim-hutchings-thousand-year-old-vampire)). Michael Heron (March 2021)
found the output "a series of often causally disconnected narrative vignettes" ([Meeple Like
Us](https://www.meeplelikeus.co.uk/thousand-year-old-vampire-2020/)). Space-Biff instead reports that forgetting
produced story ([Space-Biff](https://spacebiff.com/2020/08/13/thousand-year-old-vampire/)). A reviewer advises broad
Memory headings so they hold more Experiences ([Words Deferred](https://wordsdeferred.com/tag/tim-hutchings/)).

**Where it meets Ageforge.** A seat's private journal keeps 200 entries and gives back the newest 8
(`game/src/agents.rs`). The seat's in-world memories are the newest 12 journal lines. Recency alone decides what is
kept, so the seat never chooses what to forget. There is also a defect at handover. When a seat passes to an heir,
`after_year` changes `seat.spec.person` but leaves `seat.private` as it was, so the heir is told the dead parent's
entries as "Your private journal (yours alone...)".

### The Veritable Records of the Joseon Dynasty (Sillok)

*Joseon court historians. The records cover 25 reigns, Taejo to Cheoljong: 1392 to 1863 and 472 years per
[NIKH](https://sillok.history.go.kr/intro/english.do), or 1392 to 1865 and 473 years per
[Wikipedia](https://en.wikipedia.org/wiki/Veritable_Records_of_the_Joseon_Dynasty). National Treasure 151, UNESCO Memory
of the World since 1997, online since 2006.*

The Sillok is a working real-world design for keeping a record apart from the court's version of events.

- **Sealed notes.** Assigned historians took notes that no one, the ruler included, could read. Leaks were heavily
  punished. Historians' names on their notes were suspended under Injong and restored under Myeongjong
  ([NIKH](https://sillok.history.go.kr/intro/english.do)).
- **Compilation after the reign.** After each reign, a temporary bureau compiled the annal in three drafts: extract,
  then add, cut and correct, then even out the style. The source notes and drafts "were all washed clean in order to
  safeguard state secrets", with only the Royal Secretariat diaries exempt.
- **Closed archives.** After compilation even the ruler could not view the records. Precedents were copied out by
  excerpt, and the sets were aired every three years.
- **Naming and revision.** A deposed king got a lesser "daily record" (*ilgi*). Danjong's was retitled after his own
  status was restored: restored 1698 and retitled 1704 per
  [Hur](https://books.openedition.org/pressesinalco/34296?dir=prev), while Wikipedia gives 1698 for the renaming. Later
  factions commissioned revisions, and the original and revised editions survive side by side.
- **Redundant copies.** Extra copies were kept from 1445. Only Jeonju's survived the invasions of 1592 to 1598, and it
  was reprinted from 1603 to 1606. From about 1678, four sets were held in mountain archives.

**What they learnt.** Hur says revisions reflected "shifting factional politics that demanded a new historical
perspective", while the originals kept their credibility
([Hur](https://books.openedition.org/pressesinalco/34296?dir=prev)). The seal held against a king who asked: Taejong's
fall from his horse is recorded together with his order "Do not let the historians know about this"
([Wikipedia](https://en.wikipedia.org/wiki/Veritable_Records_of_the_Joseon_Dynasty)). It failed at compilation in 1498.
A historian's insertion of his teacher's writing critical of Sejo's usurpation led to executions and at least 18 exiles
([literati purges](https://en.wikipedia.org/wiki/Korean_literati_purges)). Gojong's and Sunjong's records were compiled
under Japanese interference from 1934 and are excluded from the national listings
([Wikipedia](https://en.wikipedia.org/wiki/Veritable_Records_of_the_Joseon_Dynasty)).

**Where it meets Ageforge.** Ageforge's chronicle is true by construction. It has no second, compiled layer. Its
in-world chronicle works (`core/src/works.rs`) carry a title, an author and copies that spread along trade routes, but
no content or slant. A seat's private journal is already a sealed note: a test asserts that it never reaches the world
or its record.

### Brief entries

| Name | What it is | Why it matters here | Source |
|---|---|---|---|
| Using ChatGPT for Story Sifting (Méndez and Gervás, ICCC 2023) | ChatGPT as a sifter over a romance-simulation log, compared with a genetic algorithm | ChatGPT forgot instructions, summarised instead of selecting, added events not in the log, and gave vague reasons. Its prose was better. Their split: an algorithm selects, the model renders | [paper](https://computationalcreativity.net/iccc23/papers/ICCC-2023_paper_124.pdf) |
| Gervás and Méndez log generator (Applied Sciences, August 2026) | A rule-based, affect-driven social simulation built to produce logs for sifting research | Events carry co-located witnesses and reasons. Logs are seeded JSON Lines. Interest is a two-part profile (reversals plus Polti coverage). Invariants held in all 300 runs | [paper](https://www.mdpi.com/2076-3417/16/16/8218) |
| Automated Sifting of Stories from Simulated Storyworlds (prototype Arc Sift; Leong, Porteous, Thangarajah, IJCAI-22) | Sifting by drawn fortune arc, using dynamic time warping over pairwise relationship scores | Users matched arcs to stories 84.4% of the time for rags to riches, but only 50% for Oedipus and Cinderella | [paper](https://ijcai.org/proceedings/2022/686) |
| LegendsViewer-Next (Kromtec; MIT) and Dwarf Grandpa | A browser for Dwarf Fortress legends exports: tables, maps, family trees. Dwarf Grandpa narrated notable lives afterwards | Covers the ground of Ageforge's pages, but outside the game and after the fact | [repo](https://github.com/Kromtec/LegendsViewer-Next), [Felt](https://mkremins.github.io/publications/Felt_SimpleStorySifter.pdf) |
| Neighborly (Johnson-Bey, Nelson, Mateas, CoG 2022) | A rebuild of Talk of the Town for any setting | Keep sifting patterns decoupled from engine internals | [paper](https://www.kmjn.org/publications/Neighborly_CoG22.pdf) |
| Louchart and Aylett | The emergent-narrative programme: "a web of stories, each constructed by a character" | The theory behind immersive seats keeping their own journals | [page](https://www.macs.hw.ac.uk/~ruth/narrative.html) |
| Wildermyth Legacy | Retired heroes return in later campaigns at tiers 1 to 5 | Keeps identity (themes, scars, hook resolutions) while capping power: a test for what an heir inherits | [wiki](https://wildermyth.com/wiki/Legacy) |
| Kismet (Summerville and Samuel, 2020) | A small social simulation language | Bystanders witness an action by how noticeable it is. It is designed to feed a sifter | [paper](https://mkremins.github.io/casual-creators-workshop/papers/ICCC20_paper_190.pdf) |
| Shadows of Doubt (ColePowered; early access 24 April 2023, 1.0 on 26 September 2024) | A detective game in a simulated city | Blame flows along facts, each capped by its reliability. Failsafes (smell, sound) make sure the story is found | [devblog](https://colepowered.com/?p=34184), [Gematsu](https://www.gematsu.com/2024/08/shadows-of-doubt-launches-september-26) |
| Procedural Storytelling in Game Design (Short and Adams, eds., 2019) | A practitioner volume | Chapters on generating histories and on Dwarf Fortress; only the contents were read | [publisher](https://www.routledge.com/Procedural-Storytelling-in-Game-Design/Short-Adams/p/book/9781138595309) |
| Emily Short on procedural narrative | Criteria for judging generators: interlocking systems, stakes, polysemy, expressive range | A checklist for the calibration and spread reports | [blog](https://emshort.blog/2019/05/21/curating-simulated-storyworlds-james-ryan/) |
| inZOI Smart Zoi (Krafton with NVIDIA, early access 2025) | A small on-device model drives a life-sim character's actions and nightly plan | Opt-in and RTX-only: a model layer over a rule-driven character, not a replacement for it | [NVIDIA](https://www.nvidia.com/en-gb/geforce/news/nvidia-ace-naraka-bladepoint-inzoi-launch-this-month) |

## What holds across the family

- **Structure first, story second.** Every working sifter runs over structured events with actors and causes. Examples:
  Felt's direct-cause IDs, Chroniqueur's causal bookkeeping, Hennepin's causality revised for explainability, CiF's
  SFDB, Kismet's history, the witness sets of Gervás and Méndez, and Reiter's messages. Felt's ad-hoc predecessor and
  Sheldon's procedural Python patterns show the cost of not having a declarative query language over that structure.
- **Selection is the least-understood part.** Reiter calls document planning the least-understood stage. In [Lessard et
  al.](https://www.pcgworkshop.com/archive/lessard2026narrative.pdf), none of the selection heuristics made a measurable
  difference to readers, and the control story won. Méndez and Gervás found language models narrate well and select
  badly.
- **Rarity ranks well inside a pattern and badly across a world.** StU's per-pattern rarity matched raters 84% of the
  time. The same idea applied to whole chains in Chroniqueur returned long, meaningless outliers.
- **Show the state and its reasons.** Versu's authors call poor visibility the main obstacle. Façade's hidden "head
  games" were one of its named failures. Sims story progression drew complaints about unexplained emigration. Watch
  Dogs: Legion generates a reason for each citizen's dislike.
- **Authoring cost is the binding limit.** Façade (27 beats authored), CiF (rules that became redundant and
  contradictory), Ensemble, Starfreighter's stalled content, and Legion's invisible labour on Census.
- **Where determinism matters, language models narrate rather than decide.** At runtime Ledger of Ages uses a model only
  to voice game-built templates (generative tools helped write those templates offline). Warczyński et al. use a model
  offline to write deterministic rules. Méndez and Gervás and Lessard et al. keep selection deterministic. inZOI is the
  exception: its model does decide, governing a character's actions and thoughts and revising its daily schedule, but it
  ships only as an opt-in layer over rule-driven characters
  ([NVIDIA](https://www.nvidia.com/en-gb/geforce/news/nvidia-ace-naraka-bladepoint-inzoi-launch-this-month)).
- **Forgetting and partial accounts make story.** Thousand Year Old Vampire's memory budget, Talk of the Town's mutation
  and forgetting, Caves of Qud's artefact-borne gospels, and the Sillok's sealed record set against the court's.
- **Saying versus leaving unsaid.** Caves of Qud and RimWorld leave connections for players to supply. Chroniqueur,
  Hennepin and Ageforge state causes.

## Where Ageforge stands

**What Ageforge already does that the family does not.**
- **Causes are true and found when the line is written.** `criers.rs` tells a price only with a cause found in a fixed
  order. Caves of Qud invents causes after the event, and Chroniqueur searches chains after the fact.
- **News is budgeted at source.** `criers.rs` caps price lines at 6 a year, tells a town's prices at most once in 20
  years, and covers only towns over 2,000 people or seats. None of the sifters read here budgets its output this way.
- **A house is followed across generations.** `news.rs` `Follow` records each handover in the world's record and keeps a
  saga of every head. LegendsViewer-Next offers family trees only.
- **Telling cannot change the world.** The criers draw from neither generator, and a watched run is recorded as the same
  years a button would have run. No paper here addresses whether surfacing a story can perturb a seeded run.
- **Model voices are checked against the world.** An `agents.rs` test refuses a voice that names a sum the world never
  held. This is the guard Méndez and Gervás found missing.
- **Scale.** Chroniqueur's test world ran 61 years, and Talk of the Town has about 200 residents. Ageforge ran half a
  million people for 617 years, with a counted 1,000-year forgetting horizon.
- **Grudges without a player.** Dragons return for revenge decades later.
- **People can act against their nature at a cost**, which Versu could not do for its own characters.
- **Relationship constants are sourced and measured.** Those in `opinion.rs` cite published social science and were
  measured over 36 worlds, and `stats --spread` separates a change from chance. CiF, Versu and RimWorld numbers are
  designer-tuned, and no source opened here reports a measure of them.
- **Wording varies without spending the world's dice.** `prose::pick` chooses by year and IDs.
- **Calibration against history.** Every world reports its numbers beside pre-modern ranges, and seats can pass to
  heirs. Ledger of Ages claims neither.

**What the family does that Ageforge lacks.**
- **Structured events.** Events with actors, targets and cause links. Ageforge has text plus 17 coarse kinds.
- **Matching across events.** Multi-event and incremental patterns, and a view of open threads.
- **Ranking within a kind.** For example, which "A new dynasty" matters most.
- **Bounded stories.** Stories with a start and an end (a war, a reign), and a main story for the whole world when a run
  ends.
- **Story measures** (reversals, cast) beside the demographic calibration.
- **Opinion with reasons.** A breakdown of an opinion into named terms, a permanent labelled record of deeds, and peace
  as an offer the other side weighs.
- **Wider spread of knowledge.** Grudges that spread beyond close kin. Witnessing by presence (a scandal is found by the
  spymaster's roll).
- **Battle reasons.** A stated reason a battle was won.
- **Slanted accounts.** In-world accounts that can differ from the truth.
- **Seat memory.** Memory chosen by the seat rather than kept by recency, and a clean handover to an heir (the private
  journal leaks today).
- **World settings** beyond name, seed and size (in the world-settings pull request, rules 45).
- **A wording-proof fingerprint.** The golden fingerprint treats every wording change as a rules change.

## Ideas from this family

| Idea | From | Where it would land | Value | Effort | Risk |
|---|---|---|---|---|---|
| A structured event beside every chronicle line: kind (building on the `kind` that `say()` already takes and stores in `log_kind`), person, realm and place IDs with roles, numbers, and cause IDs. Pages link by ID, and everything below becomes a query | [Felt](https://mkremins.github.io/publications/Felt_SimpleStorySifter.pdf), [Chroniqueur](https://www.pcgworkshop.com/archive/lessard2026narrative.pdf), [Gervás and Méndez 2026](https://www.mdpi.com/2076-3417/16/16/8218), [Reiter 2007](https://aclanthology.org/W07-2315.pdf) | `core/src/state.rs` (`log`, `log_kind`, `say`), the say() call sites, `game/src/session.rs` Event, `pages.rs`, `news.rs`, `metrics.rs` | 5 | L | 384 call sites. Bump the save version. Prose must stay byte-identical, and the record must stay out of hashed state, or rules bump. The 1,000-year horizon must prune it |
| Open threads: Winnow-style partial matches (vengeance sworn then taken, bounty posted then claimed, claimant war begun then won, curse awaiting its age), shown on the Tracked tab, closed with a letter, and promoted to the desk past a completion share | [Winnow](https://mkremins.github.io/publications/Winnow_AIIDE2021.pdf), [Loose Ends](https://mkremins.github.io/publications/LooseEnds_AIIDE2022.pdf) | New `game/src` module beside `news.rs`; `Follow`, `Letter` | 5 | M | Needs the structured events. The pool grows with population, so limit it to rulers, heirs, tracked people and heroes. Session-side, so replay is unaffected |
| World settings in Ledger of Ages' shape: land shape, number of peoples, named rule settings, history length. Prefer closed choices so every combination can be tested, and record all of them in `meta.json` | [Ledger of Ages](https://store.steampowered.com/app/5399180/Ledger_of_Ages/?l=english) | `game/src/ui.rs` NewWorld, `game/src/session.rs` founding | 5 | L | The test surface multiplies. Default paths must draw exactly as before. Calibration covers defaults only |
| Feuds that outlive the feuders: when the subject dies, move part of a strong grudge to their heir or house, and spread deeds more weakly to friends and house; peace and intermarriage wear it down | [Nemesis](https://patents.google.com/patent/US10926179B2/en), [Legion](https://gamedeveloper.com/design/how-watch-dogs-legion-s-play-as-anyone-simulation-works), [CiF](https://www.cs.uky.edu/~sgware/reading/papers/mccoy2014cif.pdf) | `core/src/opinion.rs` (`fade`, `remember_kin`), `heart.rs`, `people.rs` House | 5 | M | Changes outcomes: rules bump and new golden hashes. May raise ruler murders and wars. That it helps against one house holding 41 of 49 thrones is a hypothesis to test with `stats --spread` |
| Rank letters within a kind by how rare their properties are (ruler's age, legitimacy band, kinship of the two sides, child ruler), and fold the rest into a count ("and 17 other wars") | [StU](https://mkremins.github.io/publications/StU_ICIDS2022.pdf), [Lessard et al.](https://www.pcgworkshop.com/archive/lessard2026narrative.pdf) | `game/src/news.rs` `weigh()`, `Digest::lines` | 4 | M | StU counted across all matches of one pattern; a trailing window would be an adaptation. Keep it inside a kind and never rank whole chains. Presentation only |
| Chapters and annals: a war, a reign or a dynasty told as one bounded story with its cast and reversals, compiled when it ends (in Joseon style, a deposed ruler's annal is a "daily record", retitled if that ruler's own standing is restored) | [Retellings](https://mkremins.github.io/publications/EvaluatingViaRetellings.pdf), [Sillok](https://sillok.history.go.kr/intro/english.do), [Hur](https://books.openedition.org/pressesinalco/34296?dir=prev) | The books writer in `game/src`; realm, house and dynasty pages | 4 | M | Needs war IDs linked to battles and peace. Compile at the end of the reign, before the horizon thins the chronicle. Words only |
| End-of-run story of the world: score archetypes (largest empire, richest family, usurper, the house on the most thrones, the longest dynasty) against the finished world, then pick each story's events by importance and a report spine | [Ledger of Ages](https://store.steampowered.com/app/5399180/Ledger_of_Ages/?l=english), [Reiter 2007](https://aclanthology.org/W07-2315.pdf) | New book in `game/src/books.rs`; first card of the Digest | 4 | M | "5 to 25 events" is Reiter's general observation, not a BT-45 rule. The weights are hand-tuned, so pin the choices for a few seeds in a test |
| An opinion explainer: `opinion_terms(a, b)` returns the named terms behind the number, shown on person pages and to seats, with a test that the sum equals `opinion()` | [Versu](https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf), [Façade via Versu](https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf) | `core/src/opinion.rs`, books and seat views | 4 | S | Two code paths could drift; the equality test guards it. Read-only |
| A permanent labelled deed record (year, actor, target, label), queried as true now, in the last n years, and times true, so talk can recall a betrayal decades later | [CiF](https://www.cs.uky.edu/~sgware/reading/papers/mccoy2014cif.pdf) | `core/src/opinion.rs` `remember`, `people.rs`, `talk.rs` | 4 | M | Size over centuries, so limit it to named people. Opinion terms that read it change outcomes |
| Seat memory slots: N themed Memories of up to K one-sentence Experiences, where the agent chooses what to forget when full; forgotten ones stay visible, struck through; the person's origin line is pinned | [Thousand Year Old Vampire](https://www.enworld.org/threads/thousand-year-old-vampire-a-play-through.686881/) | `game/src/agents.rs` (`Seat.private`), `immersion.rs`, `core/src/agency.rs` `hand_view` | 4 | M | Outside the world, so replay is safe if core never reads it. Cap Experience length. Fall back to the oldest if the agent will not choose |
| Pin outcomes, not wording: hash kinds, IDs and numbers in the golden fingerprint, and keep a separate text golden test | [SimpleNLG family](https://aclanthology.org/W09-0613.pdf) | `core/tests/world.rs` | 4 | M | Needs a one-off rules bump. Keep the text test, or accidental drift goes unseen |
| Story measures in the calibration report: reversals per house, share of headlines naming a person, busiest cast, share of entries with a cause, concentration of news on one house | [Retellings](https://mkremins.github.io/publications/EvaluatingViaRetellings.pdf), [Gervás and Méndez 2026](https://www.mdpi.com/2076-3417/16/16/8218) | `core/src/metrics.rs`, calibration writer | 3 | S | Not validated against readers: report a profile, not pass or fail |
| Pacing of telling: rank the year's news by salience to the followed person, give each kind a cooldown, summarise quiet stretches | [Legion](https://gamedeveloper.com/design/how-watch-dogs-legion-s-play-as-anyone-simulation-works) | `game/src` session, news desk, seat prompts | 3 | S | Must not hide what an immersive seat's person would know |
| Peace as an offer the other side weighs, with refusal remembered and seats given offer, accept and refuse choices | [CiF](https://www.cs.uky.edu/~sgware/reading/papers/mccoy2014cif.pdf), [Versu](https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf) | `core/src/opinion.rs` peace constants, `agency.rs` | 3 | M | Rules bump. The "rivals at peace" median will move |
| Survivors who grow: fighting free or surviving an attempt earns renown, a memory on both sides, perhaps an epithet; the sender's house becomes a rival | [Nemesis](https://patents.google.com/patent/US10926179B2/en), [Shadows of Doubt](https://colepowered.com/?p=34184) | `core/src/fates.rs`, `people.rs` epithet | 3 | S | Rules bump. Keep it world-driven, and have counsel check anything shaped like promotion for seats against the patent |
| Heir handover: the parent's private entries become a "diary left by" the forebear (up to 4) that the heir reads but does not remember; show an inheritance sheet of vendettas, oaths and debts that keeps identity and rations power | [Thousand Year Old Vampire](https://en.wikipedia.org/wiki/Thousand_Year_Old_Vampire), [Wildermyth](https://wildermyth.com/wiki/Legacy) | `game/src/agents.rs` `after_year`, `immersion.rs` dispatch | 3 | S | Fixes today's leak. Old seat files lack a person tag on entries, so treat untagged entries as the first holder's |
| The diary as a thing in the world: bind archived Memories to the keepsake journal heirloom, so they can be lost, stolen or inherited | [Thousand Year Old Vampire](https://en.wikipedia.org/wiki/Thousand_Year_Old_Vampire) | `core/src/works.rs` keepsakes, `agents.rs` | 3 | M | A new item is a rules bump. The text must never enter the record; extend the existing test |
| Court accounts beside the sealed record: in-world chronicle works carry a slant set by the author's standing; immersive seats hear the court version and the books show both | [Sillok](https://sillok.history.go.kr/intro/english.do) | `core/src/works.rs`, `game/src/immersion.rs` | 3 | L | Keep the first version words-only and hash-chosen. If slant feeds opinion, it is a rules bump |
| Fortune arcs for houses and people, classified against the classic shapes with dynamic time warping, so a player can find "houses that rose and fell" | [Arc Sift](https://ijcai.org/proceedings/2022/686) | House saga, Tracked tab, `dynasties.md` | 3 | M | Users matched some shapes only 50% of the time, so label softly. Sample curves by decade |
| A model narrator only after a deterministic sift, given the chain and cast, with output that names anything outside them rejected | [Méndez and Gervás](https://computationalcreativity.net/iccc23/papers/ICCC-2023_paper_124.pdf), [Lessard et al.](https://www.pcgworkshop.com/archive/lessard2026narrative.pdf) | `game/src` voice and agents plumbing | 3 | M | Its text must never enter the record. GPT-4 was generally, not always, ranked below the human writer |
| Say what decided each battle (the strength term that weighed most) and store it in `battles_fought` | [Ledger of Ages](https://store.steampowered.com/app/5399180/Ledger_of_Ages/?l=english) | `core/src/war.rs` | 3 | S | Changes text: golden hash and rules bump, unless outcomes are already pinned without wording. No new draws |
| A one-sentence Experience in the agent protocol: each year folded into one sentence under a named Memory heading | [Thousand Year Old Vampire](https://en.wikipedia.org/wiki/Thousand_Year_Old_Vampire), [Words Deferred](https://wordsdeferred.com/tag/tim-hutchings/) | `tools/agents/PROTOCOL.md`, `immersion.rs` wording | 3 | S | Prompt only. Measure compliance in `private.jsonl` |
| A fixed history length ("run 200 years and tell me what happened") ending in the story book, kept resumable | [Ledger of Ages](https://store.steampowered.com/app/5399180/Ledger_of_Ages/?l=english) | `news.rs` Watch, session meta | 3 | S | None to replay if recorded as ordinary advances |
| Player-written watch patterns over structured events, beyond the 8 fixed stops | [Winnow](https://mkremins.github.io/publications/Winnow_AIIDE2021.pdf) | `news.rs` STOPS and Watch | 2 | M | A user-facing format to version |
| A narrated story read by an external local speech program over the JSON-lines protocol | [Ledger of Ages](https://store.steampowered.com/app/5399180/Ledger_of_Ages/?l=english), [Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M) | `game/src/voice.rs` pattern | 2 | M | Python dependencies. Audio is never recorded. Check licences before bundling |
| A small phrase-spec layer in `prose.rs`, only if the chronicles are ever localised | [SimpleNLG](https://aclanthology.org/W09-0613.pdf), [Dutch port](https://aclanthology.org/W18-6508/), [pyrealb](https://pypi.org/project/pyrealb/) | `core/src/prose.rs`, the say() sites | 2 | L | Large, with no value for English play. Each language needs its own test corpus. pyrealb's licence is stated inconsistently (MIT on PyPI, Apache-2.0 in the README) |
| The historians' purge: an annal compiled under a tyrant that holds damning lines may cost its author | [Korean literati purges](https://en.wikipedia.org/wiki/Korean_literati_purges) | Core, near `works.rs` and succession | 2 | M | Rules bump. Adds tyranny-driven killing while child rulers already carry extreme tyranny, so gate it on adult rulers |

## Not confirmed

- **Primary texts not read.**
  - Ryan's dissertation PDF (over 10 MB); his arguments come from Short's review and from the Kreminski papers.
  - The Bad News paper (certificate error).
  - *Why Are We Like This?*, whose directionlessness figure comes from the Loose Ends paper.
  - Eladhari's "Re-Tellings".
  - Facade's beat-selection formula (in Mateas's dissertation).
  - The verbatim text of the Nemesis patent's claim 1 (only a summary was read).
- **Story-sifting work seen only in search results.**
  - "Stories from the Bottom Up" (composable sifting patterns, probably FDG 2025).
  - Shepherd (AIIDE 2024, a sifter used as a drama manager).
  - Awash.
  - An AIIDE 2025 workshop paper on Amorphous Fortress logs.
  - Méndez and Gervás's evolutionary sifter.
  - StoryBox.
  - Kreminski's Synthesifter.
  - Kismet's renaming to Lachesis.
  - The Ensemble paper.
- **RimWorld.** All mechanics come from the fan wiki. No Ludeon source and no statement by Sylvester on apophenia was
  found, and storyteller timing was not found. The idea that RimWorld shows opinion as a list of relations and memories
  was not confirmed, so the opinion explainer above does not rely on it.
- **Ledger of Ages.** Every mechanism is a store-page claim. How its rules are set and how it picks its story are not
  published, the developer has no other presence, and no follower count was confirmed.
- **Thousand Year Old Vampire rules.**
  - Experiences per Memory: three in most sources, four in Meeple Like Us.
  - The end condition differs between sources.
  - The starting state and the sequel's crowdfunding totals were not seen.
  - The claim that the book contradicts itself on "last eight" or "last nine" prompts was removed: the difference is
    between two blog posts.
- **The Sillok.**
  - Volume counts disagree: 1,893, 1,700 and 1,707.
  - The 2033 English translation target has no recent update.
  - A Westerner-faction rewrite in 1657 was not confirmed.
  - Whether Yeonsangun read the drafts himself was not confirmed.
- **Other claims.**
  - Shadows of Doubt's shipped murder logic (only a 2018 devblog was read).
  - inZOI's full release and model size.
  - Whether the Wildermyth wiki is official.
  - SimpleNLG-NL's success rate.
  - Whether a Rust SimpleNLG exists.
  - Crusader Kings III and Dwarf Fortress, which Ageforge's heart and opinion systems resemble, were not researched for
    this family.
- **Removed as wrong or unsupported.**
  - That Winnow matches Felt's performance.
  - That the Nemesis claims never use "memory".
  - That Nemesis shipped in only the two Middle-earth games.
  - That Ryan's dissertation chair was Michael Mateas.
  - A quoted "whispers the name of Durob" chronicle line.
  - An idea to revise annals "when a new house takes the throne": Sillok revisions followed changes of faction within
    one dynasty.
- **Projects dropped.** None.

## Sources

- [Lessard et al. 2026, Narrative Gold Digging (FDG)](https://www.pcgworkshop.com/archive/lessard2026narrative.pdf)
- [Emily Short, review of Ryan's Curating Simulated
  Storyworlds](https://emshort.blog/2019/05/21/curating-simulated-storyworlds-james-ryan/)
- [Ryan et al. 2015, Talk of the Town (AIIDE workshop)](https://cdn.aaai.org/ojs/12825/12825-52-16341-1-2-20201228.pdf)
- [Johnson-Bey, Nelson, Mateas 2022, Neighborly](https://www.kmjn.org/publications/Neighborly_CoG22.pdf)
- [Kreminski et al. 2019, Felt](https://mkremins.github.io/publications/Felt_SimpleStorySifter.pdf)
- [Kreminski et al. 2021, Winnow](https://mkremins.github.io/publications/Winnow_AIIDE2021.pdf)
- [Winnow repository](https://github.com/mkremins/winnow)
- [Kreminski et al. 2022, Select the Unexpected](https://mkremins.github.io/publications/StU_ICIDS2022.pdf)
- [Kreminski et al. 2022, Loose Ends](https://mkremins.github.io/publications/LooseEnds_AIIDE2022.pdf)
- [Kreminski publication list](https://mkremins.github.io/)
- [Kreminski et al. 2019, Evaluating via
  Retellings](https://mkremins.github.io/publications/EvaluatingViaRetellings.pdf)
- [Grinblat and Bucklew 2017, Caves of Qud histories](https://pcgworkshop.com/archive/grinblat2017subverting.pdf)
- [Ledger of Ages, Steam page](https://store.steampowered.com/app/5399180/Ledger_of_Ages/?l=english)
- [Kokoro-82M model card](https://huggingface.co/hexgrad/Kokoro-82M)
- [SimpleNLG repository](https://github.com/simplenlg/simplenlg)
- [Gatt and Reiter 2009, SimpleNLG](https://aclanthology.org/W09-0613.pdf)
- [Reiter 2007, data-to-text architecture](https://aclanthology.org/W07-2315.pdf)
- [Warczyński, Lango, Dušek 2025, LLM-written rule generators](https://arxiv.org/html/2502.20609v1)
- [Thompson, Baig, Reiter, Yi, INLG 2026](https://aclanthology.org/2026.inlg-long.60/)
- [SimpleNLG-NL, INLG 2018](https://aclanthology.org/W18-6508/)
- [SimpleNLG-DE, INLG 2019](https://aclanthology.org/W19-8651/)
- [pyrealb on PyPI](https://pypi.org/project/pyrealb/)
- [Evans and Short 2014, Versu](https://www.cs.uky.edu/~sgware/reading/papers/evans2014versu.pdf)
- [Emily Short 2014, after Linden](https://emshort.blog/2014/02/20/post-linden/)
- [McCoy et al. 2014, Comme il Faut](https://www.cs.uky.edu/~sgware/reading/papers/mccoy2014cif.pdf)
- [Summerville and Samuel 2020, Kismet](https://mkremins.github.io/casual-creators-workshop/papers/ICCC20_paper_190.pdf)
- [Mateas and Stern 2003, Façade
  (GDC)](https://faculty.cc.gatech.edu/~isbell/classes/reading/papers/MateasSternGDC03.pdf)
- [Façade, Wikipedia](https://en.wikipedia.org/wiki/Façade_(video_game))
- [RimWorld wiki, AI storytellers](https://rimworldwiki.com/wiki/AI_Storytellers)
- [RimWorld wiki, Social](https://rimworldwiki.com/wiki/Social)
- [Sylvester, GDC 2017 talk](https://gdcvault.com/play/1024232/)
- [US patent 10,926,179 B2 (Nemesis)](https://patents.google.com/patent/US10926179B2/en)
- [Pushsquare, Monolith
  closure](https://pushsquare.com/news/2025/02/warner-bros-games-closes-multiple-studios-wonder-woman-cancelled)
- [Screen Rant, Wonder Woman and
  Nemesis](https://screenrant.com/wonder-woman-game-nemesis-system-middle-earth-confirmed/)
- [Game Developer, Watch Dogs: Legion
  simulation](https://gamedeveloper.com/design/how-watch-dogs-legion-s-play-as-anyone-simulation-works)
- [Forbus and Wright, Programming Objects in The
  Sims](https://qrg.northwestern.edu/papers/Files/Programming_Objects_in_The_Sims.pdf)
- [The Sims wiki, Story progression](https://www.thesimswiki.com/wiki/Story_progression)
- [Thousand Year Old Vampire, itch.io](https://timhutchings.itch.io/tyov)
- [Thousand Year Old Vampire, Wikipedia](https://en.wikipedia.org/wiki/Thousand_Year_Old_Vampire)
- [EN World, Hutchings interview, October
  2018](https://www.enworld.org/threads/thousand-year-old-vampire-arises-on-kickstarter.665830)
- [EN World, TYOV play-through](https://www.enworld.org/threads/thousand-year-old-vampire-a-play-through.686881/)
- [EN World, TYOV play-through (Guillaume
  d'Orléans)](https://enworld.org/threads/thousand-year-old-vampire-guillaume-dorl%C3%A9ans.693645/)
- [Think Like A Game Designer #56](https://justingarydesign.substack.com/p/tim-hutchings-thousand-year-old-vampire)
- [Meeple Like Us review](https://www.meeplelikeus.co.uk/thousand-year-old-vampire-2020/)
- [Space-Biff review](https://spacebiff.com/2020/08/13/thousand-year-old-vampire/)
- [Words Deferred posts](https://wordsdeferred.com/tag/tim-hutchings/)
- [Soloist, TYOV sequel](https://soloist.substack.com/p/thousand-year-old-vampire-sequel)
- [NIKH, Veritable Records introduction](https://sillok.history.go.kr/intro/english.do)
- [Veritable Records of the Joseon Dynasty,
  Wikipedia](https://en.wikipedia.org/wiki/Veritable_Records_of_the_Joseon_Dynasty)
- [Hur Nam-lin 2020, Encyclopédie des historiographies](https://books.openedition.org/pressesinalco/34296?dir=prev)
- [Korean literati purges, Wikipedia](https://en.wikipedia.org/wiki/Korean_literati_purges)
- [Méndez and Gervás 2023, ChatGPT for story
  sifting](https://computationalcreativity.net/iccc23/papers/ICCC-2023_paper_124.pdf)
- [Gervás and Méndez 2026, Applied Sciences 16(16) 8218](https://www.mdpi.com/2076-3417/16/16/8218)
- [Leong, Porteous, Thangarajah 2022, IJCAI](https://ijcai.org/proceedings/2022/686)
- [LegendsViewer-Next repository](https://github.com/Kromtec/LegendsViewer-Next)
- [Aylett, emergent narrative page](https://www.macs.hw.ac.uk/~ruth/narrative.html)
- [Wildermyth wiki, Legacy](https://wildermyth.com/wiki/Legacy)
- [ColePowered DevBlog #10](https://colepowered.com/?p=34184)
- [Gematsu, Shadows of Doubt launch date](https://www.gematsu.com/2024/08/shadows-of-doubt-launches-september-26)
- [Procedural Storytelling in Game Design, publisher
  page](https://www.routledge.com/Procedural-Storytelling-in-Game-Design/Short-Adams/p/book/9781138595309)
- [NVIDIA, inZOI Smart
  Zoi](https://www.nvidia.com/en-gb/geforce/news/nvidia-ace-naraka-bladepoint-inzoi-launch-this-month)
