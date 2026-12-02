import re

number_words = {
    "one": "1",
    "two": "2",
    "three": "3",
    "four": "4",
    "five": "5",
    "six": "6",
    "seven": "7",
    "eight": "8",
    "nine": "9",
}

reversed_number_words = {''.join(reversed(key)): value for key,value in number_words.items()}

input_file = open("day1.input.txt","r")
lines = [line.strip() for line in input_file.readlines()]

number_regex = f"({'|'.join(number_words.keys())})"
reversed_number_regex = f"({'|'.join(reversed_number_words.keys())})"

grand_total = 0

for line in lines:
    mod_line = line[:]
    while match := re.search(number_regex, mod_line):
        mod_line = mod_line.replace(match.group(1), number_words[match.group(1)])

    for this_char in mod_line:
        try:
            this_num = int(this_char) * 10
            break
        except ValueError:
            continue
    
    rev_line = line[::-1]
    while match := re.search(reversed_number_regex, rev_line):
        rev_line = rev_line.replace(match.group(1), reversed_number_words[match.group(1)])

    for this_char in rev_line:
        try:
            this_num += int(this_char)
            break
        except ValueError:
            continue
    
    grand_total += this_num

print(grand_total)