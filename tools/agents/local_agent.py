#!/usr/bin/env python3
"""A seat played by a language model running on this machine, through Ollama (or any server with Ollama's `/api/chat`).

It plays by `claude_agent.py`'s own rules and prompts (the immersive word, the answer's schema, standing orders when an
answer fails) and asks the local model instead of Claude. The answer's schema is passed as Ollama's `format`, so the
model can only answer in the shape the game reads. Every word it is given and every answer it makes is kept in
`<SEAT_LOGS>/<seat>.jsonl`.

    python3 tools/agents/local_agent.py        (as a seat's command; speaks the protocol on stdin and stdout)

Settings, from the environment:
    AGEFORGE_LOCAL_MODEL    the model's name on the server (default qwen3.5:4b)
    AGEFORGE_LOCAL_URL      the server (default http://127.0.0.1:11434)
    AGEFORGE_LOCAL_TURNS    earlier years kept in the model's view (default 2; a small model's window fills fast)
    AGEFORGE_LOCAL_TIMEOUT  seconds an answer may take (default 600; a CPU answers slowly)
    AGEFORGE_LOCAL_CTX      the context window asked of the server (default 16384)
    AGEFORGE_LOCAL_TEMP     the sampling temperature (default 0.7)
    AGEFORGE_LOCAL_THINK    "1" lets a thinking model think first (default off: slower, and the schema is enough)
    AGEFORGE_LOCAL_MINWAIT  the fewest years the seat waits between turns, whatever it asks for (default 0: as it asks)
    AGEFORGE_LOCAL_MAXTOK   the most tokens an answer may run to (default 0: no limit); a cut answer is a failed turn
    SEAT_LOGS               where the turn logs go (default seat-logs/ in the working folder)
"""

import json
import os
import re
import sys
import time
import types
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
MODEL = os.environ.get("AGEFORGE_LOCAL_MODEL", "qwen3.5:4b")
URL = os.environ.get("AGEFORGE_LOCAL_URL", "http://127.0.0.1:11434").rstrip("/")
TIMEOUT = float(os.environ.get("AGEFORGE_LOCAL_TIMEOUT", "600"))
CTX = int(os.environ.get("AGEFORGE_LOCAL_CTX", "16384"))
TEMP = float(os.environ.get("AGEFORGE_LOCAL_TEMP", "0.7"))
THINK = os.environ.get("AGEFORGE_LOCAL_THINK", "0") == "1"
MINWAIT = int(os.environ.get("AGEFORGE_LOCAL_MINWAIT", "0"))
MAXTOK = int(os.environ.get("AGEFORGE_LOCAL_MAXTOK", "0"))
LOGS = os.environ.get("SEAT_LOGS") or os.path.join(os.getcwd(), "seat-logs")
# claude_agent reads these when it is imported: the model's name travels through it untouched
os.environ["AGEFORGE_CLAUDE_MODEL"] = MODEL
os.environ.setdefault("AGEFORGE_CLAUDE_TURNS", os.environ.get("AGEFORGE_LOCAL_TURNS", "2"))
STATE = {"seat": "seat", "n": 0}


def log_turn(kind, word, answer, error, seconds):
    os.makedirs(LOGS, exist_ok=True)
    slug = re.sub(r"[^a-z0-9]+", "-", STATE["seat"].lower()).strip("-") or "seat"
    STATE["n"] += 1
    with open(os.path.join(LOGS, slug + ".jsonl"), "a", encoding="utf-8") as f:
        f.write(json.dumps({"seat": STATE["seat"], "model": MODEL, "n": STATE["n"], "kind": kind,
                            "at": time.strftime("%Y-%m-%dT%H:%M:%S"), "seconds": round(seconds, 1),
                            "word": word, "answer": answer, "error": error}, ensure_ascii=False) + "\n")


def ollama_call(schema, system, user):
    """One answer from the local model, held to `schema`. Raises on a refused, broken or late answer."""
    body = {"model": MODEL, "stream": False, "format": schema, "think": THINK,
            "options": {"num_ctx": CTX, "temperature": TEMP, **({"num_predict": MAXTOK} if MAXTOK > 0 else {})},
            "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}]}
    req = urllib.request.Request(URL + "/api/chat", data=json.dumps(body).encode(), headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=TIMEOUT) as r:
        out = json.loads(r.read().decode())
    text = (out.get("message") or {}).get("content", "")
    obj = json.loads(text)
    if MINWAIT > 0 and "years_to_wait" in schema.get("properties", {}):
        obj["years_to_wait"] = max(int(obj.get("years_to_wait") or 0), MINWAIT)
    return obj


# a stand-in for the `anthropic` package whose one call goes to the local server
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
        text = system[0]["text"] if isinstance(system, list) else str(system)
        schema = output_config["format"]["schema"]
        kind = "talk" if "reply" in schema.get("properties", {}) else "turn"
        earlier = [("WORD OF AN EARLIER YEAR" if m["role"] == "user" else "WHAT YOU ANSWERED THEN") + ":\n" + str(m["content"])
                   for m in messages[:-1]]
        latest = str(messages[-1]["content"])
        user = ("\n\n".join(earlier) + "\n\n" if earlier else "") + latest
        t0 = time.time()
        try:
            obj = ollama_call(schema, text, user)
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
sys.path.insert(0, HERE)

import claude_agent  # noqa: E402

_hello = claude_agent.Player.hello


def hello(self, msg):
    STATE["seat"] = msg.get("seat") or msg.get("name") or "seat"
    return _hello(self, msg)


claude_agent.Player.hello = hello

if __name__ == "__main__":
    claude_agent.main()
