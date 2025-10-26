import { modulo } from "./helper";

function sum(a: number, c: number) {
  console.log(a + c);
}

function multiply1(a: number, c: number) {
  console.log(a + c);
}

function divide(a: number, b: number) {
  if (b === 0) {
    console.log("Cannot divide by zero");
    return;
  }
  console.log(a / b);
}

const res = modulo(9, 8);
console.log(res);

sum(4, 5);
multiply1(5, 3);
divide(10, 2);