//! Requests: what the people of the world ask of a played person, as quests with markers, deadlines and rewards.
//!
//! **Where they come from.** A request is a real need of the person who makes it (`needs_of`), read from the world:
//! a beast near their town, famine or sickness at home, a kinsman's killer alive, a rival, an outlaw at large, a lost
//! heirloom in another's hands, a child to teach, a lover far off, a war going badly. The kinds follow the motivations
//! of Doran and Parberry's study of quests (protection, comfort, serenity, knowledge, reputation, conquest, wealth,
//! ability, equipment), each tied to the world fact that moves it.
//!
//! **How they run.** A need is raised in conversation (`talk`, about their trouble) and offered on terms; the player
//! accepts, declines or haggles. A request taken has a marker (who, where, what), a deadline, and an objective the
//! world itself settles: the beast dead, the town fed, the killer slain, the words carried, the heirloom in its
//! owner's hands. Done, it is told to the one who asked, who pays what they promised from their purse (or their
//! realm's, if they rule or sit at court), remembers it, tells their friends, and may send the player on to someone
//! else with a trouble of their own: requests chain from person to person. A request not done by its deadline fails,
//! and is remembered too; one whose asker or target is gone is void.
//!
//! A world where no one is played holds no requests and runs exactly as before.

use serde_json::{json, Map, Value};

use crate::people::*;
use crate::state::State;
use crate::beats::Beat;
use crate::talk::{grammar, Ctx};

/// A request between two people.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub id: usize,
    /// One of `KINDS`.
    pub kind: String,
    pub giver: usize,
    pub taker: usize,
    /// What it is about: a person (0), a town (1), a beast (2), a ruin (3), a thing (4), a realm (5).
    pub target: usize,
    pub tkind: u8,
    /// A town that matters to it (where the beast lairs, the town to feed), or NONE.
    pub place: usize,
    /// Gold to lend or give, or a building's index.
    pub amount: f64,
    pub reward: f64,
    pub offered: i64,
    pub taken: i64,
    pub due: i64,
    /// `STATES`.
    pub state: u8,
    /// What the world stood at when it was taken (a famine's depth, a renown), to know when it has moved.
    pub base: f64,
    pub note: String,
    /// The request this one came from, or NONE.
    pub chain: usize,
}

pub const STATES: [&str; 7] = ["offered", "taken", "done: to be told", "fulfilled", "failed", "void", "declined"];

/// The kinds of request: (id, the motivation it answers, what is asked, in words, years it may take).
pub const KINDS: [(&str, &str, &str, i64); 29] = [
    ("slay", "protection", "slay {target}, which troubles {place}", 3),
    ("delve", "knowledge", "go down into {target} and clear it", 4),
    ("fetch", "equipment", "bring {target} into {giver}'s hands", 4),
    ("relieve", "comfort", "feed the hungry of {target}", 2),
    ("cure", "serenity", "lift the sickness from {target}", 2),
    ("avenge", "conquest", "avenge {giver}'s dead on {target}", 5),
    ("slander", "reputation", "blacken the name of {target}", 3),
    ("message", "serenity", "carry {giver}'s words to {target}", 3),
    ("woo", "serenity", "speak to {target} for {giver}'s heart", 3),
    ("petition", "reputation", "speak for {giver} to {target}", 3),
    ("teach", "ability", "teach {target}, {giver}'s child", 3),
    ("build", "comfort", "pay for {item} in {target}", 3),
    ("ward", "protection", "set a ward or a wall on {target}", 2),
    ("scout", "knowledge", "find out who plots in {target}", 3),
    ("war", "conquest", "fight in the war against {target}", 2),
    ("bounty", "protection", "bring {target} to justice", 4),
    ("lend", "wealth", "lend {giver} {amount} gold", 1),
    ("deliver", "wealth", "carry {amount} gold of {giver}'s to {target} in {place}", 3),
    ("reconcile", "serenity", "make peace between {giver} and {target}", 3),
    ("collect", "wealth", "get back the {amount} gold {target} owes {giver}", 2),
    ("heal", "serenity", "heal {target}, who is dear to {giver}", 1),
    ("protect", "protection", "stand between {giver} and {target}", 2),
    ("learn", "ability", "teach {giver} something of your own skill", 3),
    ("seek", "knowledge", "find out {seek}", 3),
    ("news", "serenity", "bring {giver} word of {target} in {place}", 3),
    ("offering", "faith", "make an offering of {amount} gold at {place}", 3),
    ("vouch", "reputation", "speak for {giver} before {target}", 2),
    ("mourn", "serenity", "make a song or a work for {target}, {giver}'s dead", 4),
    ("dowry", "wealth", "give {amount} gold toward {kin}'s wedding", 2),
];

