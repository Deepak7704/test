// helper.ts

export function subtract(a: number, b: number): number {
    return a - b;
}

export function div(a: number, b: number): number {
    if (b === 0) {
        throw new Error("Cannot divide by zero");
    }
    return a / b;
}
