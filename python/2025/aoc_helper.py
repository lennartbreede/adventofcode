from pathlib import Path

INPUTS_DIR = Path(__file__).resolve().parents[2] / "inputs"
YEAR = 2025


def start_day(day: int) -> None:
    print(f"Advent of Code 2025 - Day {day:02}\n")


def read_input(day: int) -> str:
    return (INPUTS_DIR / str(YEAR) / f"day_{day:02}.txt").read_text(encoding="utf-8")
