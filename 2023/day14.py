from typing import NamedTuple

from rich.progress import track

class Coordinate(NamedTuple):
    x: int
    y: int

def hello_is_rock(char: str) -> int:
    if char == 'O':
        return 0
    else:
        return 1

def run_shift(rock_grid: dict[Coordinate, str], segments: list[list[Coordinate]], down: bool = False):
    for segment in segments:
        these_values = [rock_grid[coord] for coord in segment]
        for i, value in enumerate(sorted(these_values, key=hello_is_rock, reverse=down)):
            rock_grid[segment[i]] = value

def get_vertical_segments(rock_grid: dict[Coordinate, str]) -> list[list[Coordinate]]:
    column_count = max(coord.x for coord in rock_grid)

    final_segments: list[list[Coordinate]] = []

    for x in range(column_count+1):
        this_column = {key: value for key, value in rock_grid.items() if key.x == x}
        hard_stops = [coord.y for coord, char in this_column.items() if char == '#']
        hard_stops.append(len(this_column))
        last_stop = -1

        for stop_point in hard_stops:
            this_segment = [Coordinate(x, y) for y in range(last_stop + 1, stop_point)]
            last_stop = stop_point
            if len(this_segment):
                final_segments.append(this_segment)
    
    return final_segments

def get_horizontal_segments(rock_grid: dict[Coordinate, str]) -> list[list[Coordinate]]:
    row_count = max(coord.y for coord in rock_grid)

    final_segments: list[list[Coordinate]] = []

    for y in range(row_count+1):
        this_row = {key: value for key, value in rock_grid.items() if key.y == y}
        hard_stops = [coord.x for coord, char in this_row.items() if char == '#']
        hard_stops.append(len(this_row))
        last_stop = -1

        for stop_point in hard_stops:
            this_segment = [Coordinate(x, y) for x in range(last_stop + 1, stop_point)]
            last_stop = stop_point
            if len(this_segment):
                final_segments.append(this_segment)
    
    return final_segments

lines = [
    "O....#....",
    "O.OO#....#",
    ".....##...",
    "OO.#O....O",
    ".O.....O#.",
    "O.#..O.#.#",
    "..O..#O..O",
    ".......O..",
    "#....###..",
    "#OO..#....",
]

with open("day14.input.txt", "r") as fin:
    lines = [line.strip() for line in fin if len(line.strip()) > 0]

prev_grids: list[dict[Coordinate, str]] = []
repeat_stages: list[int] = []

break_at = None

grid: dict[Coordinate, str] = {
    Coordinate(column, row): char for row, line in enumerate(lines) for column, char in enumerate(line)
}

horizontal_segments = get_horizontal_segments(grid)
vertical_segments = get_vertical_segments(grid)

for i in track(range(1000000000)):
    if grid in prev_grids and len(repeat_stages) < 3:
        print('Repeats at',i)
        prev_grids = []
        repeat_stages.append(i)

        if len(repeat_stages) == 3:
            cycle_length = repeat_stages[2] - repeat_stages[1]
            break_at = (1000000000 - repeat_stages[0]) % cycle_length

    if break_at is not None and (i - repeat_stages[0]) % cycle_length == break_at:
        break
    prev_grids.append(grid.copy())
    run_shift(grid, vertical_segments)
    run_shift(grid, horizontal_segments)
    run_shift(grid, vertical_segments, True)
    run_shift(grid, horizontal_segments, True)


"""
for i in track(range(1000000000)):
    last_grid = grid.copy()
    shift_up(grid)
    shift_left(grid)
    shift_down(grid)
    shift_right(grid)

    if grid == last_grid:
        break
#dumb_shift_up(grid)
"""

height = len(lines) - 1
width = len(lines[0]) - 1
"""
for i in track(range(1000000000)):
    dumb_shift_up(grid)
    dumb_shift_left(grid)
    dumb_shift_down(grid, height)
    dumb_shift_right(grid, width)
"""

for y in range(len(lines)):
    for x in range(len(lines[0])):
        print(grid[Coordinate(x,y)], end="")
    print("")

max_load = len(lines)

rock_locations = [key for key, value in grid.items() if value == 'O']
rock_loads = [max_load - location.y for location in rock_locations]
print(sum(rock_loads))