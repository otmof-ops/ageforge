#!/usr/bin/env python3
"""A seat for the New World 1000-year run (2026-12-09): it plays by `tools/agents/claude_agent.py`'s own rules and
prompts, but asks Claude through the Claude Code CLI (`claude -p`, as `voice.py --backend claude-code` does) instead
of the Anthropic SDK, and keeps every word it is given and every answer it makes in `logs/<seat>.jsonl`.

    python3 seat_cc.py        (as a seat's command; speaks the protocol on stdin and stdout)

Settings: AGEFORGE_CLAUDE_MODEL (default claude-sonnet-5-5), AGEFORGE_CLAUDE_TURNS (earlier years kept, default 2),
SEAT_LOGS (default logs/ beside this file)."""

import json
import os
import re
import sys
import time
import types

AGENTS = "worlds/new-world-1000/frozen/agents"  # the seat tools as they stood when the run began
LOGS = os.environ.get("SEAT_LOGS") or os.path.join(os.path.dirname(os.path.abspath(__file__)), "logs")
os.environ.setdefault("AGEFORGE_CLAUDE_MODEL", "claude-sonnet-5-5")
os.environ.setdefault("AGEFORGE_CLAUDE_TURNS", "2")
TIMEOUT = 600
STATE = {"seat": "seat", "n": 0}


def log_turn(kind, word, answer, error, seconds):
    os.makedirs(LOGS, exist_ok=True)
    slug = re.sub(r"[^a-z0-9]+", "-", STATE["seat"].lower()).strip("-") or "seat"
    STATE["n"] += 1
    with open(os.path.join(LOGS, slug + ".jsonl"), "a") as f:
        f.write(json.dumps({"seat": STATE["seat"], "n": STATE["n"], "kind": kind, "at": time.strftime("%Y-%m-%dT%H:%M:%S"),
                            "seconds": round(seconds, 1), "word": word, "answer": answer, "error": error}, ensure_ascii=False) + "\n")


# a stand-in for the `anthropic` package whose one call goes to `claude -p`
fake = types.ModuleType("anthropic")


class RateLimitError(Exception):
    pass


class APIStatusError(Exception):
    def __init__(self, message, status_code=500):
        super().__init__(message)
        self.message = message
        self.status_code = status_code


class APIConnectionError(Exception):
    pass


class _Usage:
    input_tokens = 0
    output_tokens = 0
    cache_read_input_tokens = 0


class _Block:
    def __init__(self, text):
        self.type = "text"
        self.text = text


class _Resp:
    def __init__(self, text):
        self.content = [_Block(text)]
        self.stop_reason = "end_turn"
        self.usage = _Usage()


class _Messages:
    def create(self, model, system, output_config, messages, **_):
        import voice  # tools/agents/voice.py: the `claude -p` call
        text = system[0]["text"] if isinstance(system, list) else str(system)
        schema = output_config["format"]["schema"]
        kind = "talk" if "reply" in schema.get("properties", {}) else "turn"
        earlier = [("WORD OF AN EARLIER YEAR" if m["role"] == "user" else "WHAT YOU ANSWERED THEN") + ":\n" + str(m["content"])
                   for m in messages[:-1]]
        latest = str(messages[-1]["content"])
        user = ("\n\n".join(earlier) + "\n\n" if earlier else "") + latest
        t0 = time.time()
        try:
            obj = voice.claude_code_call(schema, model, text, user, timeout=TIMEOUT)
        except Exception as e:  # standing orders hold this year; the log says why
            log_turn(kind, latest, None, str(e)[:500], time.time() - t0)
            raise APIStatusError(str(e)[:300])
        log_turn(kind, latest, obj, None, time.time() - t0)
        return _Resp(json.dumps(obj, ensure_ascii=False))


class _Beta:
    messages = _Messages()


class Anthropic:
    def __init__(self, *_, **__):
        self.beta = _Beta()


fake.RateLimitError = RateLimitError
fake.APIStatusError = APIStatusError
fake.APIConnectionError = APIConnectionError
fake.Anthropic = Anthropic
sys.modules["anthropic"] = fake
sys.path.insert(0, AGENTS)

import claude_agent  # noqa: E402

_hello = claude_agent.Player.hello


def hello(self, msg):
    STATE["seat"] = msg.get("seat") or msg.get("name") or "seat"
    return _hello(self, msg)


claude_agent.Player.hello = hello

if __name__ == "__main__":
    claude_agent.main()
