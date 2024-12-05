const file = Bun.file("./input.txt");

const content = await file.text();

const result = content.split("\n").map((line) => {
    const nums = line.split(" ").map((num) => parseInt(num));
    const initialDir = nums[1] > nums[0];
    const isGraduallyIncreasing = nums.every((currentNumber, idx) =>{
        if (idx === 0) return true;
        const diff = (currentNumber > nums[idx - 1]) == initialDir ? Math.abs(currentNumber - nums[idx - 1]) : 0;
        return (diff >= 1 && diff <= 3);
    })
    return isGraduallyIncreasing;
});
console.log(result.filter((res) => res).length);
console.log(result);