package main

import (
	"fmt"
)

type Rule struct {
	Divisor int
	Output  string
}

func validateRules(rules []Rule) error {
	for _, rule := range rules {
		if rule.Divisor == 0 {
			return fmt.Errorf("divisor cannot be zero")
		}
	}
	return nil
}

func evaluateNumber(number int, rules []Rule) string {
	matched := false
	var output string
	
	for _, rule := range rules {
		if number % rule.Divisor == 0 {
			output += rule.Output
			matched = true
		}
	}
	if !matched {
		output = fmt.Sprintf("%d", number)
	}
	return output
}

func generateSequence(max int, rules []Rule) []string {
	sequence := make([]string, 0, max)
	validateRules(rules)

	for number := 1; number <= max; number++ {
		sequence = append(sequence, evaluateNumber(number, rules))
	}
	return sequence
}