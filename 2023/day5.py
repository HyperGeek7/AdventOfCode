from collections import defaultdict
import re # Well that didn't take long.
from typing import NamedTuple

from rich.pretty import pprint

class Mapping(NamedTuple):
    dest_start: int
    source_start: int
    range_length: int

#mappings: dict[str, dict[str, dict[int, int]]] = {}
mappings: defaultdict[str, defaultdict[str, list[Mapping]]] = defaultdict(lambda: defaultdict(lambda: []))

seeds: list[int] = []
current_source = ''
current_dest = ''

def lookup_mapping(source_type: str, dest_type: str, source_index: int) -> int:
    for mapping in mappings[source_type][dest_type]:
        if source_index > mapping.source_start and source_index - mapping.source_start < mapping.range_length:
            return mapping.dest_start + (source_index - mapping.source_start)
    
    return source_index

#with open('day5.demoinput.txt', 'r') as fin:
with open('day5.input.txt', 'r') as fin:
    for line in fin:
        if line.startswith('seeds:'):
            seeds = [int(match) for match in re.findall(r'\d+', line)]
            continue

        if match := re.match(r'(\w+)-to-(\w+) map:', line):
            current_source = match.group(1)
            current_dest = match.group(2)
            continue

        if match := re.match(r'(\d+) (\d+) (\d+)', line):
            dest_start = int(match.group(1))
            source_start = int(match.group(2))
            range_length = int(match.group(3))

            mappings[current_source][current_dest].append(Mapping(dest_start, source_start, range_length))

            #for i in range(range_length):
            #    mappings[current_source][current_dest][source_start + i] = dest_start + i

#pprint(mappings['seed']['soil'])

valid_locations: list[int] = []

for seed in seeds:

    soil = lookup_mapping('seed', 'soil', seed)
    fertilizer = lookup_mapping('soil', 'fertilizer', soil)
    water = lookup_mapping('fertilizer', 'water', fertilizer)
    light = lookup_mapping('water', 'light', water)
    temp = lookup_mapping('light', 'temperature', light)
    hum = lookup_mapping('temperature', 'humidity', temp)
    loc = lookup_mapping('humidity', 'location', hum)

    valid_locations.append(loc)

print(min(valid_locations))