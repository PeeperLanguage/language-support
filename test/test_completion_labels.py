import re
import subprocess
import tempfile
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
GRAMMAR = ROOT.parent / "tree-sitter-peeper"
CLI = GRAMMAR / "node_modules/.bin/tree-sitter"


class CompletionLabelTests(unittest.TestCase):
    def test_label_code_parses_and_names_are_captured(self):
        # The code `completion_label` in src/lib.rs makes of each kind of
        # declaration, as its Rust test lists it, with the name and the
        # capture it must get.
        cases = [
            ("fn Point::norm(&self) -> i32 {}", "norm", "function"),
            ("fn f(a: i32) -> i32 {}", "f", "function"),
            ("struct Point {}", "Point", "type"),
            ("iface Shape {}", "Shape", "type"),
            ("type Meters = i64;", "Meters", "type"),
            ("const Limit: u8;", "Limit", "constant"),
            ('import "app:utils";', "import", "keyword"),
            ("struct S { x: i32 }", "x", "property"),
            ("let mut total: i64;", "total", "variable"),
            ("let T: type;", "T", "variable"),
        ]
        with tempfile.TemporaryDirectory(dir=ROOT / "test") as directory:
            source = Path(directory) / "label.peep"
            for code, name, capture in cases:
                with self.subTest(code=code):
                    source.write_text(code + "\n")
                    parsed = subprocess.run(
                        [CLI, "parse", source], cwd=GRAMMAR, capture_output=True, text=True
                    )
                    self.assertNotRegex(parsed.stdout, r"ERROR|MISSING")
                    result = subprocess.run(
                        [CLI, "query", ROOT / "languages/peeper/highlights.scm", source],
                        cwd=GRAMMAR,
                        check=True,
                        capture_output=True,
                        text=True,
                    )
                    captures = re.findall(
                        r"capture: \d+ - ([\w.]+),[^\n]*text: `([^`]+)`", result.stdout
                    )
                    self.assertIn((capture, name), captures)
