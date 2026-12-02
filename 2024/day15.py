#!/usr/bin/env python3

from typing import Literal, Optional


type coord = tuple[int, int]
type map_tile = Literal["@", ".", "O", "#"]


def do_move(
    map_state: dict[coord, map_tile], robot_pos: coord, robot_vel: coord
) -> coord:
    if map_state[robot_pos] != "@":
        raise Exception("I have lost our robot.")

    dest_pos = (robot_pos[0] + robot_vel[0], robot_pos[1] + robot_vel[1])
    next_pos = dest_pos

    while map_state[next_pos] != "#":
        if map_state[next_pos] == ".":
            if map_state[dest_pos] == "O":
                map_state[next_pos] = "O"
            map_state[dest_pos] = "@"
            map_state[robot_pos] = "."
            return dest_pos
        next_pos = (next_pos[0] + robot_vel[0], next_pos[1] + robot_vel[1])

    return robot_pos


def print_map(map_state: dict[coord, map_tile], map_limits: coord):
    for y in range(map_limits[1] + 1):
        for x in range(map_limits[0] + 1):
            print(map_state[x, y], end="")
        print("\n", end="")
    print("\n\n", end="")


def part1(map_state: dict[coord, map_tile], directions: str) -> int:
    result = 0

    # Technically an unsafe operation, but there's no way
    # to proceed if this fails.
    robot_pos = [k for k, v in map_state.items() if v == "@"].pop()
    map_limits = max(k for k in map_state.keys())

    for direction in directions:
        # print_map(map_state, map_limits)
        if direction == "^":
            robot_vel = (0, -1)
        elif direction == "v":
            robot_vel = (0, 1)
        elif direction == "<":
            robot_vel = (-1, 0)
        elif direction == ">":
            robot_vel = (1, 0)
        else:
            raise Exception("What kinda direction is " + direction)

        robot_pos = do_move(map_state, robot_pos, robot_vel)

    print_map(map_state, map_limits)

    for box_coord in (k for k, v in map_state.items() if v == "O"):
        result += box_coord[0] + (box_coord[1] * 100)

    return result


def parse_input(input_lines: list[str]) -> tuple[dict[coord, map_tile], str]:
    map_data: dict[coord, map_tile] = {}
    directions: Optional[str] = None
    input_break: Optional[int] = None
    for y, line in enumerate(input_lines):
        if len(line) == 0:
            input_break = y
            break
        for x, char in enumerate(line):
            if char not in ("@", ".", "O", "#"):
                raise Exception("That's not a map tile.")
            map_data[x, y] = char

    if input_break is None:
        raise Exception("Could not find direction segment.")

    directions = "".join(input_lines[input_break:])

    return map_data, directions


def main():
    with open("day15.input.txt") as fin:
        input_lines = [line.strip() for line in fin]
        map_data, directions = parse_input(input_lines)
        print(part1(map_data, directions))


if __name__ == "__main__":
    main()
