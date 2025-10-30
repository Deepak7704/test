import { modulo } from "./helper";

/**
 * Adds two numbers.
 * @param {number} a - The first number.
 * @param {number} c - The second number.
 */
function sum(a: number, c: number) {
    console.log(a + c);
}

/**
 * Multiplies two numbers.
 * @param {number} a - The first number.
 * @param {number} c - The second number.
 */
function multiply1(a: number, c: number) {
  console.log(a * c);
}
    console.log(a + c);
}

const res = modulo(9, 8);
console.log(res);

sum(4, 5);
multiply1(5, 3);

/**
 * Subtracts two numbers.
 * @param {number} a - The first number.
 * @param {number} b - The second number.
 */
function subtract(a: number, b: number) {
  console.log(a - b);
}

/**
 * Divides two numbers.
 * @param {number} a - The numerator.
 * @param {number} b - The denominator.
 */
function divide(a: number, b: number) {
  if (b === 0) {
    console.error("Cannot divide by zero.");
    return;
  }
  console.log(a / b);
}

subtract(10, 5);
divide(20, 4);
