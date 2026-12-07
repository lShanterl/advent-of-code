
def parse_btn(b):
    b = b.strip("[] \n")
    if "->" in b:
        a, b_val = map(int, b.split("->"))
        return (lambda x: int(str(x).replace(str(a), str(b_val))))
    if b[0] == '*':
        val = int(b[1:])
        return (lambda x: x * val)
    if b[0] == '/':
        val = int(b[1:])
        return (lambda x: x // val)
    if b == "oct":
        return (lambda x: int(oct(x)[2:]))
    if b == "bksp":
        return (lambda x: x // 10 if x >= 10 else 0)
    if b.isdigit():
        val = int(b)
        return (lambda x: val if x == 0 else int(f"{x}{val}"))


with open('input.txt') as f:
    buttons = [parse_btn(x) for x in f.read().split()]

numbers = set()

def click_recursively(current_val, op_count=0):
    numbers.add(current_val)

    if op_count == 3:
        return
    
    for btn in buttons:
        new_value = btn(current_val)
        click_recursively(new_value, op_count + 1)

click_recursively(0, 0)

print(sum(numbers))