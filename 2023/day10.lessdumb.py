from collections import defaultdict

from rich.console import Console
console = Console(highlight=False)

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

print(len(visited_locations) // 2)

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
