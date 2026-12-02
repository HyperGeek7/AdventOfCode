from collections import defaultdict
from typing import NamedTuple

from rich.console import Console
console = Console(highlight=False)

class GlobTile(NamedTuple):
    position: tuple[int, int]
    bias: str

def has_fraction(x: float):
    return x != int(x)

def find_loop(maze: defaultdict[tuple[int, int], str], current_position: tuple[int, int], direction: str) -> list[tuple[int, int]]:
    visited_locations: list[tuple[int, int]] = [
        current_position
    ]

    while True:
        x, y = current_position
        if direction == 'W':
            current_position = (x-1, y)
            if maze[current_position] == 'L':
                direction = 'N'
            elif maze[current_position] == 'F':
                direction = 'S'
            elif maze[current_position] not in '-S':
                raise Exception("Pipe break!")
        elif direction == 'E':
            current_position = (x+1, y)
            if maze[current_position] == 'J':
                direction = 'N'
            elif maze[current_position] == '7':
                direction = 'S'
            elif maze[current_position] not in '-S':
                raise Exception("Pipe break!")
        elif direction == 'N':
            current_position = (x, y-1)
            if maze[current_position] == '7':
                direction = 'W'
            elif maze[current_position] == 'F':
                direction = 'E'
            elif maze[current_position] not in ('|','S'):
                raise Exception("Pipe break!")
        elif direction == 'S':
            current_position = (x, y+1)
            if maze[current_position] == 'J':
                direction = 'W'
            elif maze[current_position] == 'L':
                direction = 'E'
            elif maze[current_position] not in ('|','S'):
                raise Exception("Pipe break!")
        
        if current_position in visited_locations:
            break
        else:
            visited_locations.append(current_position)
    return visited_locations



def glob_locations(starting_location: tuple[int, int], maze: defaultdict[tuple[int, int], str]):
    is_outside = False
    this_glob: set[tuple[int, int]] = set([starting_location,])
    handled_locations: set[GlobTile] = set()
    
    contemplated_locations: set[GlobTile] = set([GlobTile(starting_location, ''),])

    while len(contemplated_locations):
        this_location = contemplated_locations.pop()
        next_locations = process_tile(this_location, maze)
        if len(next_locations) == 0:
            is_outside = True
        next_locations -= handled_locations
        this_glob.update(location.position for location in next_locations if maze[location.position] == '.')
        contemplated_locations.update(next_locations)
        handled_locations.update(next_locations)

    return this_glob, is_outside

