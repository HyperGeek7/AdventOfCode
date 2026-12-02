from collections import Counter

# Ranking hands is effectively base 15 math, with some caveats.
# 1) We're using a very nonstandard set of characters.
# 2) The 6th digit is "hidden." We'll calculate it based on hand type.

card_values = {
    "2": 2,
    "3": 3,
    "4": 4,
    "5": 5,
    "6": 6,
    "7": 7,
    "8": 8,
    "9": 9,
    "T": 10,
    "J": 1,
    "Q": 12,
    "K": 13,
    "A": 14,
}


def get_hand_value(hand: str) -> int:
    hand_value = 0

    hand_count = Counter(hand)
    joker_count = hand_count["J"]

    unjoker_hand = hand.replace("J", "")

    if len(unjoker_hand) > 0:
        hand_count = Counter(unjoker_hand)
        card_counts = [count for card_value, count in hand_count.most_common(2)]
        card_counts[0] += joker_count
    else:
        card_counts = [
            5,
        ]

    if card_counts[0] == 5:
        hand_value = 7 * (15**5)
    elif card_counts[0] == 4:
        hand_value = 6 * (15**5)
    elif card_counts[0] == 3 and card_counts[1] == 2:
        hand_value = 5 * (15**5)
    elif card_counts[0] == 3:
        hand_value = 4 * (15**5)
    elif card_counts[0] == 2 and card_counts[1] == 2:
        hand_value = 3 * (15**5)
    elif card_counts[0] == 2:
        hand_value = 2 * (15**5)
    else:
        hand_value = 1 * (15**5)

    i = 0

    for card in reversed(hand):
        hand_value += card_values[card] * (15**i)
        i += 1

    return hand_value


with open("day7.input.txt", "r") as fin:
    lines = [line.strip() for line in fin]

hands: list[str] = []
hand_bids: dict[str, int] = {}
for line in lines:
    hand, value = line.strip().split(" ", 1)
    hands.append(hand)
    hand_bids[hand] = int(value)

total_points = 0

i = 1
for hand in sorted(hands, key=get_hand_value):
    total_points += hand_bids[hand] * i
    i += 1

print(total_points)
