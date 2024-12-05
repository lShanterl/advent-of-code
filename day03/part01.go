package main

import (
	"bufio"
	"fmt"
	"os"
	"regexp"
)

func main() {

	file, err := os.Open("./input.txt")

	if err != nil {
		fmt.Println("Error reading file")
		return
	}

	scanner := bufio.NewScanner(file)
	re := regexp.MustCompile(`mul\(\d+,\d+\)`)

	result := 0

	for scanner.Scan() {
		line := scanner.Text()
		matches := re.FindAllString(line, -1)

		for _, match := range matches {
			lNum, rNum := 0, 0
			fmt.Sscanf(match, "mul(%d,%d)", &lNum, &rNum)
			result += lNum * rNum
		}
	}

	fmt.Println(result)
}