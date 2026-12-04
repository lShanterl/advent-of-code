with open("input.txt") as f:
    barcodes = [l.strip() for l in f.readlines()]

required_instructions = 0

for barcode in barcodes:
    n = len(barcode)

    start = max(1, len(set(barcode) - {'?'}))

    for l in range(start, n + 1):
        is_possible = True

        pattern = [None] * l

        for i in range(n):
            c = barcode[i]
            if c == '?': 
                continue

            r = i % l
            if pattern[r] is None:
                pattern[r] = c
            elif pattern[r] != c:
                is_possible = False
                break

        if is_possible:
            required_instructions += l
            break
        

print(required_instructions)