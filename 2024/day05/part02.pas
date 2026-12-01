program aoc;

{$mode objfpc}

uses crt, sysutils, strutils;

const 
  filename = './input.txt';

var 
  tfIn: TextFile;
  line: string;
  arr: array of array of integer;
  list: array of array of integer;
  i, j, k, l, m, n, p: integer;
  delimiter: string;
  part1, part2: integer;
  parts: TStringArray;
  number: integer;
  printedNumbers: array of integer;
  didBreakRules: boolean;
  sum: integer;
  temp: integer;
  compareValue: integer;
  startTime, endTime: TDateTime;

function CompareForSort(n1: integer; n2: integer): integer;
var 
  o: integer;
begin
  if High(arr[n1]) = 0 then
  begin
    Result := 0;
    Exit;
  end;

  for o := 0 to High(arr[n1]) do
  begin
    if arr[n1][o] = n2 then
    begin
      Result := 1;
      Exit;
    end;
  end;

  Result := -1;
end;

function ExistsInArray(num: integer; arr: array of integer): boolean;
var 
  idx: integer;
begin
  for idx := 0 to High(arr) do
  begin
    if arr[idx] = num then
    begin
      Result := True;
      Exit;
    end;
  end;
  Result := False;
end;

begin

  setLength(arr, 100);
  setLength(list, 0);

  for i := 0 to 99 do
  begin
    setLength(arr[i], 0);
  end;

  delimiter := '|';

  assign(tfIn, filename);
  reset(tfIn);

  // page ordering rules
  while not eof(tfIn) do
  begin
    readln(tfIn, line);
    if line = '' then
      break;

    parts := SplitString(line, delimiter);
    part1 := StrToInt(parts[0]);
    part2 := StrToInt(parts[1]); 

    SetLength(arr[part1], Length(arr[part1]) + 1);
    arr[part1][High(arr[part1])] := part2;
  end;

  // the actual document
  while not eof(tfIn) do
  begin
    readln(tfIn, line);
    parts := SplitString(line, ',');

    SetLength(list, Length(list) + 1);
    SetLength(list[High(list)], Length(parts));

    for i := 0 to High(parts) do
    begin
      list[High(list)][i] := StrToInt(parts[i]);
    end;
  end;
  close(tfIn);

  // printing stage
  sum := 0;

  for i := 0 to High(list) do
  begin
    didBreakRules := false;

    SetLength(printedNumbers, 0);

    for j := 0 to High(list[i]) do
    begin
      number := list[i][j];

      for k := 0 to High(arr[number]) do
      begin
        if (ExistsInArray(arr[number][k], printedNumbers)) then
        begin
          didBreakRules := true;
        end;
      end;

      setLength(printedNumbers, Length(printedNumbers) + 1);
      printedNumbers[High(printedNumbers)] := number;
    end;

    if didBreakRules then
    begin
      temp := 0;
      begin
        for m := 0 to High(printedNumbers) - 1 do
          for n := m + 1 to High(printedNumbers) do
          begin
            compareValue := CompareForSort(printedNumbers[m], printedNumbers[n]);
            if compareValue > 0 then
            begin
              temp := printedNumbers[m];
              printedNumbers[m] := printedNumbers[n];
              printedNumbers[n] := temp;
            end;
          end;    
      end;

      sum := sum + printedNumbers[Length(printedNumbers) div 2];  
      continue;
    end;  
  end;

  writeln('Sum: ', sum);
end.
