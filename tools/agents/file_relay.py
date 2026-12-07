#!/usr/bin/env python3
"""A seat whose person is lived by someone working through files: each turn is written to a folder, and the answer is
read back from it.

    file_relay.py DIR             the seat's command: speaks the protocol on stdin and stdout
    file_relay.py await DIR K     for whoever lives the turns: waits for word K and prints it, or the end of the life

Turns are numbered 1, 2, 3 in the order they come, and a restarted relay carries the numbering on. For turn K it
writes `raw-K.json` (the turn as the game sent it) and `word-K.txt` (an immersive seat's dispatch, or the turn as
JSON), then waits for `decision-K.json`. A decision is either the game's own answer (`{"orders": [...], "say": ...,
"private": ..., "sleep": ...}`) or, for an immersive seat, the person's own terms as `claude_agent.py` asks for them
(`work`, `heart`, `will_on_rule`, `if_they_come_for_you`, `plot_against_your_ruler`, `declare_war_on`,
`offer_peace_to`, `journal`, `deeds`, `words`, `private_journal`, `years_to_wait`), translated by the same code.

When the person dies it writes `death.json` and `END.txt` ("Your life is over."); when the table closes it writes
`END.txt` ("No more word comes.") unless a death is already told there.
"""

import glob
import json
import os
import re
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from claude_agent import immersive_orders  # noqa: E402  (the same translation the Claude seat uses)

AWAIT_S = 3600


def put(d, name, text):
    tmp = os.path.join(d, name + ".tmp")
    with open(tmp, "w") as f:
        f.write(text)
    os.replace(tmp, os.path.join(d, name))


def answer(x):
    """The game's answer for a decision file."""
    if isinstance(x.get("orders"), list):
        return {"orders": x["orders"], "say": str(x.get("say") or "")[:600], "private": str(x.get("private") or ""), "sleep": int(x.get("sleep") or 0)}
    return {"orders": immersive_orders(x), "say": str(x.get("words") or "")[:600], "private": str(x.get("private_journal") or ""),
            "sleep": max(0, int(x.get("years_to_wait") or 0))}


def relay(d):
    os.makedirs(d, exist_ok=True)
    k = max([int(re.search(r"word-(\d+)\.txt$", f).group(1)) for f in glob.glob(os.path.join(d, "word-*.txt"))] or [0])
    # a word already written and never answered is answered by the decision written for it
    carry = k > 0 and not os.path.exists(os.path.join(d, "decision-%d.json" % k))
    for line in sys.stdin:
        try:
            msg = json.loads(line)
        except ValueError:
            continue
        t = msg.get("type")
        if t == "turn":
            if carry:
                carry = False
            else:
                k += 1
                put(d, "raw-%d.json" % k, json.dumps(msg, indent=1))
                put(d, "word-%d.txt" % k, msg.get("dispatch") or json.dumps({x: msg.get(x) for x in ("year", "you", "news", "private_journal")}, indent=1))
            path = os.path.join(d, "decision-%d.json" % k)
            while not os.path.exists(path):
                time.sleep(1)
            time.sleep(0.2)
            try:
                with open(path) as f:
                    x = json.load(f)
            except ValueError:
                x = {}
            out = answer(x)
            out.update({"type": "orders", "turn": msg.get("turn")})
            sys.stdout.write(json.dumps(out) + "\n")
            sys.stdout.flush()
        elif t == "results":
            put(d, "results-%d.json" % k, json.dumps(msg, indent=1))
        elif t == "death":
            put(d, "death.json", json.dumps(msg, indent=1))
            put(d, "END.txt", "Your life is over.\n")
        elif t == "bye":
            end = os.path.join(d, "END.txt")
            if not (os.path.exists(end) and open(end).read().startswith("Your life is over")):
                put(d, "END.txt", "No more word comes.\n")
            break


def await_word(d, k):
    word, end = os.path.join(d, "word-%d.txt" % k), os.path.join(d, "END.txt")
    for _ in range(AWAIT_S):
        if os.path.exists(word):
            sys.stdout.write(open(word).read())
            return 0
        if os.path.exists(end):
            sys.stdout.write(open(end).read())
            return 0
        time.sleep(1)
    sys.stdout.write("No word has come yet.\n")
    return 1


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "await":
        sys.exit(await_word(sys.argv[2], int(sys.argv[3])))
    if len(sys.argv) != 2:
        sys.stderr.write(__doc__)
        sys.exit(2)
    relay(sys.argv[1])
