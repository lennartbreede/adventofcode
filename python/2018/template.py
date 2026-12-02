import time
from pathlib import Path


def part1(s: str):
    pass


def part2(s: str):
    pass


example = ""
assert part1(example) == 0

inputdata = Path(__file__).resolve().with_name("input.txt").read_text(encoding="utf-8")

start = time.time()
result1 = part1(inputdata)
elapsed = time.time() - start
print(f"Part 1: {result1} (took {elapsed:.3f}s)")

assert part2(example) == 0

start = time.time()
result2 = part2(inputdata)
elapsed = time.time() - start
print(f"Part 1: {result2} (took {elapsed:.3f}s)")