fn fnv(s: &str) -> u64 { s.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
fn mix(a: u64, b: u64) -> u64 {
    let mut z = a ^ b.wrapping_add(0x9e3779b97f4a7c15).wrapping_add(a << 6).wrapping_add(a >> 2);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

/// The least urgency a trouble must have to be raised with anyone: a lesser one (a loan, a letter carried, a dowry)
/// is asked only of friends, kin and those the speaker is warm to (`RAISED_TO_FRIENDS`), and kept from everyone else.
pub const RAISED_AT: f64 = 1.5;
pub const RAISED_TO_FRIENDS: f64 = 1.0;

/// A need of a person, which a request could answer.
#[derive(Clone, Debug)]
pub struct Need { pub kind: &'static str, pub target: usize, pub tkind: u8, pub place: usize, pub amount: f64, pub urgency: f64 }

/// What a request's acts could change, taken before an act (`requests_after_act`).
#[derive(Default)]
pub struct Before { renown: Vec<(usize, f64)>, bld: Vec<(usize, [u8; 8])>, marks: usize }

fn kind_years(k: &str) -> i64 { KINDS.iter().find(|x| x.0 == k).map(|x| x.3).unwrap_or(3) }

impl State {
    /// What person `o` needs, most pressing first.
    pub fn needs_of(&self, o: usize) -> Vec<Need> {
        let y = self.year;
        let oc = &self.chars[o];
        let mut out: Vec<Need> = vec![];
        let home = oc.home;
        let ht = (home != NONE && home < self.towns.len() && self.towns[home].alive).then_some(home);
        let pos = self.place_of(o);
        let k = oc.realm;
        let realm_ok = k < self.realms.len() && self.active(k);
        let rich = |st: &State| st.realm_ruled_by(o).is_some() || !oc.lordships.is_empty() || st.realms.iter().any(|r| r.council.contains(&o)) || oc.gold > 60.0;
        if let Some(p) = pos {
            if let Some(&m) = self.beasts.iter().filter(|&&m| { let mo = &self.monsters[m]; mo.alive && !mo.sea && mo.kind != "calamity" && crate::monsters::mdist(mo.pos, p) <= 30.0 })
                .min_by(|&&a, &&b| crate::monsters::mdist(self.monsters[a].pos, p).total_cmp(&crate::monsters::mdist(self.monsters[b].pos, p))) {
                let raided = ht.is_some_and(|t| self.towns[t].raided_by == m && y - self.towns[t].raided_year <= 3);
                // a beast troubles most those it raided, those it lairs close to, and those whose living is in the wild
                let d = crate::monsters::mdist(self.monsters[m].pos, p);
                let wild = oc.trade.is_some_and(|t| matches!(t, "farmer" | "shepherd" | "drover" | "hunter" | "woodcutter" | "miner" | "tanner"));
                let size = if self.monsters[m].power > 2000.0 { 1.3 } else if self.monsters[m].power > 300.0 { 1.0 } else { 0.7 };
                let u = (0.8 + if raided { 2.0 } else { 0.0 } + if d <= 12.0 { 1.0 } else { 0.0 } + if wild { 1.0 } else { 0.0 }
                    + if ["hero", "soldier", "lord", "ruler"].contains(&station(self, o)) { 0.5 } else { 0.0 }) * size;
                out.push(Need { kind: "slay", target: m, tkind: 2, place: ht.unwrap_or(NONE), amount: self.monsters[m].power, urgency: u });
            }
            if ["hero", "scholar", "mage", "lord", "ruler", "merchant"].contains(&station(self, o)) {
                let mut best: Option<(f64, usize)> = None;
                self.ruins_near(p, 35.0, |r| { let ru = &self.ruins[r]; if ru.conquered.is_none() { let d = crate::monsters::mdist(ru.pos, p); if best.is_none_or(|b| d < b.0) { best = Some((d, r)); } } });
                if let Some((_, r)) = best { out.push(Need { kind: "delve", target: r, tkind: 3, place: NONE, amount: 0.0, urgency: 1.0 }); }
            }
        }
        // an heirloom they once bore, now in another's hands
        if let Some(it) = self.items.ids().find(|&i| self.items[i].rarity >= 3 && self.items[i].bearers.contains(&o) && !oc.items.contains(&i)
            && matches!(self.where_is(i), crate::acts::Place::Person(b) if b != o)) {
            out.push(Need { kind: "fetch", target: it, tkind: 4, place: NONE, amount: 0.0, urgency: 2.5 });
        }
        if let Some(t) = ht {
            let s = &self.towns[t];
            let tr = oc.trade.unwrap_or("");
            if s.famine > 0.0 {
                let u = 2.6 + if matches!(tr, "baker" | "miller" | "farmer" | "beggar" | "refugee") || oc.gold < 5.0 { 0.6 } else { 0.0 };
                out.push(Need { kind: "relieve", target: t, tkind: 1, place: t, amount: (s.pop / 40.0).clamp(10.0, 400.0), urgency: u });
            }
            if s.sick_now > 0.0 {
                let u = 2.0 + if matches!(tr, "herbalist" | "midwife" | "gravedigger" | "acolyte") || station(self, o) == "priest" { 1.0 } else { 0.0 };
                out.push(Need { kind: "cure", target: t, tkind: 1, place: t, amount: 0.0, urgency: u });
            }
            if y - s.raided_year <= 3 && s.raided_year > 0 { out.push(Need { kind: "ward", target: t, tkind: 1, place: t, amount: 0.0, urgency: 2.0 }); }
            if let Some(p) = self.living.iter().copied().find(|&p| p != o && self.chars.has(p) && self.chars[p].alive && self.chars[p].home == t && self.chars[p].bounty >= 30.0) {
                out.push(Need { kind: "bounty", target: p, tkind: 0, place: t, amount: self.chars[p].bounty, urgency: 1.5 });
            }
            if (s.lord == o || self.realm_ruled_by(o) == Some(s.realm)) && s.bld[crate::stewardship::B_SCHOOL] == 0 {
                out.push(Need { kind: "build", target: t, tkind: 1, place: t, amount: crate::stewardship::B_SCHOOL as f64, urgency: 0.6 });
            } else if (s.lord == o || self.realm_ruled_by(o) == Some(s.realm)) && s.bld[0] < 2 {
                out.push(Need { kind: "build", target: t, tkind: 1, place: t, amount: 0.0, urgency: 0.6 });
            }
        }
        if let Some(v) = oc.vendettas.iter().find(|v| v.0 != NONE && self.chars.has(v.0) && self.chars[v.0].alive) {
            out.push(Need { kind: "avenge", target: v.0, tkind: 0, place: NONE, amount: 0.0, urgency: 3.0 });
        }
        if oc.has_trait("vengeful") || oc.has_trait("cruel") || oc.has_trait("ambitious") {
            if let Some(r) = oc.relations.iter().find(|r| !r.1 && self.chars.has(r.0) && self.chars[r.0].alive) {
                out.push(Need { kind: "slander", target: r.0, tkind: 0, place: NONE, amount: 0.0, urgency: 1.2 });
            }
        }
        if let Some(l) = oc.loves.iter().find(|l| self.chars.has(l.0) && self.chars[l.0].alive && matches!(l.1, "lover" | "soulmate" | "spouse" | "child" | "parent")
            && self.chars[l.0].home != oc.home) {
            out.push(Need { kind: "message", target: l.0, tkind: 0, place: self.chars[l.0].home, amount: 0.0, urgency: 0.8 });
        }
        if let Some(l) = oc.loves.iter().find(|l| self.chars.has(l.0) && self.chars[l.0].alive && l.1 == "lover" && !self.chars[l.0].loves.iter().any(|m| m.0 == o)) {
            out.push(Need { kind: "woo", target: l.0, tkind: 0, place: self.chars[l.0].home, amount: 0.0, urgency: 1.5 });
        }
        if realm_ok && oc.ambition == "power" && oc.ambition_met.is_none() && !self.realms[k].council.contains(&o) {
            let r = self.realms[k].ruler;
            if r != NONE && r != o && self.chars.has(r) && self.chars[r].alive { out.push(Need { kind: "petition", target: r, tkind: 0, place: NONE, amount: 0.0, urgency: 1.0 }); }
        }
        if let Some(&kid) = oc.children.iter().find(|&&kid| self.chars.has(kid) && self.chars[kid].alive && !self.chars[kid].adult(y) && self.chars[kid].age(y) as f64 >= ADULT_OF(self.chars[kid].people) * 0.5) {
            out.push(Need { kind: "teach", target: kid, tkind: 0, place: NONE, amount: 0.0, urgency: 0.7 });
        }
        if realm_ok {
            let spy_or_ruler = self.realms[k].ruler == o || self.realms[k].council[2] == o;
            if spy_or_ruler { out.push(Need { kind: "scout", target: k, tkind: 5, place: NONE, amount: 0.0, urgency: 1.0 }); }
            if let Some(j) = (0..self.realms.len()).find(|&j| self.war[k][j]) {
                if ["ruler", "council", "lord", "soldier"].contains(&station(self, o)) || oc.trade == Some("veteran") {
                    let losing = self.wars.iter().any(|w| (w.attacker == k && w.score < -25.0) || (w.defender == k && w.score > 25.0));
                    out.push(Need { kind: "war", target: j, tkind: 5, place: NONE, amount: 0.0, urgency: 1.5 + if losing { 1.0 } else { 0.0 } });
                }
            }
        }
        if oc.gold < 5.0 && !rich(self) {
            let u = 1.0 + if oc.trade.is_some_and(|t| matches!(t, "beggar" | "refugee")) { 0.8 } else { 0.0 };
            out.push(Need { kind: "lend", target: o, tkind: 0, place: NONE, amount: 20.0 + ((o as u64 ^ (y as u64).wrapping_mul(2654435761)) % 40) as f64, urgency: u });
        }
        self.more_needs(o, &mut out);
        // no two people weigh their troubles alike: a little of each person's own in every weighing
        for n in out.iter_mut() { n.urgency += (mix(o as u64, fnv(n.kind) ^ (y as u64 / 5)) % 50) as f64 / 100.0; }
        out.sort_by(|a, b| b.urgency.total_cmp(&a.urgency));
        out
    }

    /// The troubles of the heart and the household, of coin and conscience: carrying coin or word to someone dear
    /// far off, making peace with a rival, a debt unpaid, sickness in the family, a bully, a wish to learn, a question
    /// unanswered, an offering owed, a name to clear, a song for the dead, a child's wedding.
    fn more_needs(&self, o: usize, out: &mut Vec<Need>) {
        let y = self.year;
        let oc = &self.chars[o];
        let home = oc.home;
        let alive = |p: usize| p != NONE && self.chars.has(p) && self.chars[p].alive;
        let tr = oc.trade.unwrap_or("");
        let st = station(self, o);
        let h = mix(o as u64, y as u64 / 3);
        // someone dear in another town: coin to carry to them, or word to bring of them
        let dear: Vec<usize> = [oc.spouse, oc.father, oc.mother].into_iter().chain(oc.children.iter().copied()).chain(oc.relations.iter().filter(|r| r.1).map(|r| r.0))
            .chain(oc.loves.iter().filter(|l| matches!(l.1, "lover" | "soulmate")).map(|l| l.0))
            .filter(|&p| alive(p) && self.chars[p].home != home && self.chars[p].home != NONE && self.chars[p].home < self.towns.len()).collect();
        if let Some(&p) = dear.get((h % dear.len().max(1) as u64) as usize) {
            let t = self.chars[p].home;
            let s = &self.towns[t];
            let troubled = s.famine > 0.0 || s.sick_now > 0.0 || (s.raided_year > 0 && y - s.raided_year <= 3);
            out.push(Need { kind: "news", target: p, tkind: 0, place: t, amount: 0.0, urgency: 1.0 + if troubled { 1.2 } else { 0.0 } });
            let trader = oc.profession == Some("merchant") || matches!(tr, "innkeeper" | "brewer" | "baker" | "miller" | "peddler" | "drover" | "butcher");
            if oc.gold >= 20.0 || (trader && oc.gold >= 10.0) {
                out.push(Need { kind: "deliver", target: p, tkind: 0, place: t, amount: (oc.gold * 0.25).clamp(10.0, 80.0).round(), urgency: 0.9 + if troubled { 0.8 } else { 0.0 } });
            }
        }
        // a rival, for one of a gentler temper: peace wanted
        let gentle = ["kind", "forgiving", "humble", "compassionate", "calm", "content"].iter().any(|t| oc.has_trait(t))
            && !["vengeful", "cruel", "wrathful"].iter().any(|t| oc.has_trait(t));
        let rival = oc.relations.iter().find(|r| !r.1 && alive(r.0)).map(|r| r.0);
        if let (true, Some(r)) = (gentle, rival) { out.push(Need { kind: "reconcile", target: r, tkind: 0, place: self.chars[r].home, amount: 0.0, urgency: 1.3 }); }
        // a bully, for one who cannot stand up to them
        let meek = ["craven", "shy", "humble", "compassionate", "content"].iter().any(|t| oc.has_trait(t));
        if meek {
            let menace = rival.filter(|&r| self.chars[r].has_trait("wrathful") || self.chars[r].has_trait("cruel") || self.chars[r].bounty >= 20.0)
                .or_else(|| self.living.iter().copied().find(|&p| p != o && alive(p) && self.chars[p].home == home && home != NONE && self.chars[p].bounty >= 30.0));
            if let Some(m) = menace { out.push(Need { kind: "protect", target: m, tkind: 0, place: home, amount: 0.0, urgency: 1.6 }); }
        }
        // a debt owed them, by someone of their town who can pay and whom they do not love
        if oc.gold >= 15.0 || oc.profession == Some("merchant") || matches!(tr, "innkeeper" | "smith" | "miller" | "brewer" | "chandler" | "peddler") {
            let debtor = self.living.iter().copied().filter(|&p| p != o && alive(p) && self.chars[p].home == home && home != NONE && self.chars[p].gold >= 10.0 && self.opinion(o, p) < 10.0
                && self.chars[p].adult(y) && !self.hands.contains_key(&p)).min_by_key(|&p| mix(p as u64, h) % 997);
            if let Some(d) = debtor {
                let amount = (10.0 + (mix(h, d as u64) % 40) as f64).min(self.chars[d].gold).round();
                out.push(Need { kind: "collect", target: d, tkind: 0, place: home, amount, urgency: 1.2 });
            }
        }
        // sickness or a wound in the household
        let kin: Vec<usize> = [oc.spouse, oc.father, oc.mother].into_iter().chain(oc.children.iter().copied()).filter(|&p| alive(p)).collect();
        if let Some(&p) = kin.iter().find(|&&p| self.chars[p].hp < 60.0 || self.chars[p].health < 3.0) {
            let u = if self.chars[p].hp < 30.0 { 3.0 } else { 2.5 };
            out.push(Need { kind: "heal", target: p, tkind: 0, place: self.chars[p].home, amount: 25.0, urgency: u });
        }
        // a wish to learn, in the young and the striving
        let young = (oc.age(y) as f64) < crate::tables::LIFESPAN[oc.people.min(3)] * 0.3;
        if young && (oc.has_trait("ambitious") || oc.has_trait("diligent") || matches!(oc.ambition, "knowledge" | "glory")) {
            out.push(Need { kind: "learn", target: o, tkind: 0, place: NONE, amount: 0.0, urgency: 0.9 });
        }
        // a question that gnaws at the learned and the curious: where a great beast lairs, what lies below, who bears a relic
        let curious = matches!(st, "scholar" | "mage" | "merchant" | "hero") || matches!(tr, "minstrel" | "scribe" | "hunter" | "peddler" | "schoolmaster") || oc.ambition == "knowledge";
        if curious {
            if let Some(p) = self.place_of(o) {
                let pick = h % 3;
                let beast = self.beasts.iter().copied().filter(|&m| self.monsters[m].alive && !self.monsters[m].sea && self.monsters[m].power > 300.0 && crate::monsters::mdist(self.monsters[m].pos, p) <= 80.0).min_by_key(|&m| mix(m as u64, h) % 997);
                let mut ruin = None;
                self.ruins_near(p, 80.0, |r| if self.ruins[r].conquered.is_none() && self.ruins[r].floors >= 3 && ruin.is_none() { ruin = Some(r); });
                let relic = self.items.ids().filter(|&i| self.items[i].rarity >= 5).min_by_key(|&i| mix(i as u64, h) % 997);
                let found = match pick { 0 => beast.map(|m| (m, 2u8)).or(ruin.map(|r| (r, 3))), 1 => ruin.map(|r| (r, 3u8)).or(relic.map(|i| (i, 4))), _ => relic.map(|i| (i, 4u8)).or(beast.map(|m| (m, 2))) };
                if let Some((t, k)) = found { out.push(Need { kind: "seek", target: t, tkind: k, place: NONE, amount: 0.0, urgency: 1.1 }); }
            }
        }
        // an offering owed, by the devout and the bereaved
        let bereaved = oc.children.iter().chain([oc.spouse].iter()).any(|&p| p != NONE && self.chars.has(p) && !self.chars[p].alive && self.chars[p].died.is_some_and(|d| y - d <= 6));
        if matches!(tr, "acolyte" | "pilgrim") || st == "priest" || oc.has_trait("zealous") || bereaved {
            let k = oc.realm;
            let cap = if k < self.realms.len() { self.capital_of(k) } else { NONE };
            let place = if cap != NONE && cap != home { cap } else { self.towns.iter().filter(|t| t.alive && t.id != home && t.realm == k).map(|t| t.id).min_by_key(|&t| mix(t as u64, h) % 97).unwrap_or(NONE) };
            if place != NONE { out.push(Need { kind: "offering", target: place, tkind: 1, place, amount: (10.0 + (h % 31) as f64).round(), urgency: 0.9 + if bereaved { 0.8 } else { 0.0 } }); }
        }
        // a name to clear: a bounty or a disgrace, spoken for before their lord
        if (oc.bounty > 0.0 && oc.bounty < 60.0) || oc.disgraced_until > y {
            let k = oc.realm;
            let lord = if k < self.realms.len() && alive(self.realms[k].ruler) && self.realms[k].ruler != o { self.realms[k].ruler }
                else if home != NONE && home < self.towns.len() && alive(self.towns[home].lord) && self.towns[home].lord != o { self.towns[home].lord } else { NONE };
            if lord != NONE { out.push(Need { kind: "vouch", target: lord, tkind: 0, place: self.chars[lord].home, amount: 0.0, urgency: 2.0 }); }
        }
        // a song for the dead
        let dead = [oc.spouse, oc.father, oc.mother].into_iter().chain(oc.children.iter().copied())
            .filter(|&p| p != NONE && self.chars.has(p) && !self.chars[p].alive && self.chars[p].died.is_some_and(|d| y - d <= 6)).max_by_key(|&p| self.chars[p].died.unwrap_or(0));
        if let Some(d) = dead { out.push(Need { kind: "mourn", target: d, tkind: 0, place: NONE, amount: 0.0, urgency: 1.0 + if oc.grief > 30.0 { 0.5 } else { 0.0 } }); }
        // a child of age to wed, and not the coin for it
        if oc.gold < 40.0 {
            if let Some(&kid) = oc.children.iter().find(|&&k| alive(k) && self.chars[k].adult(y) && self.chars[k].spouse == NONE) {
                out.push(Need { kind: "dowry", target: kid, tkind: 0, place: NONE, amount: (15.0 + (h % 26) as f64).round(), urgency: 0.8 });
            }
        }
    }

    /// The trouble `o` would raise with `c` now, if any: the most pressing not already between them, not about `c`
    /// themself, pressing enough for how close they are (`RAISED_AT`, `RAISED_TO_FRIENDS`); and kept from a stranger by
    /// the proud and the wary when it is a lesser one, unless they have asked whether `c` would hear it (`telling`).
    pub fn raisable_need(&self, o: usize, c: usize, telling: bool) -> Option<Need> {
        let open: Vec<(usize, u8)> = self.requests.iter().filter(|r| r.giver == o && r.state <= 2).map(|r| (r.target, r.tkind)).collect();
        let oc = &self.chars[o];
        let close = oc.spouse == c || [oc.father, oc.mother].contains(&c) || oc.children.contains(&c) || oc.relations.iter().any(|r| r.0 == c && r.1)
            || oc.loves.iter().any(|l| l.0 == c) || self.opinion(o, c) >= 20.0;
        let least = if close { RAISED_TO_FRIENDS } else { RAISED_AT };
        let need = self.needs_of(o).into_iter().find(|n| !open.contains(&(n.target, n.tkind)) && n.urgency >= least && !(n.tkind == 0 && n.target == c && n.kind != "learn"))?;
        let reticent = ["arrogant", "shy", "paranoid", "stubborn"].iter().any(|t| oc.has_trait(t));
        let telling = telling || self.sitting_with(c, o).is_some_and(|s| s.asked.contains(&"help"));
        if !close && reticent && need.urgency < 2.5 && !telling { return None; }
        Some(need)
    }

    /// The slots a need's lines are said with (`narr.trouble.*`), as if it were offered.
    pub(crate) fn need_slots(&self, o: usize, n: &Need, x: &mut Ctx) {
        let r = Request { id: 0, kind: n.kind.to_string(), giver: o, taker: NONE, target: n.target, tkind: n.tkind, place: n.place, amount: n.amount,
                          reward: 0.0, offered: self.year, taken: 0, due: 0, state: 0, base: 0.0, note: String::new(), chain: NONE };
        self.request_slots(&r, x);
    }

    /// The requests between `o` (as asker) and `c` (as the one asked), newest first.
    pub fn requests_between(&self, o: usize, c: usize) -> Vec<&Request> {
        self.requests.iter().rev().filter(|r| r.giver == o && r.taker == c).collect()
    }

    fn reward_for(&self, giver: usize, n: &Need) -> f64 {
        let base = match n.kind {
            "slay" => (n.amount / 15.0).clamp(15.0, 600.0), "delve" => 40.0, "fetch" => 60.0, "relieve" => n.amount * 0.3, "cure" => 50.0,
            "avenge" => 120.0, "slander" => 25.0, "message" => 8.0, "woo" => 15.0, "petition" => 30.0, "teach" => 20.0, "build" => 25.0,
            "ward" => 60.0, "scout" => 60.0, "war" => 80.0, "bounty" => n.amount.max(20.0), "lend" => 0.0,
            "deliver" => 10.0 + n.amount * 0.15, "reconcile" => 30.0, "collect" => n.amount * 0.3, "heal" => 40.0, "protect" => 35.0, "learn" => 15.0,
            "seek" => 35.0, "news" => 10.0, "offering" => 15.0, "vouch" => 40.0, "mourn" => 20.0, "dowry" => 0.0, _ => 20.0,
        };
        let purse = self.purse_of(giver);
        if n.kind == "lend" || n.kind == "dowry" { return 0.0; }
        (base * n.urgency.max(1.0) / 2.0).min(purse.max(5.0)).round()
    }

    /// What `o` could pay: their own gold, or their realm's if they rule, hold a lordship or sit at court.
    fn purse_of(&self, o: usize) -> f64 {
        let oc = &self.chars[o];
        let k = oc.realm;
        let crown = k < self.realms.len() && (self.realm_ruled_by(o).is_some() || self.realms[k].council.contains(&o) || !oc.lordships.is_empty());
        oc.gold.max(0.0) + if crown { self.realms[k].gold.max(0.0) * 0.2 } else { 0.0 }
    }

    fn pay(&mut self, from: usize, to: usize, gold: f64) -> f64 {
        let own = self.chars[from].gold.max(0.0).min(gold);
        self.chars[from].gold -= own;
        let mut paid = own;
        let k = self.chars[from].realm;
        if paid < gold && k < self.realms.len() && (self.realm_ruled_by(from).is_some() || self.realms[k].council.contains(&from) || !self.chars[from].lordships.is_empty()) {
            let more = (gold - paid).min(self.realms[k].gold.max(0.0));
            self.realms[k].gold -= more;
            paid += more;
        }
        self.chars[to].gold += paid;
        paid
    }

    /// The slots of a request for its lines: who asks, what about, where, for what.
    pub(crate) fn request_slots(&self, r: &Request, x: &mut Ctx) {
        x.slot("giver", self.chars[r.giver].name.clone());
        let tname = match r.tkind {
            0 => self.chars.get(r.target).map(|p| p.name.clone()).unwrap_or_default(),
            1 => self.towns.get(r.target).map(|t| t.name.clone()).unwrap_or_default(),
            // a beast as it is spoken of, without its kind in brackets (`talk::beast_name`)
            2 => self.monsters.get(r.target).map(|m| crate::talk::beast_name(&m.name)).unwrap_or_default(),
            3 => self.ruins.get(r.target).map(|m| m.name.clone()).unwrap_or_default(),
            4 => self.items.get(r.target).map(|i| i.name.clone()).unwrap_or_default(),
            _ => self.realms.get(r.target).map(|k| k.name.clone()).unwrap_or_default(),
        };
        x.slot("target", tname);
        if r.place != NONE && r.place < self.towns.len() { x.slot("place", self.towns[r.place].name.clone()); }
        if r.reward > 0.0 { x.slot("reward", format!("{} gold", r.reward.round())); }
        if r.amount > 0.0 && matches!(r.kind.as_str(), "lend" | "deliver" | "collect" | "offering" | "dowry") { x.slot("amount", format!("{}", r.amount.round())); }
        match r.kind.as_str() {
            "mourn" => { if let Some(p) = self.chars.get(r.target) { x.slot("dead", p.name.clone()); } }
            "dowry" => { if let Some(p) = self.chars.get(r.target) { x.slot("kin", p.name.clone()); } }
            "seek" => match r.tkind {
                2 => { if let Some(m) = self.monsters.get(r.target) { x.slot("beast", crate::talk::beast_name(&m.name)); } }
                3 => { if let Some(ru) = self.ruins.get(r.target) { x.slot("ruin", ru.name.clone()); } }
                _ => { if let Some(i) = self.items.get(r.target) { x.slot("relic", i.name.clone()); } }
            },
            "heal" => {
                let g = &self.chars[r.giver];
                x.tag("subj", if g.spouse == r.target { "spouse" } else if g.children.contains(&r.target) { "child" } else { "parent" });
            }
            "news" | "deliver" => {
                let g = &self.chars[r.giver];
                let t = r.target;
                x.tag("subj", if g.spouse == t { "spouse" } else if g.children.contains(&t) { "child" } else if [g.father, g.mother].contains(&t) { "parent" }
                    else if g.loves.iter().any(|l| l.0 == t && matches!(l.1, "lover" | "soulmate")) { "lover" } else { "friend" });
                if let Some(t) = self.towns.get(r.place) {
                    if t.famine > 0.0 { x.tag("place", "famine"); }
                    if t.sick_now > 0.0 { x.tag("place", "plague"); }
                    if t.raided_year > 0 && self.year - t.raided_year <= 3 { x.tag("place", "raided"); }
                }
            }
            _ => {}
        }
        if r.kind == "build" { x.slot("item", crate::stewardship::BUILDINGS[(r.amount as usize).min(7)].0.to_lowercase()); }
        if r.tkind == 2 { if let Some(m) = self.monsters.get(r.target) { x.slot("beast_kind", m.kind); } }
        // a deadline as people reckon it ("this time next year"), never a bare year
        x.slot("deadline", crate::voice::deadline_words(if r.due > 0 { r.due } else { self.year + kind_years(&r.kind) }, self.year));
        x.tag("kind", &r.kind);
    }

    /// `o` raises their most pressing need with `c` and offers it as a request (talk, about their trouble).
    pub(crate) fn offer_request(&mut self, o: usize, c: usize, x: &mut Ctx) -> Option<Vec<Beat>> {
        let y = self.year;
        if self.opinion(o, c) < -20.0 { return None; }
        // a request already waiting for this listener's answer is asked again, not joined by another
        if let Some(i) = self.requests.iter().position(|r| r.giver == o && r.taker == c && r.state == 0 && y - r.offered <= 2) {
            let r = self.requests[i].clone();
            self.request_slots(&r, x);
            let g = grammar();
            let mut out = vec![];
            let _ = &g;
            if let Some(l) = self.fresh_line(c, o, &format!("say.need.{}", r.kind), x, 30, true) { out.push(Beat::says(format!("need.{}", r.kind), l)); }
            if let Some(l) = g.expand("say.quest.terms", x, 31) { out.push(Beat::says("terms", l)); }
            out.push(Beat::Note(format!("(Their request still waits for an answer: {}, for {} gold. Reply accept, decline or haggle.)", words_for(self, i), r.reward.round())));
            return Some(out);
        }
        let need = self.raisable_need(o, c, false)?;
        let reward = self.reward_for(o, &need);
        let id = self.requests.len();
        let r = Request { id, kind: need.kind.to_string(), giver: o, taker: c, target: need.target, tkind: need.tkind, place: need.place, amount: need.amount,
                          reward, offered: y, taken: 0, due: 0, state: 0, base: 0.0, note: String::new(), chain: NONE };
        self.request_slots(&r, x);
        self.requests.push(r);
        let g = grammar();
        let mut out = vec![];
        // a line that names what the trouble is about (the debtor, the beast, the relic), where one can be had
        if let Some(l) = self.fresh_line(c, o, &format!("say.need.{}", need.kind), x, 20, true) { out.push(Beat::says(format!("need.{}", need.kind), l)); }
        if let Some(l) = g.expand("say.quest.terms", x, 21) { out.push(Beat::says("terms", l)); }
        out.push(Beat::Note(format!("(A request: {}. Reply accept, decline or haggle.)", words_for(self, id))));
        Some(out)
    }

    /// A request between `o` and `c` settled in conversation: one done is told and rewarded, one offered is accepted,
    /// declined or haggled over, one taken is asked after. The whole exchange, when one was settled.
    pub(crate) fn settle_requests(&mut self, c: usize, o: usize, reply: Option<&str>, approach: &str, of_trouble: bool, x: &mut Ctx, out: &mut Vec<Beat>) -> bool {
        let y = self.year;
        let g = grammar();
        let on = self.chars[o].name.clone();
        let cn = self.chars[c].name.clone();
        // done: told, and paid
        if let Some(i) = self.requests.iter().position(|r| r.giver == o && r.taker == c && r.state == 2) {
            let r = self.requests[i].clone();
            self.request_slots(&r, x);
            let paid = if r.reward > 0.0 { self.pay(o, c, r.reward) } else { 0.0 };
            if paid > 0.0 { x.slot("reward", format!("{} gold", paid.round())); }
            self.requests[i].state = 3;
            self.requests[i].note = format!("fulfilled in {y}; {} gold paid", paid.round());
            self.remember(o, c, "did me a great service", 40.0, 0.2);
            self.chars[c].renown += 5.0 + paid / 10.0;
            for f in self.chars[o].relations.iter().filter(|r| r.1).map(|r| r.0).take(4).collect::<Vec<_>>() {
                if self.chars.has(f) && self.chars[f].alive { self.remember(f, c, "helped my friend", 10.0, 0.5); }
            }
            if let Some(l) = g.expand(&format!("say.quest.done.{}", r.kind), x, 22).or_else(|| g.expand("say.quest.done", x, 22)) { out.push(Beat::says(format!("quest.done.{}", r.kind), l)); }
            if paid > 0.0 { if let Some(l) = g.expand("say.quest.reward", x, 23) { out.push(Beat::says("quest.reward", l)); } }
            if r.kind == "lend" { self.remember(o, c, "lent me gold in need", 30.0, 0.2); }
            // a chain: a friend of theirs with a trouble of their own hears of it
            let friends: Vec<usize> = self.chars[o].relations.iter().filter(|r| r.1).map(|r| r.0).chain(std::iter::once(self.towns.get(self.chars[o].home).map(|t| t.lord).unwrap_or(NONE)))
                .filter(|&f| f != NONE && f != c && self.chars.has(f) && self.chars[f].alive).collect();
            if let Some(&f) = friends.iter().find(|&&f| !self.needs_of(f).is_empty()) {
                let fname = self.chars[f].name.clone();
                self.hook(c, f, format!("{on} spoke of {cn}'s deed to {fname}, who has a trouble of their own"));
                out.push(Beat::Note(format!("({on} will speak of it to {fname}, who has a trouble of their own: talk to them.)")));
            }
            self.life(o, "lives", format!("{cn} did what they asked: {}.", words_for(self, i)));
            return true;
        }
        let offered = self.requests.iter().position(|r| r.giver == o && r.taker == c && r.state == 0 && y - r.offered <= 2);
        match (reply, offered) {
            (Some("accept"), Some(i)) => {
                let span = kind_years(&self.requests[i].kind);
                let base = self.request_base(i);
                let r = &mut self.requests[i];
                r.state = 1; r.taken = y; r.due = y + span; r.base = base; r.note.clear();
                let r = r.clone();
                if r.kind == "deliver" {
                    let handed = self.pay(o, c, r.amount);
                    self.requests[i].amount = handed.round();
                    self.requests[i].note = format!("{} gold carried in trust", handed.round());
                }
                self.request_slots(&r, x);
                if let Some(l) = g.expand("say.quest.accept", x, 24) { out.push(Beat::says("quest.accept", l)); }
                out.push(Beat::Note(format!("(Taken: {}, by year {}.)", words_for(self, i), r.due)));
                self.life(c, "lives", format!("Promises {on} to {}.", words_for(self, i)));
                true
            }
            (Some("decline"), Some(i)) => {
                self.requests[i].state = 6;
                let r = self.requests[i].clone();
                self.request_slots(&r, x);
                self.remember(o, c, "would not help me", -4.0, 1.0);
                if let Some(l) = g.expand("say.quest.decline", x, 25) { out.push(Beat::says("quest.decline", l)); }
                true
            }
            (Some("haggle"), Some(i)) if self.requests[i].note == "haggled" => {
                out.push(Beat::Note(format!("({on} will not haggle twice: the terms stand at {} gold. Reply accept or decline.)", self.requests[i].reward.round())));
                true
            }
            (Some("haggle"), Some(i)) => {
                self.requests[i].note = "haggled".into();
                let win = self.speech_roll_pub(c, o, "persuade");
                let r0 = self.requests[i].clone();
                self.request_slots(&r0, x);
                if win {
                    let more = (r0.reward * 1.4).max(r0.reward + 10.0).min(self.purse_of(o).max(r0.reward)).round();
                    self.requests[i].reward = more;
                    x.slot("reward", format!("{more} gold"));
                    if let Some(l) = g.expand("say.quest.haggle.win", x, 26) { out.push(Beat::says("quest.haggle.win", l)); }
                } else {
                    self.remember(o, c, "haggled over my trouble", -5.0, 1.0);
                    if let Some(l) = g.expand("say.quest.haggle.lose", x, 27) { out.push(Beat::says("quest.haggle.lose", l)); }
                }
                out.push(Beat::Note(format!("(The terms stand at {} gold. Reply accept or decline.)", self.requests[i].reward.round())));
                true
            }
            (Some(_), Some(_)) => false,
            (Some(_), None) => { out.push(Beat::Note(format!("({on} has asked nothing of {cn} to answer.)"))); true }
            (None, _) => {
                // asked after: a request taken and not yet done
                let Some(a) = self.requests.iter().position(|r| r.giver == o && r.taker == c && r.state == 1) else { return false };
                if approach != "ask" || !of_trouble { return false; }
                let r = self.requests[a].clone();
                self.request_slots(&r, x);
                if let Some(l) = g.expand("say.quest.progress", x, 28) { out.push(Beat::says("quest.progress", l)); }
                out.push(Beat::Note(format!("(Still to do: {}, by year {}.)", words_for(self, a), r.due)));
                true
            }
        }
    }

    pub(crate) fn speech_roll_pub(&mut self, c: usize, o: usize, approach: &str) -> bool {
        let y = self.year;
        let check = crate::talk::APPROACHES.iter().find(|x| x.0 == approach).map(|x| x.1).unwrap_or("Diplomacy");
        let checks = crate::dialogue::speech_checks_for(&self.chars[c], &self.chars[o], y);
        let (mine, theirs) = checks.iter().find(|k| k.name == check).map(|k| (k.your_score, k.difficulty)).unwrap_or((10.0, 10.0));
        let p = 1.0 / (1.0 + (-(mine - theirs) / 2.5).exp());
        self.rng.random() < p.clamp(0.05, 0.95)
    }

    /// Where the world stands, for a request just taken: how deep a famine is, how renowned a rival.
    fn request_base(&self, i: usize) -> f64 {
        let r = &self.requests[i];
        match r.kind.as_str() {
            "relieve" => self.towns.get(r.target).map(|t| t.famine).unwrap_or(0.0),
            "slander" => self.chars.get(r.target).map(|p| p.renown).unwrap_or(0.0),
            _ => 0.0,
        }
    }

    // ---------------------------------------------------------------- the world settles them

    /// What an act about to be done could change for a request (`acts::act` takes it before, and passes it after).
    pub(crate) fn requests_before(&self, c: usize, act: &str, a: &Map<String, Value>) -> Before {
        let mut b = Before::default();
        if !self.requests.iter().any(|r| r.taker == c && r.state == 1) { return b; }
        if act == "slander" {
            if let Some(o) = a.get("whom").and_then(|v| match v { Value::Number(n) => n.as_u64().map(|x| x as usize), Value::String(s) => self.person_named(c, s), _ => None }) {
                if self.chars.has(o) { b.renown.push((o, self.chars[o].renown)); }
            }
        }
        if act == "build" { for r in self.requests.iter().filter(|r| r.taker == c && r.state == 1 && r.kind == "build") { if r.target < self.towns.len() { b.bld.push((r.target, self.towns[r.target].bld)); } } }
        if act == "cast" { b.marks = self.spell_marks.len(); }
        b
    }

    /// After a played person's act: the requests it may have fulfilled.
    pub(crate) fn requests_after_act(&mut self, c: usize, act: &str, a: &Map<String, Value>, before: &Before) {
        if !self.requests.iter().any(|r| r.taker == c && r.state == 1) { return; }
        let who = |st: &State, k: &str| a.get(k).and_then(|v| match v { Value::Number(n) => n.as_u64().map(|x| x as usize), Value::String(s) => st.person_named(c, s), _ => None });
        let town = |st: &State, k: &str| a.get(k).and_then(|v| match v { Value::Number(n) => n.as_u64().map(|x| x as usize), Value::String(s) => st.town_named(c, s), _ => None });
        let ids: Vec<usize> = self.requests.iter().filter(|r| r.taker == c && r.state == 1).map(|r| r.id).collect();
        // a gift's gold goes to one request after another, as far as it reaches; a working's target is "on", or the
        // argument its kind names
        let mut gift = a.get("gold").and_then(|v| v.as_f64()).unwrap_or(0.0);
        let on_whom = who(self, "on").or_else(|| who(self, "whom"));
        let on_town = town(self, "on").or_else(|| town(self, "town"));
        for i in ids {
            let r = self.requests[i].clone();
            let mut covers = |need: f64| if gift >= need { gift -= need; true } else { false };
            let done = match (r.kind.as_str(), act) {
                ("lend", "gift") => who(self, "whom") == Some(r.giver) && covers(r.amount),
                ("deliver", "gift") => who(self, "whom") == Some(r.target) && covers(r.amount * 0.95),
                ("dowry", "gift") => who(self, "whom") == Some(r.giver) && covers(r.amount),
                ("heal", "gift") => who(self, "whom") == Some(r.giver) && covers(r.amount),
                ("heal", "cast") => {
                    let spell = a.get("spell").and_then(|v| v.as_str()).and_then(crate::spells::spell_named);
                    matches!(spell.map(|s| s.effect), Some("mend" | "restore" | "regenerate" | "cure_poison")) && on_whom == Some(r.target)
                }
                ("learn", "teach") => who(self, "whom") == Some(r.giver),
                ("offering", "donate") => town(self, "town").unwrap_or(self.chars[c].home) == r.target && a.get("gold").and_then(|v| v.as_f64()).unwrap_or(0.0) >= r.amount,
                ("protect", "duel") => who(self, "whom") == Some(r.target)
                    && self.chars.get(r.target).is_some_and(|t| !t.alive || t.memories.iter().any(|m| m.0 == c && m.1 == "bested me" && m.4 == self.year)),
                ("fetch", "give") => who(self, "whom") == Some(r.giver),
                ("relieve", "donate") => town(self, "town").unwrap_or(self.chars[c].home) == r.target && a.get("gold").and_then(|v| v.as_f64()).unwrap_or(0.0) >= r.amount * 0.5,
                ("teach", "teach") => who(self, "whom") == Some(r.target),
                ("slander", "slander") => before.renown.iter().any(|&(p, was)| p == r.target && self.chars[p].renown < was),
                ("build", "build") => before.bld.iter().any(|&(t, was)| t == r.target && self.towns[t].bld.iter().sum::<u8>() > was.iter().sum::<u8>()),
                (k, "cast") if self.spell_marks.len() > before.marks || matches!(k, "relieve" | "cure") => {
                    let spell = a.get("spell").and_then(|v| v.as_str()).and_then(crate::spells::spell_named);
                    let on_town = on_town == Some(r.target);
                    match (k, spell.map(|s| s.effect)) {
                        ("ward", Some("ward" | "wall" | "veil_town" | "sanctuary" | "create_fortress")) => on_town,
                        ("relieve", Some("create_food" | "rain")) => on_town,
                        ("cure", Some("cure_disease")) => on_town,
                        _ => false,
                    }
                }
                _ => false,
            };
            if done { self.request_done(i, "by their own hand"); }
        }
        self.check_requests(Some(c));
    }

    /// A conversation's part in requests: words carried, a heart spoken to, a ruler petitioned.
    pub(crate) fn requests_after_talk(&mut self, c: usize, o: usize, approach: &str, win: bool) {
        let ids: Vec<usize> = self.requests.iter().filter(|r| r.taker == c && r.state == 1 && r.tkind == 0 && r.target == o).map(|r| r.id).collect();
        for i in ids {
            let k = self.requests[i].kind.clone();
            let g = self.requests[i].giver;
            let done = match k.as_str() {
                "message" | "news" => true,
                "woo" | "petition" | "vouch" => win && matches!(approach, "persuade" | "inspire" | "flatter" | "reason"),
                "reconcile" => win && matches!(approach, "persuade" | "reason" | "inspire" | "comfort" | "flatter"),
                "collect" => win && matches!(approach, "intimidate" | "threaten" | "persuade" | "reason"),
                "protect" => win && matches!(approach, "intimidate" | "threaten"),
                _ => false,
            };
            if done && matches!(k.as_str(), "news" | "reconcile" | "collect" | "protect" | "vouch") {
                match k.as_str() {
                    "news" => self.remember(o, g, "sent word through another", 5.0, 0.5),
                    "reconcile" => {
                        self.remember(o, g, "made peace through another", 20.0, 0.3);
                        self.chars[g].relations.retain(|r| r.0 != o || r.1);
                        self.chars[o].relations.retain(|r| r.0 != g || r.1);
                    }
                    "collect" => {
                        let owed = self.requests[i].amount.min(self.chars[o].gold.max(0.0)).floor();
                        if owed < 1.0 {
                            self.requests[i].state = 5;
                            self.requests[i].note = format!("void in {}: {} has nothing to pay with", self.year, self.chars[o].name);
                            continue;
                        }
                        self.chars[o].gold -= owed;
                        self.chars[g].gold += owed;
                        self.requests[i].note = format!("{owed} gold collected");
                        self.remember(o, c, "dunned me for a debt", -8.0, 0.5);
                    }
                    "protect" => self.remember(o, c, "warned me off", -10.0, 0.5),
                    _ => {
                        self.chars[g].bounty = 0.0;
                        self.chars[g].disgraced_until = self.chars[g].disgraced_until.min(self.year);
                        self.remember(o, g, "was spoken for", 10.0, 0.5);
                    }
                }
                self.request_done(i, "in conversation");
                continue;
            }
            if done {
                let w = if k == "woo" { ("was spoken for well", 25.0) } else if k == "petition" { ("was spoken for at court", 20.0) } else { ("sent me word", 10.0) };
                self.remember(o, g, w.0, w.1, 0.5);
                if k == "woo" && self.opinion(o, g) > 30.0 { self.love(o, g, "lover", 45.0); }
                self.request_done(i, "in conversation");
            }
        }
        self.check_requests(Some(c));
    }

    fn request_done(&mut self, i: usize, how: &str) {
        let y = self.year;
        let r = &mut self.requests[i];
        if r.state != 1 { return; }
        r.state = 2;
        r.note = format!("done in {y} {how}; to be told to the one who asked");
        let (c, g) = (r.taker, r.giver);
        let gn = self.chars[g].name.clone();
        let line = format!("{} has done what {gn} asked: {}. Tell {gn} of it.", self.chars[c].name, words_for(self, i));
        self.hand_note(c, line);
        self.hook(c, g, format!("{gn} is waiting to hear that their request is done"));
    }

    /// Requests settled by the world: objectives reached, deadlines passed, askers and targets gone. For one taker, or
    /// all.
    pub fn check_requests(&mut self, only: Option<usize>) {
        if self.requests.is_empty() { return; }
        let y = self.year;
        for i in 0..self.requests.len() {
            let r = self.requests[i].clone();
            if only.is_some_and(|c| c != r.taker) { continue; }
            if r.state == 0 && y - r.offered > 2 { self.requests[i].state = 6; continue; }
            if r.state != 1 { continue; }
            if !self.chars[r.giver].alive { self.requests[i].state = 5; self.requests[i].note = format!("void in {y}: {} died", self.chars[r.giver].name); continue; }
            let objective = match r.kind.as_str() {
                "slay" => self.monsters.get(r.target).is_some_and(|m| !m.alive),
                "delve" => self.ruins.get(r.target).is_some_and(|ru| ru.conquered.is_some_and(|cy| cy >= r.taken)),
                "fetch" => self.chars[r.giver].items.contains(&r.target),
                "relieve" => self.towns.get(r.target).is_some_and(|t| t.famine <= 0.0 && r.base > 0.0),
                "cure" => self.towns.get(r.target).is_some_and(|t| t.sick_now <= 0.0),
                "avenge" | "bounty" => self.chars.get(r.target).is_some_and(|p| !p.alive),
                "scout" => self.hands.get(&r.taker).is_some_and(|h| h.known.iter().any(|k| k.0 == 3 && self.chars.get(k.1).is_some_and(|p| p.realm == r.target))),
                "war" => r.target < self.realms.len() && !self.war[self.chars[r.giver].realm][r.target] && y > r.taken,
                "seek" => self.hands.get(&r.taker).is_some_and(|h| h.known.iter().any(|k| k.1 == r.target && k.0 == match r.tkind { 2 => 0, 3 => 1, _ => 2 })),
                "mourn" => self.chars.get(r.target).is_some_and(|d| self.works.iter().any(|w| w.maker == r.taker && w.year >= r.taken && (w.title.contains(d.name.as_str()) || w.subject.contains(d.name.as_str())))),
                "heal" => self.chars.get(r.target).is_some_and(|p| p.alive && p.hp >= 80.0 && p.health >= 3.0),
                _ => false,
            };
            // a famine or a sickness that passed by itself was not the taker's doing: their own gold or working settles
            // it (`requests_after_act`), and a trouble gone before they came voids the request
            if objective && matches!(r.kind.as_str(), "relieve" | "cure" | "heal") {
                self.requests[i].state = 5;
                self.requests[i].note = format!("void in {y}: the {} passed before help came", match r.kind.as_str() { "relieve" => "famine", "cure" => "sickness", _ => "illness" });
                continue;
            }
            if objective {
                // a beast or an enemy slain by another still relieves the asker, but the reward is theirs to keep
                let by_other = match r.kind.as_str() { "slay" => self.monsters.get(r.target).is_some_and(|m| m.slain_by != r.taker), _ => false };
                if by_other { self.requests[i].reward = (r.reward * 0.25).round(); }
                self.request_done(i, if by_other { "(though not by their hand)" } else { "" });
                continue;
            }
            let target_gone = match r.tkind { 0 => !self.chars.get(r.target).is_some_and(|p| p.alive) && !matches!(r.kind.as_str(), "avenge" | "bounty" | "mourn"), 1 => !self.towns.get(r.target).is_some_and(|t| t.alive),
                2 => false, 3 => !self.ruins.has(r.target), 4 => !self.items.has(r.target), _ => r.target >= self.realms.len() || self.realms[r.target].extinct };
            if target_gone {
                // coin carried in trust for one now gone goes back to the one who trusted it
                if r.kind == "deliver" {
                    let back = r.amount.min(self.chars[r.taker].gold.max(0.0));
                    self.chars[r.taker].gold -= back;
                    self.chars[r.giver].gold += back;
                }
                self.requests[i].state = 5;
                self.requests[i].note = format!("void in {y}: what it was about is gone");
                continue;
            }
            if y > r.due {
                self.requests[i].state = 4;
                self.requests[i].note = format!("failed in {y}: not done by year {}", r.due);
                if r.kind == "deliver" { self.remember(r.giver, r.taker, "kept the gold I trusted them with", -35.0, 0.2); }
                else { self.remember(r.giver, r.taker, "failed what I asked of them", -20.0, 0.5); }
                let gn = self.chars[r.giver].name.clone();
                let line = format!("{} did not do what {gn} asked by year {}: {}.", self.chars[r.taker].name, r.due, words_for(self, i));
                self.hand_note(r.taker, line);
            }
        }
    }

    /// The year's settling of requests (after the works and the hands): none in a world where no one is played.
    pub fn requests_year(&mut self) {
        if self.requests.is_empty() { return; }
        // a war request is served by a year fighting in it
        let fighting: Vec<usize> = self.requests.iter().filter(|r| r.state == 1 && r.kind == "war").map(|r| r.id).collect();
        for i in fighting {
            let c = self.requests[i].taker;
            let war = crate::heroes::DEEDS.iter().position(|d| *d == "war").map(|d| d as u8);
            if self.hands.get(&c).is_some_and(|h| h.deed == war) && self.chars[c].hero { self.request_done(i, "fighting in the war"); }
        }
        self.check_requests(None);
    }

    /// A played person's requests, with their markers, for whoever plays them.
    pub fn requests_view(&self, c: usize) -> Value {
        let marker = |r: &Request| -> Value {
            if r.state == 2 {
                let g = &self.chars[r.giver];
                return json!({"go_to": self.who(r.giver), "where": self.towns.get(g.home).map(|t| t.name.clone()), "to": "tell them it is done"});
            }
            let g = &self.chars[r.giver];
            match r.kind.as_str() {
                "dowry" | "learn" => return json!({"go_to": self.who(r.giver), "where": self.towns.get(g.home).map(|t| t.name.clone()), "to": if r.kind == "learn" { "teach them" } else { "give them the gold" }}),
                "mourn" => return json!({"make": format!("a song, a carving or a book for {}", self.chars.get(r.target).map(|p| p.name.clone()).unwrap_or_default())}),
                "seek" => return json!({"learn": words_for(self, r.id), "ask": "those who would know: hunters, scholars, the court"}),
                "heal" => return json!({"go_to": self.who(r.target), "where": self.chars.get(r.target).and_then(|p| self.towns.get(p.home)).map(|t| t.name.clone()), "to": "heal them with a working, or give the one who asked the coin for a physician"}),
                _ => {}
            }
            match r.tkind {
                0 => { let p = self.chars.get(r.target); json!({"go_to": self.who(r.target), "where": p.and_then(|p| self.towns.get(p.home)).map(|t| t.name.clone())}) }
                1 => json!({"go_to": self.towns.get(r.target).map(|t| t.name.clone()), "where": self.towns.get(r.target).map(|t| self.realms[t.realm].name.clone())}),
                2 => { let m = self.monsters.get(r.target); json!({"hunt": m.map(|m| format!("{} ({})", m.name, m.kind)), "near": m.and_then(|m| self.towns.iter().filter(|t| t.alive).min_by(|a, b| crate::monsters::mdist(a.pos, m.pos).total_cmp(&crate::monsters::mdist(b.pos, m.pos)))).map(|t| t.name.clone())}) }
                3 => { let ru = self.ruins.get(r.target); json!({"delve": ru.map(|x| x.name.clone()), "near": ru.and_then(|x| self.towns.iter().filter(|t| t.alive).min_by(|a, b| crate::monsters::mdist(a.pos, x.pos).total_cmp(&crate::monsters::mdist(b.pos, x.pos)))).map(|t| t.name.clone())}) }
                4 => json!({"find": self.items.get(r.target).map(|i| i.label()), "where": self.items.has(r.target).then(|| self.place_words(self.where_is(r.target)))}),
                _ => json!({"realm": self.realms.get(r.target).map(|k| k.name.clone())}),
            }
        };
        let list = |states: &[u8]| -> Vec<Value> {
            self.requests.iter().filter(|r| r.taker == c && states.contains(&r.state)).map(|r| json!({
                "id": r.id, "kind": r.kind, "asked_by": self.who(r.giver), "what": words_for(self, r.id), "state": STATES[r.state as usize],
                "reward": r.reward, "due": if r.due > 0 { json!(r.due) } else { Value::Null }, "marker": marker(r), "note": r.note,
            })).collect()
        };
        json!({"taken": list(&[1, 2]), "offered": list(&[0]), "past": list(&[3, 4, 5]).into_iter().rev().take(10).collect::<Vec<_>>()})
    }
}

/// A request's ask, in words.
pub fn words_for(st: &State, i: usize) -> String {
    let r = &st.requests[i];
    let mut x = Ctx::default();
    st.request_slots(r, &mut x);
    let pat = KINDS.iter().find(|k| k.0 == r.kind).map(|k| k.2).unwrap_or("help");
    let seek = match r.tkind { 2 => "where {beast} lairs", 3 => "what lies in {ruin}", _ => "who bears {relic}" };
    let mut s = pat.replace("{seek}", seek);
    for (k, v) in &x.slots { s = s.replace(&format!("{{{k}}}"), v); }
    s.replace("{place}", "their town").replace("{item}", "a building").replace("{amount}", "some").replace("{kin}", "their child")
}

fn station(st: &State, o: usize) -> &'static str {
    let ch = &st.chars[o];
    if st.realm_ruled_by(o).is_some() { "ruler" } else if st.realms.iter().any(|r| r.council.contains(&o)) { "council" } else if !ch.lordships.is_empty() { "lord" }
    else if ch.hero { "hero" } else if st.school(ch).is_some() { "mage" } else if ch.attr(4, st.year) >= 16.0 { "scholar" } else if ch.profession == Some("merchant") { "merchant" }
    else if ch.level >= 8 { "soldier" } else { "commoner" }
}

#[allow(non_snake_case)]
fn ADULT_OF(p: usize) -> f64 { crate::tables::ADULT[p.min(3)] }
