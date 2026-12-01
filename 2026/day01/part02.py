from collections import Counter
from math import prod

with open('input.txt') as f:
    counts = Counter(int(x) for x in f.read().strip().split('\n'))

    top_three = [num for (num, _) in counts.most_common()[-3:]]

    print(prod(top_three))