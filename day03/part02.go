package main

import (
	"fmt"
	"os"
	"regexp"
	"strings"
	"time"
)

func main() {

	start := time.Now()

	file, err := os.ReadFile("./input.txt")

	if err != nil {
		fmt.Println("Error reading file")
		return
	}

	fileStr := string(file)

	re := regexp.MustCompile(`mul\(\d+,\d+\)`)

	enabled_muls := []string{}

	doStr := "do()"
	dontStr := "don't()"

	doIdx := 0
	dontIdx := strings.Index(fileStr[doIdx:], dontStr)

	for true {
		enabled_muls = append(enabled_muls, fileStr[doIdx:dontIdx])

		doIdx = strings.Index(fileStr[dontIdx:], doStr)
		if doIdx == -1 { break }
		doIdx += dontIdx

		dontIdx = strings.Index(fileStr[doIdx:], dontStr)
		if dontIdx == -1 { break }
		dontIdx += doIdx
	}

	if(dontIdx < doIdx) { enabled_muls = append(enabled_muls, fileStr[doIdx:]) }

	result := 0

	for _, enabled := range enabled_muls {
		matches := re.FindAllString(enabled, -1)
		for _, match := range matches {
			lNum, rNum := 0, 0
			fmt.Sscanf(match, "mul(%d,%d)", &lNum, &rNum)
			result += lNum * rNum
		}
	}

	end := time.Now()
		
	fmt.Println(result)
	fmt.Println("Time elapsed: ", end.Sub(start))
}