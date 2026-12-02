from collections import deque
import re
from typing import NamedTuple

class MapNode(NamedTuple):
    left: str
    right: str

full_map: dict[str, MapNode] = {}

node_re = re.compile(r'(\w+) = \((\w+), (\w+)\)')

with open('day8.input.txt', 'r') as fin:
    lines = [line.strip() for line in fin]

directions = deque(lines[0])

for line in lines:
    if match := node_re.match(line):
        full_map[match[1]] = MapNode(match[2], match[3])

step_count = 0
current_node = 'AAA'

while current_node != 'ZZZ':
    if directions[0] == 'L':
        next_node = full_map[current_node].left
    elif directions[0] == 'R':
        next_node = full_map[current_node].right
    else:
        raise Exception(f"We're off the map now! Direction was {directions[0]}.")

    if current_node == next_node:
        print('Dead end at', next_node, '...')
        exit()
    
    current_node = next_node
    step_count += 1
    directions.rotate(-1)

print(step_count)