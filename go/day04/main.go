package main

import (
	"advent-of-code-2026/utils"
	"fmt"
	"strings"
)

const InputFile = "../../inputs/day04.txt"

func main() {
	input := utils.ReadInput(InputFile)
	inputList := strings.Split(input, "\n")
	total := 0
	for i := range len(inputList) {
		total += minimumInstructions(inputList[i])
	}
	fmt.Println("Part 1: ", total)
	fmt.Println("Part 2: ", minimumInstructions(concatStrArr(inputList)))
}

func concatStrArr(inputList []string) string {
	var sb strings.Builder
	for i := range inputList {
		sb.WriteString(inputList[i])
	}
	return sb.String()
}

func minimumInstructions(s string) int {
	rsf := len(s)
	for i := 1; i < len(s); i++ {
		pattern := s[0:i]
		matched := false
		for j := i; j < len(s); j += len(pattern) {
			endJ := min(j+len(pattern), len(s))
			condition, newPattern := checkCondition(s[j:endJ], pattern)
			pattern = newPattern
			if !condition {
				matched = false
				break
			}
			matched = true
		}
		if matched {
			uniqueInstr := len(pattern)
			rsf = min(rsf, uniqueInstr)
		}

	}
	return rsf
}

func updateString(s string, i int, c byte) string {
	byteS := []byte(s)
	byteS[i] = c
	return string(byteS)
}

func checkCondition(s1 string, p string) (bool, string) {
	if s1 == p {
		return true, p
	}
	for i := range len(s1) {
		if s1[i] == p[i] || s1[i] == '?' {
			continue
		}
		if p[i] == '?' {
			p = updateString(p, i, s1[i])
			continue
		}
		return false, p
	}
	return true, p
}
