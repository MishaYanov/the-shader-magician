"""Run with python -B .agents/hooks/test_context.py from the checkout."""
import importlib.util
from pathlib import Path
import unittest

spec = importlib.util.spec_from_file_location("context", Path(__file__).with_name("module_context.py"))
context = importlib.util.module_from_spec(spec)
spec.loader.exec_module(context)


class Routing(unittest.TestCase):
    def test_route_and_followup(self):
        focus = context.route("playable tutorial from the ruined sanctuary to the village, sprint and crouch", [])
        self.assertEqual(focus, ["M1", "M2"])
        self.assertEqual(context.route("make it lower", focus), focus)
        packet = context.brief(focus, "lower the beam")
        for bit in ["Road to the village", "fallen beam", "m1-magician.md", "m2-valley.md", "agent-coordination", "M1.md"]:
            self.assertIn(bit, packet)
        self.assertLessEqual(len(packet), 7000)

    def test_game_boundary_is_always_present(self):
        for focus in ([], ["M1"], ["M2", "M3"], ["M8"]):
            self.assertIn("Never edit the engine", context.brief(focus, "follow up"))

    def test_switch(self):
        self.assertEqual(context.route("move to Mirror Lake", ["M1"]), ["M5"])
        self.assertIn("06-mirror-lake.md", context.brief(["M5"], "Specula"))
        self.assertEqual(context.route("M7", ["M5"]), ["M7"])
        self.assertIn("07-eternal-city.md", context.brief(["M5"], "Ignis"))
        self.assertIn("progress", context.brief([], "what is next?"))


if __name__ == "__main__":
    unittest.main()
