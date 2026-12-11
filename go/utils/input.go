// Package utils
package utils

import (
	"log"
	"os"
	"strings"
)

func ReadInput(path string) string {
	data, err := os.ReadFile(path)
	if err != nil {
		log.Fatal(err)
	}
	return string(data)
}

func ReadLines(path string) []string {
	content := strings.TrimRight(ReadInput(path), "\n")
	if content == "" {
		return nil
	}
	return strings.Split(content, "\n")
}
