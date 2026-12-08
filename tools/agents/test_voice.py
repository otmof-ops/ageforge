"""Offline tests for the voice program. Stdlib only. No network.

Run from the repository root:

    python3 -m unittest tools/agents/test_voice.py -v
"""

import json
import os
import subprocess
import sys
import unittest

# Make the module importable from the repo root.
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, os.pardir, os.pardir))
if ROOT not in sys.path:
    sys.path.insert(0, ROOT)

from tools.agents import voice  # noqa: E402


# ---------------------------------------------------------------------------
# Helpers
# ---------------------------------------------------------------------------

def make_plan(**over):
    """A minimal plan the voice program can accept, with optional overrides."""
    plan = {
        "speaker": {"name": "Haren", "trade": "innkeeper", "station": "freeholder",
                    "sex": "man", "age": 42, "mood": "dry", "traits": ["fair", "plain"]},
        "listener": {"name": "Rowin", "sex": "man", "known_as": "a traveller",
                     "opinion": 0, "local": False},
        "memories": [],
        "place": {"town": "Corbury", "realm": "Yseorien", "season": "spring"},
        "sitting": {"exchange": 1, "patience": "willing", "over": False,
                    "thread": "road questions"},
        "heard": {"words": "Is this Corbury?", "gist": "a traveller asks the way",
                  "acts": ["whoami"], "named": ["Corbury"], "question": "Is this Corbury?"},
        "beats": [
            {"role": "narr", "kind": "set", "text": "Haren looks up from the bar."},
            {"role": "speaker", "kind": "repair", "text": "You are in Corbury now."},
            {"role": "speaker", "kind": "offer", "text": "A bed is three coppers."},
        ],
        "keep": {"numbers": [], "names": ["Corbury"], "question": ""},
        "names_allowed": ["Corbury", "Rowin", "Haren"],
    }
    plan.update(over)
    return plan


def make_voice_msg(**over):
    msg = {"type": "voice", "id": 1, "plan": make_plan()}
    msg.update(over)
    return msg


# ---------------------------------------------------------------------------
# 1. Echo backend over a real subprocess: hello, read, voice, bye.
# ---------------------------------------------------------------------------

