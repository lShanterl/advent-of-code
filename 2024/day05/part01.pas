program aoc;

{$mode objfpc}

uses crt, sysutils, strutils;

const filename = './input.txt';

var tfIn: TextFile;
var line: string;

var arr: array of array of integer;
var list: array of array of integer;
var i, j, k, l: integer;

var delimiter: string;
var part1, part2: integer;
var parts: TStringArray;

var number: integer;

var printedNumbers: array of integer;

var didBreakRules: boolean;

var sum : integer;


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
    
    //page ordering rules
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

    //the actual document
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

    //printing stage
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
                        break;
                    end;
            end;
            
            if didBreakRules then
                break; 
            
            setLength(printedNumbers, Length(printedNumbers) + 1);
            printedNumbers[High(printedNumbers)] := number;
            
        end;

        if not didBreakRules then
        begin
            sum += printedNumbers[Length(printedNumbers) div 2];
        end     
    end;
    writeln('Sum: ', sum);
end.