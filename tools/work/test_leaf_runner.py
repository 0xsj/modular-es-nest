from pathlib import Path
import subprocess
import tempfile
import unittest
from verify_leaf import run_leaf

class LeafRunnerTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.source = Path(self.tmp.name) / "mod.rs"
    def prepare(self, text):
        self.source.write_text(text)
        subprocess.run(["rustfmt", "--edition", "2021", str(self.source)], check=True)
    def test_missing_implementation_fails(self):
        self.assertNotEqual(run_leaf(self.source), 0)
    def test_zero_tests_fails(self):
        self.prepare("pub fn value() -> u8 { 1 }\n")
        self.assertNotEqual(run_leaf(self.source), 0)
    def test_real_passing_test_passes(self):
        self.prepare("#[test] fn passes() { assert_eq!(2 + 2, 4); }\n")
        self.assertEqual(run_leaf(self.source), 0)
    def test_real_failing_test_fails(self):
        self.prepare("#[test] fn fails() { assert_eq!(2 + 2, 5); }\n")
        self.assertNotEqual(run_leaf(self.source), 0)

if __name__ == "__main__":
    unittest.main()
