import re
import time
from dataclasses import dataclass
from pathlib import Path

PART1_PATTERN = re.compile(r"#(\d+) @ (\d+),(\d+): (\d+)x(\d+)")


@dataclass(frozen=True)
class Vec2:
    x: int
    y: int


def part1(s: str) -> int:
    """AI slop"""
    claims = [
        tuple(map(int, match.groups()))
        for line in s.splitlines()
        if (match := PART1_PATTERN.match(line))
    ]
    if not claims:
        return 0

    width = max(x + w for _, x, y, w, h in claims)
    height = max(y + h for _, x, y, w, h in claims)
    tiles = bytearray(width * height)
    overlaps = 0
    for _, xstart, ystart, w, h in claims:
        for y in range(ystart, ystart + h):
            start = y * width + xstart
            for i in range(start, start + w):
                if tiles[i] == 1:
                    overlaps += 1
                    tiles[i] = 2
                elif tiles[i] == 0:
                    tiles[i] = 1
    return overlaps


def part2(s: str) -> int | None:
    """AI slop"""
    tiles: dict[Vec2, int] = {}
    claims = []
    for x in s.splitlines():
        if match := re.match(PART1_PATTERN, x):
            claim_id, xstart, ystart, w, h = (int(g) for g in match.groups())
            claims.append((claim_id, xstart, ystart, w, h))
            xend = xstart + w
            yend = ystart + h
            for y in range(ystart, yend):
                for x in range(xstart, xend):
                    tile = Vec2(x, y)
                    if tile in tiles:
                        tiles[tile] += 1
                    else:
                        tiles[tile] = 1

    for claim_id, xstart, ystart, w, h in claims:
        if all(
            tiles[Vec2(x, y)] == 1
            for y in range(ystart, ystart + h)
            for x in range(xstart, xstart + w)
        ):
            return claim_id


example1 = "#123 @ 3,2: 5x4"
assert part1(example1) == 0

example2 = """#1 @ 1,3: 4x4
#2 @ 3,1: 4x4
#3 @ 5,5: 2x2"""
assert part1(example2) == 4
assert part1("") == 0
assert part1("#1 @ 0,0: 1x1\n#2 @ 0,0: 1x1\n#3 @ 0,0: 1x1") == 1
assert part1("#1 @ 0,0: 1x1\n#2 @ 1,0: 1x1") == 0

inputdata = Path(__file__).resolve().with_name("input.txt").read_text(encoding="utf-8")

start = time.time()
result1 = part1(inputdata)
elapsed = time.time() - start
print(f"Part 1: {result1} (took {elapsed:.3f}s)")

assert part2(example2) == 3

start = time.time()
result2 = part2(inputdata)
elapsed = time.time() - start
print(f"Part 2: {result2} (took {elapsed:.3f}s)")
