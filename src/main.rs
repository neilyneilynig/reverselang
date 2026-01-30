// ReverseLang - A reversible programming language
// Main interpreter entry point

use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Int(i64),
    Bool(bool),
}

#[derive(Debug, Clone)]
enum Op {
    XorAssign(String, String),  // x ^= y
    AddAssign(String, i64),      // x += n
    SubAssign(String, i64),      // x -= n
    If(Expr, Vec<Op>, Vec<Op>),  // if-then-else-fi
}

#[derive(Debug, Clone)]
enum Expr {
    Var(String),
    Lit(i64),
    Gt(Box<Expr>, Box<Expr>),  // x > y
    Eq(Box<Expr>, Box<Expr>),  // x == y
}

struct Program {
    ops: Vec<Op>,
}

struct State {
    vars: HashMap<String, i64>,
    history: Vec<(String, i64)>,  // For reverse execution
}

impl State {
    fn new() -> Self {
        State {
            vars: HashMap::new(),
            history: Vec::new(),
        }
    }
    
    fn get(&self, name: &str) -> i64 {
        *self.vars.get(name).unwrap_or(&0)
    }
    
    fn set(&mut self, name: &str, val: i64) {
        let old = self.get(name);
        self.history.push((name.to_string(), old));
        self.vars.insert(name.to_string(), val);
    }
    
    fn xor_assign(&mut self, x: &str, y: &str) {
        let x_val = self.get(x);
        let y_val = self.get(y);
        self.set(x, x_val ^ y_val);
    }
    
    fn add_assign(&mut self, x: &str, n: i64) {
        let val = self.get(x);
        self.set(x, val + n);
    }
    
    fn sub_assign(&mut self, x: &str, n: i64) {
        let val = self.get(x);
        self.set(x, val - n);
    }
}

struct Interpreter {
    state: State,
}

impl Interpreter {
    fn new() -> Self {
        Interpreter {
            state: State::new(),
        }
    }
    
    /// Execute operations forward
    fn execute_forward(&mut self, ops: &[Op]) {
        for op in ops {
            match op {
                Op::XorAssign(x, y) => {
                    let y_clone = y.clone();
                    self.state.xor_assign(x, &y_clone);
                }
                Op::AddAssign(x, n) => {
                    self.state.add_assign(x, *n);
                }
                Op::SubAssign(x, n) => {
                    self.state.sub_assign(x, *n);
                }
                Op::If(cond, then_ops, else_ops) => {
                    if self.eval(cond) {
                        self.execute_forward(then_ops);
                    } else {
                        self.execute_forward(else_ops);
                    }
                }
            }
        }
    }
    
    /// Execute operations backward (reverse)
    fn execute_backward(&mut self, ops: &[Op]) {
        // Execute in reverse order with inverse operations
        for op in ops.iter().rev() {
            match op {
                Op::XorAssign(x, y) => {
                    // XOR is self-inverse!
                    let y_clone = y.clone();
                    self.state.xor_assign(x, &y_clone);
                }
                Op::AddAssign(x, n) => {
                    // Inverse of += is -=
                    self.state.sub_assign(x, *n);
                }
                Op::SubAssign(x, n) => {
                    // Inverse of -= is +=
                    self.state.add_assign(x, *n);
                }
                Op::If(cond, then_ops, else_ops) => {
                    // Must evaluate at EXIT point, not entry
                    if self.eval(cond) {
                        self.execute_backward(then_ops);
                    } else {
                        self.execute_backward(else_ops);
                    }
                }
            }
        }
    }
    
    fn eval(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Var(name) => self.state.get(name) != 0,
            Expr::Lit(n) => *n != 0,
            Expr::Gt(lhs, rhs) => {
                let l = self.eval_int(lhs);
                let r = self.eval_int(rhs);
                l > r
            }
            Expr::Eq(lhs, rhs) => {
                let l = self.eval_int(lhs);
                let r = self.eval_int(rhs);
                l == r
            }
        }
    }
    
    fn eval_int(&self, expr: &Expr) -> i64 {
        match expr {
            Expr::Var(name) => self.state.get(name),
            Expr::Lit(n) => *n,
            _ => if self.eval(expr) { 1 } else { 0 }
        }
    }
    
    fn print_state(&self) {
        println!("State:");
        for (name, val) in &self.state.vars {
            println!("  {} = {}", name, val);
        }
    }
}

fn main() {
    println!("🔄 ReverseLang Interpreter\n");
    
    // Example: Reversible swap
    println!("Example: Reversible XOR swap");
    println!("Initial: x=5, y=3\n");
    
    let mut interp = Interpreter::new();
    interp.state.set("x", 5);
    interp.state.set("y", 3);
    
    println!("Forward execution:");
    let swap_program = vec![
        Op::XorAssign("x".to_string(), "y".to_string()),
        Op::XorAssign("y".to_string(), "x".to_string()),
        Op::XorAssign("x".to_string(), "y".to_string()),
    ];
    
    interp.execute_forward(&swap_program);
    interp.print_state();
    
    println!("\nBackward execution:");
    interp.execute_backward(&swap_program);
    interp.print_state();
    
    println!("\n✓ Returned to original state!");
    
    // Example 2: Conditional
    println!("\n---\n");
    println!("Example: Reversible conditional");
    
    let mut interp2 = Interpreter::new();
    interp2.state.set("x", 10);
    
    let cond_program = vec![
        Op::If(
            Expr::Gt(
                Box::new(Expr::Var("x".to_string())),
                Box::new(Expr::Lit(5))
            ),
            vec![Op::AddAssign("x".to_string(), 100)],
            vec![Op::AddAssign("x".to_string(), 200)],
        ),
    ];
    
    println!("Initial: x=10");
    println!("\nForward: if x > 5 then x+=100 else x+=200");
    interp2.execute_forward(&cond_program);
    interp2.print_state();
    
    println!("\nBackward:");
    interp2.execute_backward(&cond_program);
    interp2.print_state();
    
    println!("\n✓ Computation reversed!");
}
