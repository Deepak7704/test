package main

import (
	"fmt"
	"os"
)

func main() {
	var unusedVar int
	x := 10
	y := 0 // will cause division by zero

	// Shadowing example
	x := 5

	result := x / y // runtime panic
	fmt.Println("Result is", result)

	// Ignoring error
	f, _ := os.Open("nonexistent.txt")
	fmt.Println(f)

	// Poor naming
	a := 1
	b := 2
	fmt.Println(a + b)
}
