// Reversible XOR swap
// Swaps two variables without temporary storage

var x = 5
var y = 3

// Forward: swap
x ^= y
y ^= x
x ^= y

// Now: x=3, y=5

// Backward: unswap
x ^= y
y ^= x
x ^= y

// Back to: x=5, y=3
