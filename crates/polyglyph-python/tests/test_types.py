import subprocess
import sys
from pathlib import Path

CORRECT = """
from pathlib import Path
import numpy as np
import polyglyph as pg

text = np.zeros((90, 90, 4), np.uint8)
canvas = pg.Canvas(text, np.zeros((90, 90), np.uint8), pool=pg.ThreadPool(2))
font = pg.Font.from_bytes(Path("comic.ttf").read_bytes())
options = pg.FitOptions(min_size=14, max_size=42, outline=8, vertical="top", hyphenate="en")
columns = pg.FitOptions(min_size=5, max_size=9, direction="columns", column_align="separate")
colors = pg.Colors(text=(0, 0, 0), outline=(255, 255, 255))
region = pg.Region.from_polygon([(0, 0), (80, 0), (80, 80.5)])
pack = pg.FontPack(font, [font])
masked = pg.Region.from_mask(np.zeros((9, 9)) > 0)
areas = [pg.TextArea(region, "HI", font, options, colors), pg.TextArea(masked, "YOU", pack, options, colors)]
for area, result in zip(areas, pg.draw(canvas, areas)):
    match result:
        case pg.Layout():
            size: float = result.size
            turned: list[bool] = [glyph.turned for line in result.lines for glyph in line.glyphs]
            fonts: list[int] = [glyph.font for line in result.lines for glyph in line.glyphs]
        case pg.DrawError():
            print(area.text, result.reason == "outside_canvas", result.missing_glyphs)
layouts: list[pg.Layout] = pg.draw(canvas, areas).check()
supported: bool = pg.supports_hyphenation("de")
"""
COMPILED_PART = "polyglyph.polyglyph"
WRONG = {
    "pg.FitOptions(min_size=5)": "call-arg",
    'pg.FitOptions(min_size=5, max_size=9, vertical="middle")': "arg-type",
    'pg.FitOptions(min_size=5, max_size=9, direction="down")': "arg-type",
    "pg.Canvas(np.zeros((9, 9, 3)), np.zeros((9, 9), np.uint8))": "arg-type",
    "pg.draw(canvas, [])[0].size": "union-attr",
    "pg.draw(canvas, ['text'])": "list-item",
    "pg.Colors((0, 0), (0, 0, 0))": "arg-type",
    "pg.TextsNotDrawn(failed={})": "call-arg",
    "pg.FontPack(b'font', [])": "arg-type",
    "pg.fitt": "attr-defined",
}


def test_a_type_checker_knows_the_package(tmp_path: Path) -> None:
    def checked(name: str, code: str) -> subprocess.CompletedProcess[str]:
        (tmp_path / name).write_text(code, encoding="utf-8")
        command = [sys.executable, "-m", "mypy", "--strict", name]
        return subprocess.run(command, cwd=tmp_path, capture_output=True, encoding="utf-8")

    correct = checked("correct.py", CORRECT)
    assert correct.returncode == 0, correct.stdout

    lines = ["import numpy as np", "import polyglyph as pg", "def use(canvas: pg.Canvas) -> None:"]
    wrong = checked("wrong.py", "\n".join([*lines, *(f"    {call}" for call in WRONG)])).stdout
    for number, (call, code) in enumerate(WRONG.items(), start=len(lines) + 1):
        reported = [line for line in wrong.splitlines() if line.startswith(f"wrong.py:{number}:")]
        assert any(f"[{code}]" in line for line in reported), f"{call}\n{wrong}"

    (tmp_path / "allowed").write_text(COMPILED_PART, encoding="utf-8")
    command = [sys.executable, "-m", "mypy.stubtest", "polyglyph", "--allowlist", "allowed"]
    same = subprocess.run(command, cwd=tmp_path, capture_output=True, encoding="utf-8")
    assert same.returncode == 0, same.stdout + same.stderr
