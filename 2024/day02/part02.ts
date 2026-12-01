const file = Bun.file("./input.txt");

const content = await file.text();

console.time("bench"); 

const isSafe = (line: number[], ignore_idx: number): boolean => {

    let initialDir: boolean;

    if (ignore_idx === 0) initialDir = line[2] > line[1];
    else if (ignore_idx === 1) initialDir = line[2] > line[0];
    else initialDir = line[1] > line[0];

    return line.every((currentNumber: number, idx: number): boolean => {
        if (idx === 0 || idx === ignore_idx) return true;
        const prevIdx: number = idx - 1 === ignore_idx ? idx - 2 : idx - 1;
        if (prevIdx < 0) return true;
        
        const diff: number = (currentNumber > line[prevIdx]) === initialDir ? Math.abs(currentNumber - line[prevIdx]) : 0;
        return diff >= 1 && diff <= 3;
    });
};

const result = content.split("\n").map((line) => {
    const nums = line.split(" ").map((num) => parseInt(num));
    for (let i = 0; i < nums.length; i++) if (isSafe(nums, i)) return true;
    return false;
});

console.timeEnd("bench");

console.log(result.filter((res) => res).length);