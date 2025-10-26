import { modulo, division } from "./helper";

function sum(a: number, c: number) {
  console.log(a + c);
}

function multiply1(a: number, c: number) {
  console.log(a * c);
}

const res = modulo(9, 8);
console.log(res);

const div_res = division(10, 2);
console.log(div_res);

sum(4, 5);
multiply1(5, 3);