# 🔄 ReverseLang

**A programming language that runs backwards.**

Write programs that can execute forward, then run in reverse to undo operations. Based on reversible computing research.

![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)
![Research](https://img.shields.io/badge/research-reversible_computing-purple.svg)

## 🎯 What is Reversible Computing?

Every operation in ReverseLang can be undone. Run a program forward, then backward to return to the initial state.

**Why?** 
- Quantum computing requires reversibility
- Zero energy dissipation (Landauer's principle)
- Time-travel debugging
- Self-healing systems

## ✨ Features

- **↔️ Bidirectional Execution** — Run forward, then reverse
- **🔁 Invertible Operations** — Every op has an inverse
- **🗑️ No Data Loss** — Information never destroyed
- **⚡ Quantum Ready** — Translates to reversible quantum gates
- **🐛 Time-Travel Debug** — Step backward through execution
- **💾 Zero Garbage** — No entropy increase

## 🚀 Quick Start

```bash
cargo install reverselang
reverselang examples/swap.rl
```

## 📖 Language Basics

### Reversible Operations

```reverselang
// XOR swap (reversible!)
x ^= y
y ^= x
x ^= y
// x and y are swapped

// Run backward:
x ^= y
y ^= x
x ^= y
// Back to original!
```

### Assignment Rules

```reverselang
// Traditional assignment is NOT reversible:
x = 5  // ✗ Lost old value of x!

// Reversible assignment uses XOR:
x ^= 5  // ✓ Can undo with: x ^= 5

// Or explicit update:
x += 5   // Forward
x -= 5   // Reverse
```

### Control Flow

```reverselang
// if-else must have inverse else-fi
if (x > 0) {
    x += 10
} else {
    x += 20
} fi

// fi is the time-reversed if
// Ensures reversibility
```

### Functions

```reverselang
func increment(x: int) -> int {
    x += 1
} inverse {
    x -= 1
}

// Call forward:
y = increment(5)  // y = 6

// Call backward:
y = increment.reverse(6)  // y = 5
```

## 🎯 Example Programs

### 1. Fibonacci (Reversible)

```reverselang
func fib(n: int, a: int, b: int) -> (int, int) {
    if (n > 0) {
        // a, b = b, a+b
        a ^= b
        b ^= a
        a ^= b
        b += a
        n -= 1
        call fib(n, a, b)
    } fi
    return (a, b)
} inverse {
    if (n > 0) {
        call fib.reverse(n, a, b)
        n += 1
        b -= a
        a ^= b
        b ^= a
        a ^= b
    } fi
    return (a, b)
}
```

### 2. Quantum Deutsch Algorithm

```reverselang
// Implement quantum oracle reversibly
func deutsch_oracle(x: qubit, y: qubit) {
    // f(0) ⊕ f(1) determines if f is constant or balanced
    if (f_is_constant()) {
        // Do nothing - already reversible
    } else {
        y ^= x  // Balanced function
    } fi
} inverse {
    // Exact inverse
    if (f_is_constant()) {
    } else {
        y ^= x
    } fi
}
```

### 3. Self-Healing Counter

```reverselang
var counter = 0

func increment() {
    counter += 1
} inverse {
    counter -= 1
}

// Forward
increment()
increment()
increment()
// counter = 3

// Oops, made a mistake!
increment.reverse()
// counter = 2
```

## 🔬 How It Works

### Janus Language Principles

ReverseLang is based on Janus (Yale, 1982) and modern reversible computing research.

**Key Rules:**
1. **No information erasure** — Can't overwrite without preserving old value
2. **Bijective operations** — Each operation has unique inverse
3. **Entry/exit assertion** — Program can run backward from end state

### Compilation to Reversible Gates

```
ReverseLang  →  Toffoli Gates  →  Quantum Gates
```

Every ReverseLang op compiles to Toffoli gates (universal reversible gate):

```
x += y  →  Toffoli(x, y, ancilla)
```

## 🧮 Mathematics

### Bennett's Trick

To make any computation reversible:
1. Compute forward, keeping all intermediate values
2. Copy result
3. Uncompute backward to clean up ancillas

```reverselang
func irreversible_to_reversible(x: int) -> int {
    ancilla = 0
    // Forward
    ancilla = compute(x)
    result = ancilla
    // Backward (uncompute)
    ancilla ^= compute(x)
    return result
}
```

### Landauer's Principle

Erasing 1 bit dissipates at least `k_B * T * ln(2)` energy.

ReverseLang never erases → zero energy dissipation (in theory)!

## 🎓 Use Cases

### 1. **Quantum Computing**
Quantum operations must be reversible. ReverseLang directly maps to quantum gates.

### 2. **Time-Travel Debugging**
Step backward through execution to find bugs.

```bash
reverselang debug program.rl
> forward 10    # Execute 10 steps
> backward 5    # Go back 5 steps
> inspect x     # Check variable state
```

### 3. **Cryptography**
Encryption/decryption are natural inverses.

```reverselang
func encrypt(plaintext: bytes, key: bytes) -> bytes {
    ciphertext ^= plaintext
    ciphertext += key
    return ciphertext
} inverse {
    ciphertext -= key
    ciphertext ^= plaintext
    return ciphertext
}
```

### 4. **Blockchain Rollbacks**
Perfectly revert transactions without side effects.

## 🚧 Limitations

- **Slower**: Storing ancillas takes space
- **Unnatural**: Not how we normally think
- **Limited I/O**: Can't "unreprint" to console
- **Memory**: Must keep history for reversal

## 🔬 Research Background

- **Janus** (Lutz & Derby, 1982) — First reversible language
- **Landauer's Principle** (1961) — Thermodynamics of computation
- **Toffoli Gate** (1980) — Universal reversible gate
- **Bennett** (1973) — Logical reversibility

## 📚 Examples Included

```
examples/
├── swap.rl          # Reversible variable swap
├── factorial.rl     # Reversible factorial
├── sort.rl          # Reversible sorting
├── quantum.rl       # Quantum algorithm simulation
└── debugger.rl      # Time-travel debugging demo
```

## 🛠️ Implementation

```
src/
├── lexer.rs         # Tokenization
├── parser.rs        # AST generation
├── checker.rs       # Reversibility verification
├── interpreter.rs   # Forward/backward execution
├── compiler.rs      # → Toffoli gates
└── quantum.rs       # → Quantum circuits
```

## 📊 Performance

| Operation | Forward Time | Backward Time | Memory |
|-----------|-------------|---------------|--------|
| Increment | O(1) | O(1) | O(1) |
| Function Call | O(n) | O(n) | O(n) ancillas |
| Recursion | O(depth) | O(depth) | O(depth) stack |

## 🤝 Contributing

This is cutting-edge PL research! Contributions welcome.

## 📄 License

MIT - Run your code backwards, legally.
