#!/usr/bin/env python3

from collections import defaultdict, deque
from curses import (
    color_pair,
    curs_set,
    init_color,
    init_pair,
    newpad,
    window,
    wrapper,
    A_BOLD,
)
from time import sleep
from typing import Optional

coord = tuple[int, int]
coord_facing = tuple[coord, str]

screen_width: Optional[int] = None
screen_height: Optional[int] = None

facing_directions = deque(
    (
        "U",
        "R",
        "D",
        "L",
    )
)

facing_chars = {
    "U": "^",
    "R": ">",
    "D": "v",
    "L": "<",
}

PAIR_BG = 11
PAIR_OBSTACLE = 12
PAIR_PATH = 13
PAIR_GUARD = 14


def prep_pad(input_lines: list[str]) -> window:
    if len(input_lines) == 0:
        raise Exception("Listen here, you.")

    COLOR_BLACK = 11
    COLOR_GRAY = 12
    COLOR_WHITE = 13
    COLOR_MAGENTA = 14
    COLOR_GREEN = 15

    import curses

    if curses.can_change_color():
        init_color(COLOR_BLACK, 0, 0, 0)
        init_color(COLOR_GRAY, 288, 288, 288)
        init_color(COLOR_WHITE, 1000, 1000, 1000)
        init_color(COLOR_MAGENTA, 1000, 0, 1000)
        init_color(COLOR_GREEN, 0, 1000, 0)
    else:
        COLOR_BLACK = curses.COLOR_BLACK
        COLOR_GRAY = curses.COLOR_WHITE
        COLOR_WHITE = curses.COLOR_WHITE
        COLOR_MAGENTA = curses.COLOR_MAGENTA
        COLOR_GREEN = curses.COLOR_GREEN

    # init_pair(PAIR_BG, curses.COLOR_WHITE, curses.COLOR_BLACK)
    # init_pair(PAIR_OBSTACLE, curses.COLOR_WHITE, curses.COLOR_BLACK)
    # init_pair(PAIR_PATH, curses.COLOR_MAGENTA, curses.COLOR_BLACK)
    # init_pair(PAIR_GUARD, curses.COLOR_GREEN, curses.COLOR_BLACK)

    init_pair(PAIR_BG, COLOR_WHITE, COLOR_BLACK)
    init_pair(PAIR_OBSTACLE, COLOR_WHITE, COLOR_BLACK)
    init_pair(PAIR_PATH, COLOR_MAGENTA, COLOR_BLACK)
    init_pair(PAIR_GUARD, COLOR_GREEN, COLOR_BLACK)

    pad = newpad(len(input_lines) + 1, len(input_lines[0]))

    for y, line in enumerate(input_lines):
        pad.addstr(y, 0, line, color_pair(PAIR_BG))
        obstacles = [x for x, char in enumerate(line) if char == "#"]
        for x in obstacles:
            pad.addch(y, x, "#", color_pair(PAIR_OBSTACLE) | A_BOLD)

        try:
            guard_x = line.index("^")
            pad.addch(y, guard_x, "#", color_pair(PAIR_GUARD))
        except ValueError:
            pass

    return pad


