from collections import defaultdict
import re # Well that didn't take long.
from typing import NamedTuple

from rich.pretty import pprint

class Mapping(NamedTuple):
    dest_start: int
    source_start: int
    range_length: int

    def contains(self, source_index: int) -> bool:
        return source_index >= self.source_start and source_index - self.source_start < self.range_length

    def translate(self, source_index: int) -> int:
        return self.dest_start + (source_index - self.source_start)

mappings: defaultdict[str, list[Mapping]] = defaultdict(lambda: [])

seeds: list[int] = []
seed_ranges: list[tuple[int, int]] = []
current_source = ''
current_dest = ''

def lookup_mapping(dest_type: str, source_index: int) -> int:
    for mapping in mappings[dest_type]:
        if source_index >= mapping.source_start and source_index - mapping.source_start < mapping.range_length:
            return mapping.dest_start + (source_index - mapping.source_start)
    
    return source_index

def range_translation(source_range: tuple[int, int], mapping: Mapping) -> tuple[list[tuple[int, int]], list[tuple[int, int]]]:

    #if (source_range[1] < mapping.source_start or source_range[0] > mapping.source_start + mapping.range_length - 1):
        # If no overlap at all, no replacement
        #return ([], [source_range,])

    untranslated_ranges: list[tuple[int, int]] = []
    translated_ranges: list[tuple[int, int]] = []
    if source_range[0] < mapping.source_start and source_range[1] >= mapping.source_start: # Nonsense hanging off the front
        untranslated_ranges.append((source_range[0], mapping.source_start - 1))
        source_range = (mapping.source_start, source_range[1])
    
    if source_range[0] >= mapping.source_start and source_range[0] < mapping.source_start + mapping.range_length:
        offset = mapping.dest_start - mapping.source_start
        endpoint = min(mapping.source_start + mapping.range_length - 1, source_range[1])

        translated_ranges.append((source_range[0] + offset, endpoint + offset))
        source_range = (endpoint + 1, source_range[1])

    if source_range[0] <= source_range[1]:
        untranslated_ranges.append(source_range)
    
    return (translated_ranges, untranslated_ranges)

def grand_translation(in_ranges: list[tuple[int, int]], in_mappings: list[Mapping]):
    #final_ranges: list[tuple[int, int]] = in_ranges[:]
    processed_ranges: set[tuple[int, int]] = set()
    remaining_ranges: set[tuple[int, int]] = set(in_ranges)
    for mapping in in_mappings:
        next_ranges: set[tuple[int, int]] = set()
        for source_range in remaining_ranges:
            translated_ranges, untranslated_ranges = range_translation(source_range, mapping)
            processed_ranges.update(translated_ranges)
            next_ranges.update(untranslated_ranges)
        remaining_ranges = next_ranges
        
    final_ranges = list(processed_ranges | remaining_ranges)

    return final_ranges

#print(range_translation((57, 69), Mapping(49, 53, 8)))
#exit()

#with open('day5.demoinput.txt', 'r') as fin:
with open('day5.input.txt', 'r') as fin:
    for line in fin:
        if line.startswith('seeds:'):
            for seed_range in re.findall(r'(\d+) (\d+)', line):
                start_seed = int(seed_range[0])
                range_length = int(seed_range[1])
                seed_ranges.append((start_seed, start_seed + range_length))

            continue

        if match := re.match(r'(\w+)-to-(\w+) map:', line):
            current_source = match.group(1)
            current_dest = match.group(2)
            continue

        if match := re.match(r'(\d+) (\d+) (\d+)', line):
            dest_start = int(match.group(1))
            source_start = int(match.group(2))
            range_length = int(match.group(3))

            mappings[current_dest].append(Mapping(dest_start, source_start, range_length))

print("seeds:")
pprint(seed_ranges)
soil_ranges = grand_translation(seed_ranges, mappings['soil'])
print("soil:")
pprint(soil_ranges)
fert_ranges = grand_translation(soil_ranges, mappings['fertilizer'])
print("fertilizer:")
pprint(fert_ranges)
water_ranges = grand_translation(fert_ranges, mappings['water'])
print("water:")
pprint(water_ranges)
light_ranges = grand_translation(water_ranges, mappings['light'])
print("light:")
pprint(light_ranges)
temp_ranges = grand_translation(light_ranges, mappings['temperature'])
print("temp:")
pprint(temp_ranges)
hum_ranges = grand_translation(temp_ranges, mappings['humidity'])
print("hum:")
pprint(hum_ranges)
loc_ranges = grand_translation(hum_ranges, mappings['locations'])
print("locations")
pprint(loc_ranges)

print(min(loc_range[0] for loc_range in loc_ranges))
exit()

def find_location(seed: int) -> int:
    soil = lookup_mapping('soil', seed)
    fertilizer = lookup_mapping('fertilizer', soil)
    water = lookup_mapping('water', fertilizer)
    light = lookup_mapping('light', water)
    temp = lookup_mapping('temperature', light)
    hum = lookup_mapping('humidity', temp)
    loc = lookup_mapping('location', hum)

    return loc