def process_tile(tile: GlobTile, maze: defaultdict[tuple[int, int], str]):
    next_tiles: set[GlobTile] = set()
    
    this_maze_tile = maze[tile.position]
    
    if this_maze_tile == '.':
        next_tiles.add(GlobTile((tile.position[0]-1, tile.position[1]), tile.bias.replace('W', '').replace('E', '') + 'E'))
        next_tiles.add(GlobTile((tile.position[0]+1, tile.position[1]), tile.bias.replace('E', '').replace('W', '') + 'W'))
        next_tiles.add(GlobTile((tile.position[0], tile.position[1]-1), tile.bias.replace('N', '').replace('S', '') + 'S'))
        next_tiles.add(GlobTile((tile.position[0], tile.position[1]+1), tile.bias.replace('S', '').replace('N', '') + 'N'))
    elif this_maze_tile == '|':
        next_tiles.add(GlobTile((tile.position[0], tile.position[1]-1), tile.bias.replace('N', '').replace('S', '') + 'S'))
        next_tiles.add(GlobTile((tile.position[0], tile.position[1]+1), tile.bias.replace('S', '').replace('N', '') + 'N'))

        if 'E' not in tile.bias:
            next_tiles.add(GlobTile((tile.position[0]-1, tile.position[1]), tile.bias.replace('W', '').replace('E', '') + 'E'))
        if 'W' not in tile.bias:
            next_tiles.add(GlobTile((tile.position[0]+1, tile.position[1]), tile.bias.replace('E', '').replace('W', '') + 'W'))
    elif this_maze_tile == '-':
        next_tiles.add(GlobTile((tile.position[0]-1, tile.position[1]), tile.bias.replace('W', '').replace('E', '') + 'E'))
        next_tiles.add(GlobTile((tile.position[0]+1, tile.position[1]), tile.bias.replace('E', '').replace('W', '') + 'W'))

        if 'S' not in tile.bias:
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]-1), tile.bias.replace('N', '').replace('S', '') + 'S'))
        if 'N' not in tile.bias:
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]+1), tile.bias.replace('S', '').replace('N', '') + 'N'))
    # No freebees anymore. The right angle pipes either allow you to pass in
    # all directions or only two of them, depending on which side you're coming from.
    elif this_maze_tile == 'L':
        if 'N' in tile.bias and 'E' in tile.bias:
            next_tiles.add(GlobTile((tile.position[0]+1, tile.position[1]), 'NW'))
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]-1), 'SE'))
        else:
            next_tiles.add(GlobTile((tile.position[0]-1, tile.position[1]), 'E'))
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]+1), 'N'))
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]-1), 'SW'))
            next_tiles.add(GlobTile((tile.position[0]+1, tile.position[1]), 'SW'))
    elif this_maze_tile == 'J':
        if 'N' in tile.bias and 'W' in tile.bias:
            next_tiles.add(GlobTile((tile.position[0]-1, tile.position[1]), 'NE'))
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]-1), 'SW'))
        else:
            next_tiles.add(GlobTile((tile.position[0]-1, tile.position[1]), 'SE'))
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]+1), 'N'))
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]-1), 'SE'))
            next_tiles.add(GlobTile((tile.position[0]+1, tile.position[1]), 'W'))
    elif this_maze_tile == '7':
        if 'S' in tile.bias and 'W' in tile.bias:
            next_tiles.add(GlobTile((tile.position[0]-1, tile.position[1]), 'SE'))
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]+1), 'NW'))
        else:
            next_tiles.add(GlobTile((tile.position[0]-1, tile.position[1]), 'SE'))
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]+1), 'NE'))
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]-1), 'S'))
            next_tiles.add(GlobTile((tile.position[0]+1, tile.position[1]), 'W'))
    elif this_maze_tile == 'F':
        if 'S' in tile.bias and 'E' in tile.bias:
            next_tiles.add(GlobTile((tile.position[0]+1, tile.position[1]), 'SW'))
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]+1), 'NE'))
        else:
            next_tiles.add(GlobTile((tile.position[0]-1, tile.position[1]), 'NE'))
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]+1), 'NW'))
            next_tiles.add(GlobTile((tile.position[0], tile.position[1]-1), 'S'))
            next_tiles.add(GlobTile((tile.position[0]+1, tile.position[1]), 'W'))    
    return next_tiles



"""
lines = [
    "-L|F7",
    "7S-7|",
    "L|7||",
    "-L-J|",
    "L|-JF",
]
"""

"""
lines = [
    "7-F7-",
    ".FJ|7",
    "SJLL7",
    "|F--J",
    "LJ.LJ",
]
"""

"""
lines = [
    "...........",
    ".S-------7.",
    ".|F-----7|.",
    ".||.....||.",
    ".||.....||.",
    ".|L-7.F-J|.",
    ".|..|.|..|.",
    ".L--J.L--J.",
    "...........",
]
"""

"""
lines = [
    "..........",
    ".S------7.",
    ".|F----7|.",
    ".||....||.",
    ".||....||.",
    ".|L-7F-J|.",
    ".|..||..|.",
    ".L--JL--J.",
    "..........",
]
"""

"""
lines = [
    ".F----7F7F7F7F-7....",
    ".|F--7||||||||FJ....",
    ".||.FJ||||||||L7....",
    "FJL7L7LJLJ||LJ.L-7..",
    "L--J.L7...LJS7F-7L7.",
    "....F-J..F7FJ|L7L7L7",
    "....L7.F7||L7|.L7L7|",
    ".....|FJLJ|FJ|F7|.LJ",
    "....FJL-7.||.||||...",
    "....L---J.LJ.LJLJ...",
]
"""

