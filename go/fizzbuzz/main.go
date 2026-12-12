package main

import (
	"fmt"
	"bufio"
	"os"
	"strconv"
	"strings"
)

func readLine(reader *bufio.Reader, prompt string) (string, error) {
	fmt.Print(prompt)
	line, err := reader.ReadString('\n')
	if err != nil && len(line) == 0 { // EOF with no data
		return "", err
	}
	return strings.TrimRight(line, "\r\n"), nil
}

func readInt(reader *bufio.Reader, prompt string) (int, error) {
	text, err := readLine(reader, prompt)
	if err != nil {
		return 0, err
	}
	text = strings.TrimSpace(text)
	n, err := strconv.Atoi(text)
	if err != nil {
		return 0, fmt.Errorf("invalid input: %w", err)
	}
	return n, nil
}

func run() error {
	reader := bufio.NewReader(os.Stdin)

	max, err := readInt(reader, "Enter the maximum number: ")
	if err != nil {
		return err
	}
	
	ruleCount, err := readInt(reader, "How many rules would you like to add?")
	if err != nil {
		return err
	}
	if ruleCount < 0 {
		return fmt.Errorf("invalid input: rule count must be non-negative")
	}
	
	rules := make([]Rule, 0, ruleCount)
	for i := range ruleCount  {
		fmt.Printf("\nRule %d\n", i+1)

		divisor, err := readInt(reader, fmt.Sprintf("Enter the divisor for rule %d: ", i+1))
		if err != nil {
			return err
		}
		output, err := readLine(reader, fmt.Sprintf("Enter the replacement text for rule %d: ", i+1))
		if err != nil {
			return err
		}
		rules = append(rules, Rule{Divisor: divisor, Output: output})
	}
	sequence, err := generateSequence(max, rules)
	if err != nil {
		return err
	}
	fmt.Println("\n=== FizzBuzz Result ===")
	for _, item := range sequence {
		fmt.Println(item)
	}
	return nil
}

func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, "Error:", err)
		os.Exit(1)
	}
}