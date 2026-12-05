package main

import (
	"fmt"
	"log"
	"os"
	"strings"
)

var (
	strMap      = make(map[string]int)
	numToStrMap = make(map[int]string)
)

const programPattern = "roygbv"

func readFile() string {
	data, err := os.ReadFile("../inputs/day02.txt")
	if err != nil {
		log.Fatal(err)
	}
	return string(data)
}

func main() {
	for i := 0; i < len(programPattern); i++ {
		strMap[string(programPattern[i])] = i
		numToStrMap[i] = string(programPattern[i])
	}
	program := readFile()
	fmt.Printf("%q\n", program)
	fmt.Println(traverseProgram(program))
	fmt.Println(nextOptimumString("r"))
	fmt.Println(maximizeDistance(program))
	fmt.Println(traverseProgram(maximizeDistance(program)))
}

func traverseProgram(program string) int {
	curr := "r"
	distance := 0
	for i := 0; i < len(program); i++ {
		if program[i] == '\n' {
			continue
		}
		pCurr := string(program[i])
		pCurrVal := strMap[pCurr]
		currVal := strMap[curr]

		delta := 0
		if pCurrVal > currVal {
			delta = pCurrVal - currVal
		} else {
			delta = 6 - (currVal - pCurrVal)
		}

		curr = pCurr
		distance += delta
	}
	return distance
}

func nextOptimumString(curr string) string {
	var result strings.Builder

	currIdx := strMap[curr]

	for range len(programPattern) {
		result.WriteString(numToStrMap[currIdx])
		if currIdx == 0 {
			currIdx = len(programPattern) - 1
		} else {
			currIdx -= 1
		}
	}
	return result.String()
}

func maximizeDistance(program string) string {
	var result strings.Builder
	curr := "r"
	lenProgram := len(program)
	programMut := []byte(program)

	for range lenProgram - 1 {
		maximalString := findMaximalStringFromProgram(programMut, curr)

		if maximalString != "" {
			result.WriteString(maximalString)
			curr = maximalString
		} else {
			return ""
		}
	}
	return result.String()
}

func findMaximalStringFromProgram(program []byte, curr string) string {
	optimalString := nextOptimumString(curr)
	for j := range len(optimalString) {
		for i := range len(program) - 1 {
			if program[i] == optimalString[j] {
				program[i] = 'z'
				return string(optimalString[j])
			}
		}
	}
	fmt.Println("bug in findMaximalString")
	return ""
}
