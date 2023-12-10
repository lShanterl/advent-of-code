import { get } from "http";

let file : string = await Bun.file("./input.txt").text();

console.time('');


const right = (pos : number[]) : number[] => {
  return [pos[0], pos[1] + 1];
}
const left = (pos : number[]) : number[] => {
  return [pos[0], pos[1] - 1];
}
const up = (pos : number[]) : number[] => {
  return [pos[0] - 1, pos[1]];
}
const down = (pos : number[]) : number[] => {
  return [pos[0] + 1, pos[1]];
}


const get_next_pos = (map : string[][], visited : number[][], current_pos : number[], queue : number[][] = []) : number[] => {

  const current_char = map[current_pos[0]][current_pos[1]];
  //console.log("");
  //console.log(current_char);
  //console.log("");

  switch(current_char)
  {
    case 'S':
      {
        const neighbours = [up(current_pos), down(current_pos), left(current_pos), right(current_pos)];
        let chars = neighbours.map((pos : number[]) => map[pos[0]][pos[1]]);
        let result = [];

        if(chars[0] === '|' || chars[0] === 'F' || chars[0] === '7')
          result.push(up(current_pos).concat([current_pos[2] + 0]));
        if(chars[1] === '|' || chars[1] === 'J' || chars[1] === 'L')
          result.push(down(current_pos).concat([current_pos[2] + 0]));
        if(chars[2] === '-' || chars[2] === 'F' || chars[2] === 'L')
          result.push(left(current_pos).concat([current_pos[2] + 0]));
        if(chars[3] === '-' || chars[3] === '7' || chars[3] === 'J')
          result.push(right(current_pos).concat([current_pos[2] + 0]));

          queue.push(...result);
          return [];
      }
    case '.':
      {
        return [];
      }
    case '|':
      {
        if(visited[current_pos[0] + 1][current_pos[1]] && visited[current_pos[0] - 1][current_pos[1]])
            return [];
        else if(visited[current_pos[0] + 1][current_pos[1]])
          return up(current_pos).concat([current_pos[2] + 1]);
        else
          return down(current_pos).concat([current_pos[2] + 1]);
      }
    case '-':
      {
        if(visited[current_pos[0]][current_pos[1] + 1] && visited[current_pos[0]][current_pos[1] - 1])
          return [];
        else if(visited[current_pos[0]][current_pos[1] + 1])
          return left(current_pos).concat([current_pos[2] + 1]);
        else
          return right(current_pos).concat([current_pos[2] + 1]);
      }
    case 'F':
      {
        if(visited[current_pos[0] + 1][current_pos[1]] && visited[current_pos[0]][current_pos[1] + 1])
          return [];
        else if(visited[current_pos[0] + 1][current_pos[1]])
          return right(current_pos).concat([current_pos[2] + 1]);
        else
          return down(current_pos).concat([current_pos[2] + 1]);
      }
    case '7':
      {
        if(visited[current_pos[0] + 1][current_pos[1]] && visited[current_pos[0]][current_pos[1] - 1])
          return [];
        else if(visited[current_pos[0] + 1][current_pos[1]])
          return left(current_pos).concat([current_pos[2] + 1]);
        else
          return down(current_pos).concat([current_pos[2] + 1]);
      }
    case 'J':
      {
        if(visited[current_pos[0] - 1][current_pos[1]] && visited[current_pos[0]][current_pos[1] - 1])
          return [];
        else if(visited[current_pos[0] - 1][current_pos[1]])
          return left(current_pos).concat([current_pos[2] + 1]);
        else
          return up(current_pos).concat([current_pos[2] + 1]);
      }
    case 'L':
      {
        //console.log("L");
        if(visited[current_pos[0] - 1][current_pos[1]] && visited[current_pos[0]][current_pos[1] + 1])
          return [];
        else if(visited[current_pos[0] - 1][current_pos[1]])
          return right(current_pos).concat([current_pos[2] + 1]);
        else
          return up(current_pos).concat([current_pos[2] + 1]);
      }
    default:
      {
        console.log("default");
        return [];
      }
  }
}


let map : string[][] = file.split("\n").map((line : string) => line.split(""));


let start_pos = [-1, -1, 1];
map.map((line : string[], idx : number) => {
  let foundIdx = line.indexOf('S');
  if (foundIdx !== -1) {
    start_pos = [idx, foundIdx, 1];
    return true;
  }
  return false;
});


let queue: number[][] = [];
let visited : number[][] = map.map((line : string[]) => line.map((char : string) => 0));

queue.push(get_next_pos(map,visited,start_pos, queue));

let counter = 1;

visited[start_pos[0]][start_pos[1]] = counter++;

while(queue.length > 0)
{
  let cur_pos = queue.shift() as number[];
  if(cur_pos && cur_pos[0] >= 0 && cur_pos[0] < visited.length && cur_pos[1] >= 0 && cur_pos[1] < visited[0].length && visited[cur_pos[0]][cur_pos[1]] === 0)
  {
    visited[cur_pos[0]][cur_pos[1]] = cur_pos[2] + 1;
    queue.push(get_next_pos(map, visited, cur_pos));
  }
  
}

function pad(num: number, size: number): string {
  let numStr: string = num.toString();
  while (numStr.length < size) {
    numStr = ' ' + numStr;
  }
  return numStr;
}

function displayGrid(grid: number[][]): void {
  const maxNumLength: number = Math.max(...grid.flat()).toString().length;

  for (const row of grid) {
    let formattedRow: string = '';
    for (const num of row) {
      const formattedNum: string = num === 0 ? `\x1b[31m${pad(num, maxNumLength)}\x1b[0m` : pad(num, maxNumLength);
      formattedRow += formattedNum + ' ';
    }
    console.log(formattedRow);
  }
}

displayGrid(visited);

let max = 0;
visited.forEach((line : number[]) => {
  line.forEach((val : number) => {
    if(val > max)
      max = val;
  });
});

console.log(max - 1);

console.timeEnd('');