lines = [
    "FF7FSF7F7F7F7F7F---7",
    "L|LJ||||||||||||F--J",
    "FL-7LJLJ||||||LJL-77",
    "F--JF--7||LJLJ7F7FJ-",
    "L---JF-JLJ.||-FJLJJ7",
    "|F|F-JF---7F7-L7L|7|",
    "|FFJF7L7F-JF7|JL---7",
    "7-L-JL7||F7|L7F-7F7|",
    "L.L7LFJ|||||FJL7||LJ",
    "L7JLJL-JLJLJL--JLJ.L",
]

with open("day10.input.txt", "r") as fin:
    lines = [line.strip() for line in fin if len(line.strip()) > 0]

current_position = None
maze: defaultdict[tuple[int, int], str] = defaultdict(lambda: '')
empty_spaces: list[tuple[int, int]] = []

for y, line in enumerate(lines):
    for x, char in enumerate(line):
        maze[(x, y)] = char
        if char == 'S':
            current_position = (x, y)
        elif char == '.':
            empty_spaces.append((x, y))

if current_position is None:
    raise Exception("I have no idea where I am.")

direction = ''

orig_position = current_position
x, y = current_position

if maze[(x-1, y)] in ('L', 'F', '-'):
    direction = 'W'
elif maze[(x+1, y)] in ('J', '7', '-'):
    direction = 'E'
elif maze[(x, y-1)] in ('7', 'F', '|'):
    direction = 'N'
elif maze[(x, y+1)] in ('J', 'L', '|'):
    direction = 'S'
else:
    raise Exception("Trapped!")

orig_direction = direction

visited_locations = find_loop(maze, current_position, direction)

if visited_locations[-1][0] - x == 0:
    if visited_locations[-1][1] - y > 0:
        final_direction = 'N'
    else:
        final_direction = 'S'
else:
    if visited_locations[-1][0] - x > 0:
        final_direction = 'W'
    else:
        final_direction = 'E'

map_replacement = 'S'

if orig_direction == 'N':
    if final_direction == 'N':
        map_replacement = '|'
    elif final_direction == 'W':
        map_replacement = 'L'
    elif final_direction == 'E':
        map_replacement = 'J'
elif orig_direction == 'E':
    if final_direction == 'N':
        map_replacement = 'F'
    elif final_direction == 'E':
        map_replacement = '-'
    elif final_direction == 'S':
        map_replacement = 'L'
elif orig_direction == 'S':
    if final_direction == 'E':
        map_replacement = '7'
    elif final_direction == 'S':
        map_replacement = '|'
    elif final_direction == 'W':
        map_replacement = 'F'
elif orig_direction == 'W':
    if final_direction == 'N':
        map_replacement = '7'
    elif final_direction == 'S':
        map_replacement = 'J'
    elif final_direction == 'W':
        map_replacement = '-'

maze[(x,y)] = map_replacement

print(visited_locations)

print(len(visited_locations) // 2)

"""
open_spaces: set[tuple[int, int]] = set(key for key, value in maze.items() if value == '.')

globs: list[set[tuple[int, int]]] = []
while len(open_spaces):
    new_glob, is_outside = glob_locations(open_spaces.pop(), maze)
    #if not is_outside:
    globs.append(new_glob)

    open_spaces -= new_glob

print(globs)
"""

inner_cells = 0

for y, line in enumerate(lines):
    pipe_count = 0
    horizontal_starter = ''

    for x, char in enumerate(line):
        if (x,y) in visited_locations:
            console.print(maze[(x,y)], style='bold white', end='')
            if (x,y) == orig_position:
                char = map_replacement
            if char == '|':
                pipe_count += 1
            elif char in ('F', 'L'):
                horizontal_starter = char
            elif char == '7':
                if horizontal_starter == 'L':
                    pipe_count += 1
                horizontal_starter = ''
            elif char == 'J':
                if horizontal_starter == 'F':
                    pipe_count += 1
                horizontal_starter = ''
        else:
            if pipe_count % 2 == 1:
                inner_cells += 1
                console.print(maze[(x,y)], style='bold red', end='')
            else:
                console.print(maze[(x,y)], style='grey27', end='')
    
    console.print('')
print(inner_cells)