def render_path(pad: window, location: coord):
    y, x = location
    start_y = 0
    start_x = 0

    from curses import COLS, LINES

    height = LINES
    width = COLS
    pad_height, pad_width = pad.getmaxyx()

    if pad_height > height:
        if y > height // 2:
            start_y = y - (height // 2)
        else:
            start_y = 0

    if pad_width > width:
        if x > width // 2:
            start_x = x - (width // 2)
        else:
            start_x = 0
    if start_y + LINES > pad_height:
        out_height = pad_height - start_y
    else:
        out_height = LINES

    if start_x + COLS > pad_width:
        out_width = pad_width - start_x
    else:
        out_width = COLS
    pad.refresh(start_y, start_x, 0, 0, out_height - 1, out_width - 1)
    return

    out_lines: list[str] = []
    for i in range(start_y, start_y + height):
        this_line = []
        for j in range(start_x, start_x + width):
            try:
                char = input_lines[i][j]
            except IndexError:
                break
            if (i, j) == guard_state[0]:
                char = f"[bold green1]{facing_chars[guard_state[1]]}[/]"
            elif (i, j) in location_states:
                if "U" in location_states[i, j] or "D" in location_states[i, j]:
                    if (
                        "L" not in location_states[i, j]
                        and "R" not in location_states[i, j]
                    ):
                        char = "[bold magenta1]│[/]"
                    else:
                        char = "[bold magenta1]┼[/]"
                else:
                    char = "[bold magenta1]─[/]"

            this_line.append(char)

        out_lines.append("".join(this_line))

    live.update("\n".join(out_lines), refresh=True)


def part1(input_lines: list[str], stdscr: window) -> set[coord]:
    visited_locations: set[coord] = set()
    location_states: defaultdict[coord, set[str]] = defaultdict(set)

    guard_facing = facing_directions[0]
    location: coord = (-1, -1)

    for i, line in enumerate(input_lines):
        j = line.find("^")
        if j > -1:
            location = (i, j)
            break

    if location == (-1, -1):
        raise Exception("Where am I?")

    pad = prep_pad(input_lines)

    while True:
        visited_locations.add(location)
        location_states[location].add(guard_facing)
        i, j = location
        if guard_facing == "U":
            next_location = (i - 1, j)
        elif guard_facing == "R":
            next_location = (i, j + 1)
        elif guard_facing == "D":
            next_location = (i + 1, j)
        elif guard_facing == "L":
            next_location = (i, j - 1)
        else:
            raise Exception("The guard is having a nap.")

        last_location = location
        try:
            if input_lines[next_location[0]][next_location[1]] == "#":
                facing_directions.rotate(-1)
                guard_facing = facing_directions[0]
            else:
                location = next_location

            pad.addch(
                location[0],
                location[1],
                facing_chars[guard_facing],
                color_pair(PAIR_GUARD) | A_BOLD,
            )
        except IndexError:
            break

        if (
            "U" in location_states[last_location]
            or "D" in location_states[last_location]
        ):
            if (
                "L" not in location_states[last_location]
                and "R" not in location_states[last_location]
            ):
                pad.addch(i, j, "|", color_pair(PAIR_PATH) | A_BOLD)
            else:
                pad.addch(i, j, "┼", color_pair(PAIR_PATH) | A_BOLD)
        else:
            pad.addch(i, j, "─", color_pair(PAIR_PATH) | A_BOLD)

        render_path(pad, location)
        sleep(0.01)

    # return len(visited_locations)
    return visited_locations


def get_next_location(location: coord, facing: str) -> coord:
    i, j = location
    if facing == "U":
        next_location = (i - 1, j)
    elif facing == "R":
        next_location = (i, j + 1)
    elif facing == "D":
        next_location = (i + 1, j)
    elif facing == "L":
        next_location = (i, j - 1)
    else:
        raise Exception("The guard is having a nap.")

    return next_location


def trace_path(
    location: coord, facing: str, input_lines: list[str], my_facings: deque[str]
) -> bool:
    """Returns True if this path will loop, False otherwise"""
    my_location_facings = set()

    while True:
        this_location_facing = (location, facing)

        if this_location_facing in my_location_facings:
            # We've been here facing this direction before,
            # so we're in a loop.
            return True

        my_location_facings.add((location, facing))

        next_location = get_next_location(location, facing)

        i, j = next_location
        if i < 0 or j < 0:
            return False

        try:
            if input_lines[i][j] == "#":
                my_facings.rotate(-1)
                facing = my_facings[0]
            else:
                location = next_location
        except IndexError:
            return False


def part2(
    input_lines: list[str], possible_locations: Optional[set[coord]] = None
) -> int:
    obstacle_locations: set[coord] = set()

    # Reset the queue, just in case part 1 messed it up.
    while facing_directions[0] != "U":
        facing_directions.rotate(-1)

    guard_facing = facing_directions[0]
    location: coord = (-1, -1)

    for i, line in enumerate(input_lines):
        j = line.find("^")
        if j > -1:
            location = (i, j)
            break

    if location == (-1, -1):
        raise Exception("Where am I?")

    if possible_locations is None:
        possible_locations = set(
            (i, j) for i in range(len(input_lines)) for j in range(len(input_lines[0]))
        )

    for i, j in possible_locations:
        char = input_lines[i][j]
        if char in ("#", "^"):
            continue

        this_input_set = input_lines.copy()
        this_input_set[i] = this_input_set[i][0:j] + "#" + this_input_set[i][j + 1 :]

        if trace_path(location, guard_facing, this_input_set, facing_directions.copy()):
            obstacle_locations.add((i, j))

    return len(obstacle_locations)


def main(stdscr: window):
    curs_set(False)
    with open("day06.input.txt") as fin:
        input_lines = [line.strip() for line in fin if len(line) > 0]
        orig_path = part1(input_lines, stdscr)
        print(len(orig_path))
        input()
        # print(part2(input_lines, orig_path))


if __name__ == "__main__":
    wrapper(main)
