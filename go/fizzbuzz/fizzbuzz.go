package main

import (
	"errors"
	"fmt"
)

type Rule struct {
	Divisor int
	Output  string
}

var (
	ErrInvalidMax = errors.New("max must be greater than 0")
	ErrInvalidDivisor = errors.New("divisor must be greater than 0")
)

func validateRules(rules []Rule) error {
	for i, rule := range rules {
		if rule.Divisor <= 0 {
			return fmt.Errorf("rule %d: %w (got %d)", i, ErrInvalidDivisor, rule.Divisor)
		}
	}
	return nil
}

func evaluateNumber(number int, rules []Rule) string {
	output := ""
	matched := false
	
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

func generateSequence(max int, rules []Rule) ([]string, error) {
	if max <= 0 { return nil, fmt.Errorf("max must be greater than 0")}
	if err := validateRules(rules); err != nil { return nil, err }
	
	sequence := make([]string, 0, max)
	for number := 1; number <= max; number++ {
		sequence = append(sequence, evaluateNumber(number, rules))
	}
	return sequence, nil
}