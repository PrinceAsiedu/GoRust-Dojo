package main

import (
	"fmt"
)

func readUserInput(prompt string) string {
	var input string
	fmt.Print(prompt)
	fmt.Scanln(&input)

	// check if input is of int type
	return input
}

func readNumber(prompt string) int {
	num := readUserInput(prompt)
	var parsedNum int
	fmt.Sscanf(num, "%d", &parsedNum)
	return parsedNum
}

func main() {
	num := readNumber("Enter a number: ")
	rule_count := readNumber("How many rules would you like to add?")
	rules := make([]Rule, rule_count) // create a slice of rules of the specified size
	for i := range rule_count {
		rules[i] = Rule{
			Divisor: readNumber(fmt.Sprintf("Enter the divisor for rule %d: ", i+1)),
			Output:  readUserInput(fmt.Sprintf("Enter the word for rule %d: ", i+1)),
		}
	}
	sequence := generateSequence(num, rules)

	for _, item := range sequence {
		fmt.Println(item)
	}
}