class EchoSubprocessTests(unittest.TestCase):
    def test_full_session(self):
        script = os.path.join(ROOT, "tools", "agents", "voice.py")
        proc = subprocess.Popen(
            [sys.executable, script, "--backend", "echo"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )

        def tell(obj):
            proc.stdin.write(json.dumps(obj) + "\n")
            proc.stdin.flush()

        def hear():
            line = proc.stdout.readline()
            self.assertTrue(line, "no reply")
            return json.loads(line)

        try:
            tell({"type": "hello", "protocol": 1, "role": "voice"})
            r = hear()
            self.assertEqual(r["type"], "ready")
            self.assertEqual(r["backend"], "echo")

            tell({"type": "read", "id": 7,
                  "context": {"acts": voice.READ_ACTS},
                  "words": "Is this Corbury?"})
            r = hear()
            self.assertEqual(r["type"], "reading")
            self.assertEqual(r["id"], 7)
            self.assertIn("gist", r["reading"])

            tell({"type": "voice", "id": 8, "plan": make_plan()})
            r = hear()
            self.assertEqual(r["type"], "voiced")
            self.assertEqual(r["id"], 8)
            self.assertIn("Corbury", r["speech"])
            # Gesture comes from the narr beats in echo mode.
            self.assertIn("Haren", r["gesture"])

            tell({"type": "bye"})
            proc.stdin.close()
            proc.wait(timeout=5)
            self.assertEqual(proc.returncode, 0)
        finally:
            if proc.poll() is None:
                proc.kill()
                proc.wait(timeout=5)
            for f in (proc.stdin, proc.stdout, proc.stderr):
                if f and not f.closed:
                    f.close()


# ---------------------------------------------------------------------------
# 2. Validation.
# ---------------------------------------------------------------------------

class ValidationTests(unittest.TestCase):
    def _plan_with_keep(self, **keep):
        p = make_plan()
        p["keep"] = {"numbers": keep.get("numbers", []),
                     "names": keep.get("names", []),
                     "question": keep.get("question", "")}
        return p

    def test_a_wrong_number_fails(self):
        plan = self._plan_with_keep(numbers=["3"])
        # speech has 99 which isn't kept
        err = voice.check_voicing("I'll bring 3 and 99 this evening.", plan)
        self.assertIsNotNone(err)
        self.assertIn("99", err)

    def test_a_missing_kept_number_fails(self):
        plan = self._plan_with_keep(numbers=["33", "6"])
        err = voice.check_voicing("I'll bring 33 nails today.", plan)
        self.assertIsNotNone(err)
        self.assertIn("6", err)

    def test_a_missing_question_fails(self):
        plan = self._plan_with_keep(question="when do you come?")
        err = voice.check_voicing("A bed is three coppers.", plan)
        self.assertIsNotNone(err)
        self.assertIn("question", err.lower())

    def test_a_modern_word_fails(self):
        plan = self._plan_with_keep()
        err = voice.check_voicing("Yeah, friend, a bed is yours.", plan)
        self.assertIsNotNone(err)
        self.assertIn("yeah", err.lower())

    def test_thou_fails(self):
        plan = self._plan_with_keep()
        err = voice.check_voicing("Welcome, thou art kind to call.", plan)
        self.assertIsNotNone(err)
        self.assertIn("thou", err.lower())

    def test_a_fourth_wall_word_fails(self):
        plan = self._plan_with_keep()
        err = voice.check_voicing("This is only a game, friend.", plan)
        self.assertIsNotNone(err)
        self.assertIn("game", err.lower())

    def test_a_good_line_passes(self):
        plan = self._plan_with_keep(numbers=["33", "6"], question="by the first bell?")
        speech = "I'll want 33 nails and 6 lengths of pine. Could you bring them by the first bell?"
        self.assertIsNone(voice.check_voicing(speech, plan))

    def test_empty_speech_fails(self):
        self.assertIsNotNone(voice.check_voicing("", make_plan()))

    def test_overlong_speech_fails(self):
        plan = self._plan_with_keep()
        speech = "a " * 800  # > 1500 chars
        err = voice.check_voicing(speech, plan)
        self.assertIsNotNone(err)


# ---------------------------------------------------------------------------
# 3. The claude-code command builder.
# ---------------------------------------------------------------------------

class ClaudeCodeCmdTests(unittest.TestCase):
    def test_exact_argument_list(self):
        schema = {"type": "object", "properties": {}, "required": [], "additionalProperties": False}
        argv = voice.build_claude_code_cmd(schema, "claude-opus-5-5", "SYS-PROMPT")
        self.assertEqual(argv, [
            "claude",
            "-p",
            "--output-format", "json",
            "--json-schema", json.dumps(schema, separators=(",", ":"), ensure_ascii=False),
            "--model", "claude-opus-5-5",
            "--system-prompt", "SYS-PROMPT",
            "--tools", "",
            "--strict-mcp-config",
            "--setting-sources", "",
            "--no-session-persistence",
        ])


# ---------------------------------------------------------------------------
# 4. Schema shapes.
# ---------------------------------------------------------------------------

class SchemaShapeTests(unittest.TestCase):
    def _walk(self, node):
        """Yield every object node in the schema tree."""
        if isinstance(node, dict):
            if node.get("type") == "object":
                yield node
            for v in node.values():
                yield from self._walk(v)
        elif isinstance(node, list):
            for v in node:
                yield from self._walk(v)

    def _check(self, name, schema):
        for obj in self._walk(schema):
            self.assertIn("properties", obj, f"{name}: object with no properties")
            self.assertIn("required", obj, f"{name}: object without a required list")
            self.assertIn("additionalProperties", obj,
                          f"{name}: object without additionalProperties")
            self.assertFalse(obj["additionalProperties"],
                             f"{name}: additionalProperties is not false")
            self.assertEqual(
                sorted(obj["properties"].keys()),
                sorted(obj["required"]),
                f"{name}: required does not match properties",
            )

    def test_read_schema(self):
        self._check("READ_SCHEMA", voice.READ_SCHEMA)
        # gist comes first, as the brief asks.
        self.assertEqual(list(voice.READ_SCHEMA["properties"].keys())[0], "gist")

    def test_voice_schema(self):
        self._check("VOICE_SCHEMA", voice.VOICE_SCHEMA)


# ---------------------------------------------------------------------------
# 5. The system prompts stay in the world.
# ---------------------------------------------------------------------------

class SystemPromptFrameTests(unittest.TestCase):
    def _check(self, name, text):
        low = text.lower()
        for banned in ("game", "player", "simulation", "npc"):
            self.assertNotIn(banned, low, f"{name}: contains {banned!r}")
        self.assertNotIn(" AI ", text, f"{name}: contains ' AI '")

    def test_read_system(self):
        self._check("READ_SYSTEM", voice.READ_SYSTEM)

    def test_voice_system(self):
        self._check("VOICE_SYSTEM", voice.VOICE_SYSTEM)


# ---------------------------------------------------------------------------
# 6. Memory.
# ---------------------------------------------------------------------------

class MemoryTests(unittest.TestCase):
    def test_reset_at_exchange_one(self):
        mem = voice.Memory()
        plan = make_plan()
        plan["sitting"]["exchange"] = 3
        mem.add(plan, "hello", "and to you")
        self.assertIn("hello", mem.quote(plan))
        plan2 = make_plan()
        plan2["sitting"]["exchange"] = 1
        mem.reset_if_first(plan2)
        self.assertEqual(mem.quote(plan2), "")

    def test_keeps_at_most_eight(self):
        mem = voice.Memory()
        plan = make_plan()
        plan["sitting"]["exchange"] = 1
        mem.reset_if_first(plan)
        for i in range(12):
            mem.add(plan, f"heard {i}", f"said {i}")
        text = mem.quote(plan)
        # the eldest four should have fallen off
        self.assertNotIn("heard 0", text)
        self.assertNotIn("heard 3", text)
        self.assertIn("heard 4", text)
        self.assertIn("heard 11", text)


# ---------------------------------------------------------------------------
# 7. Bad input lines yield errors.
# ---------------------------------------------------------------------------

class BadInputTests(unittest.TestCase):
    def test_bad_line_gives_error(self):
        v = voice.Voice("echo", "x", "x")
        reply, keep = voice._handle_line(v, "this is not JSON")
        self.assertTrue(keep)
        self.assertEqual(reply["type"], "error")
        self.assertIsNone(reply["id"])

    def test_unknown_type_gives_error(self):
        v = voice.Voice("echo", "x", "x")
        reply, _ = voice._handle_line(v, json.dumps({"type": "quack", "id": 5}))
        self.assertEqual(reply["type"], "error")
        self.assertEqual(reply["id"], 5)

    def test_bye_stops_the_loop(self):
        v = voice.Voice("echo", "x", "x")
        reply, keep = voice._handle_line(v, json.dumps({"type": "bye"}))
        self.assertIsNone(reply)
        self.assertFalse(keep)


# ---------------------------------------------------------------------------
# 8. Echo read picks up "go on" as a continue.
# ---------------------------------------------------------------------------

class EchoReadTests(unittest.TestCase):
    def test_offline_reading_leaves_everything_but_the_gist_to_the_rules(self):
        # a reading that says nothing of acts, tone or an answer cannot overrule what the world's own rules heard
        r = voice.echo_read({"words": "You are a fool and a coward. Farewell."})
        self.assertEqual(r, {"gist": "You are a fool and a coward. Farewell."})

    def test_offline_reading_keys_are_in_the_schema(self):
        r = voice.echo_read({"words": "hello"})
        self.assertTrue(set(r) <= set(voice.READ_SCHEMA["properties"]))


class CheckParityTests(unittest.TestCase):
    PLAN = {"draft": "Press Cedias for the 33 gold; meet me at the second bell.", "keep": {"numbers": ["33"], "question": "Will you?"},
            "beats": [{"role": "speaker", "kind": "need.collect", "text": "Press Cedias for the 33 gold; meet me at the second bell."}],
            "names_allowed": ["Cedias", "Rowin"], "speaker": {"name": "Rowin"}, "listener": {"name": None, "called": "stranger"}}

    def test_a_word_the_draft_uses_is_of_this_age(self):
        self.assertIsNone(voice.check_voicing("Press Cedias for the 33 gold at the second bell. Will you?", self.PLAN))

    def test_marks_that_are_not_speech_are_refused(self):
        self.assertIsNotNone(voice.check_voicing('Press Cedias for the 33 gold." (Taken: all is paid.) "Will you?', self.PLAN))

    def test_a_sum_in_words_the_plan_lacks_is_refused(self):
        self.assertIsNotNone(voice.check_voicing("Press Cedias for the 33 gold, and ninety thousand gold more. Will you?", self.PLAN))

    def test_a_possessive_name_passes(self):
        self.assertIsNone(voice.check_voicing("Cedias's debt is 33 gold. Will you?", self.PLAN))


if __name__ == "__main__":
    unittest.main(verbosity=2)
