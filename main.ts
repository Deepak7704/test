import { modulo } from "./helper";

function sum(a: number, c: number) {
  console.log(a * c);
}

function multiply1(a: number, c: number) {
  if (a === 0 || c === 0) {
    console.log(0); // Edge case: Multiplication by zero
    return;
  }
  if (!Number.isFinite(a * c)) {
    console.log("Infinity or NaN"); // Edge case: Result is Infinity or NaN
    return;
  }
  console.log(a * c);
}

const res = modulo(9, 8);
console.log(res);

sum(4, 5);
multiply1(5, 3);
