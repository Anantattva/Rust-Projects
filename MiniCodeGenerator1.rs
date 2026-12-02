// ॐ श्री गणेशाय नम \\
// ।। ॐ नमः शिवाय ।। \\
// @date_start 1st December, 2026

/*
 * @learning
 * @design
 * @building
 * @aim
 * 
 * This is a mini project
 * takes simple arithmetic operation strings
 * produces relevant assembly code
 */

use std::time::Instant;

// ++ BASELINE: Takes AST to produce assembly ++

#[derive(Debug, Clone, PartialEq)]
enum Error {
  TypeError(String),
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Value {
  Int(i64),
  Float(f64),
}

impl Value {
  fn add(&self, v2: Value) -> Result<Self, Error> {
    match self {
      Value::Int(i1) => {
        match v2 {
          Value::Int(i2) => {
            Ok(Value::Int(i1 + i2))
          },
          Value::Float(_f) => {
            Err(Error::TypeError("Type Mismatch: expected int, found float!".to_string()))
          },
        }
      },
      Value::Float(f1) => {
        match v2 {
          Value::Int(_i) => {
            Err(Error::TypeError("Type Mismatch: expected float, found int!".to_string()))
          },
          Value::Float(f2) => {
            Ok(Value::Float(f1 + f2))
          },
        }
      },
    }
  }
  fn sub(&self, v2: Value) -> Result<Self, Error> {
    match self {
      Value::Int(i1) => {
        match v2 {
          Value::Int(i2) => {
            Ok(Value::Int(i1 - i2))
          },
          Value::Float(_f) => {
            Err(Error::TypeError("Type Mismatch: expected int, found float!".to_string()))
          },
        }
      },
      Value::Float(f1) => {
        match v2 {
          Value::Int(_i) => {
            Err(Error::TypeError("Type Mismatch: expected float, found int!".to_string()))
          },
          Value::Float(f2) => {
            Ok(Value::Float(f1 - f2))
          },
        }
      },
    }
  }
  fn mul(&self, v2: Value) -> Result<Self, Error> {
    match self {
      Value::Int(i1) => {
        match v2 {
          Value::Int(i2) => {
            Ok(Value::Int(i1 * i2))
          },
          Value::Float(_f) => {
            Err(Error::TypeError("Type Mismatch: expected int, found float!".to_string()))
          },
        }
      },
      Value::Float(f1) => {
        match v2 {
          Value::Int(_i) => {
            Err(Error::TypeError("Type Mismatch: expected float, found int!".to_string()))
          },
          Value::Float(f2) => {
            Ok(Value::Float(f1 * f2))
          },
        }
      },
    }
  }
  fn div(&self, v2: Value) -> Result<Self, Error> {
    match self {
      Value::Int(i1) => {
        match v2 {
          Value::Int(i2) => {
            Ok(Value::Int(i1 / i2))
          },
          Value::Float(_f) => {
            Err(Error::TypeError("Type Mismatch: expected int, found float!".to_string()))
          },
        }
      },
      Value::Float(f1) => {
        match v2 {
          Value::Int(_i) => {
            Err(Error::TypeError("Type Mismatch: expected float, found int!".to_string()))
          },
          Value::Float(f2) => {
            Ok(Value::Float(f1 / f2))
          },
        }
      },
    }
  }
  fn rem(&self, v2: Value) -> Result<Self, Error> {
    match self {
      Value::Int(i1) => {
        match v2 {
          Value::Int(i2) => {
            Ok(Value::Int(i1 % i2))
          },
          Value::Float(_f) => {
            Err(Error::TypeError("Type Mismatch: expected int, found float!".to_string()))
          },
        }
      },
      Value::Float(f1) => {
        match v2 {
          Value::Int(_i) => {
            Err(Error::TypeError("Type Mismatch: expected float, found int!".to_string()))
          },
          Value::Float(f2) => {
            Ok(Value::Float(f1 % f2))
          },
        }
      },
    }
  }
}

#[derive(Debug, Copy, Clone, PartialEq)]
enum Operator {
  Add,
  Sub,
  Mul,
  Div,
  Rem,
}

#[derive(Debug, Clone, PartialEq)]
enum Expr {
  Val(Value),  // base case
  Operation { op1: Box<Expr>, op2: Box<Expr>, op: Operator },
}

/*
 * a sample program looks like:
 * 
 * 5 * (3 + 7)
 * 
 * Expr::Operation {
 *   op1: Box::new(
 *     Expr::Val(Value::Int(5))
 *   ),
 *   op2: Box::new(
 *     Expr::Operation {
 *       op1: Expr::Val(Value::Int(3)),
 *       op2: Expr::Val(Value::Int(7)),
 *       op:  Operator::Add,
 *     }
 *   ),
 *   op: Operator::Mul,
 * };
 * 
 * expected assembly (imagined) might be like:
 *  
 *   mov x0, #3
 *   mov x1, #7
 *   add x0, x0, x1
 *   mov x1, #5
 *   mul x0, x0, x1
 */

fn handle_base_case(val: &Value, ri: usize) -> String {
  match val {
    Value::Int(i) => return format!("mov x{}, #{}\n", ri, i),
    Value::Float(f) => return format!("fmov d{}, #{}\n", ri, f),
  }
}

fn generate_assembly_from_ast(ast: &Expr) -> String {
  let mut program_text: String = "".to_string();
  match ast {
    Expr::Val(v) => program_text += &handle_base_case(v, 0),
    Expr::Operation { op1, op2, op } => {
      
      // @design @optimization
      // we nest enum case handling twice
      // so as to ensure less ldr/str are emitted
      // for a base case like (4 * 7) - we dont need unnecessary ldr/str
      // this handles it well
      match &**op1 {
        Expr::Val(v) => program_text += &handle_base_case(v, 0),
        Expr::Operation { op1: _inner1, op2: _inner2, op: _inner_op } => program_text += &generate_assembly_from_ast(&**op1),
      }
      match &**op2 {
        Expr::Val(v) => program_text += &handle_base_case(v, 1),
        Expr::Operation { op1: _inner1, op2: _inner2, op: _inner_op } => {
          program_text += "sub sp, sp, #16\nstr x0, [sp]\n";
          program_text += &generate_assembly_from_ast(&**op2);
          
          // NOTE
          // THE `mov x1, x0` before ldr  is crucial to handle operand precedence
          // IT ENSURES: 35 / 7 stays 35 / 7,
          // not become 7 / 37
          program_text += "mov x1, x0\nldr x0, [sp]\nadd sp, sp, #16\n";
        }
      }
      match op {
        Operator::Add => program_text += "add x0, x0, x1\n",
        Operator::Sub => program_text += "sub x0, x0, x1\n",
        Operator::Mul => program_text += "mul x0, x0, x1\n",
        Operator::Div => program_text += "div x0, x0, x1\n",
        Operator::Rem => program_text += "rem x0, x0, x1\n",
      }
    }
  }
  program_text
}

fn eval(ast: &Expr) -> Result<Value, Error> {
  match ast {
    Expr::Val(v) => Ok(*v),
    Expr::Operation { op1, op2, op } => {
      match op {
        Operator::Add => {
          eval(op1)?.add(eval(op2)?)
        },
        Operator::Sub => {
          eval(op1)?.sub(eval(op2)?)
        },
        Operator::Mul => {
          eval(op1)?.mul(eval(op2)?)
        },
        Operator::Div => {
          eval(op1)?.div(eval(op2)?)
        },
        Operator::Rem => {
          eval(op1)?.rem(eval(op2)?)
        },
      }
    }
  }
}

fn test1() {
  // 5 * (3 + 7)
  let program_ast = Expr::Operation {
    op1: Box::new(
      Expr::Val(Value::Int(5))
    ),
    op2: Box::new(
      Expr::Operation {
        op1: Box::new(
          Expr::Val(Value::Int(3))
        ),
        op2: Box::new(
          Expr::Val(Value::Int(7))
        ),
        op: Operator::Add,
      }
    ),
    op: Operator::Mul,
  };

  let generated_assembly = generate_assembly_from_ast(&program_ast);

  println!("AST:\n{:#?}", program_ast);
  println!("Generated Assembly:\n{}", generated_assembly);
  let start = Instant::now();
  let computed = eval(&program_ast);
  let time = start.elapsed().as_nanos();
  println!("Computed Value: {:#?}", computed);
  println!("Expected Value: {}", 5 * (3 + 7));
  println!("Time for AST compute: {}ns", time);
}

fn test2() {
  // 7 + (7 * (7 + (7 * 7)))
  let program_ast = Expr::Operation {
    op1: Box::new(Expr::Val(Value::Int(7))),
    op2: Box::new(Expr::Operation {
      op1: Box::new(Expr::Val(Value::Int(7))),
      op2: Box::new(Expr::Operation {
        op1: Box::new(Expr::Val(Value::Int(7))),
        op2: Box::new(Expr::Operation {
          op1: Box::new(Expr::Val(Value::Int(7))),
          op2: Box::new(Expr::Val(Value::Int(7))),
          op: Operator::Mul,
        }),
        op: Operator::Add,
      }),
      op: Operator::Mul,
    }),
    op: Operator::Add,
  };

  let generated_assembly = generate_assembly_from_ast(&program_ast);

  println!("AST:\n{:#?}", program_ast);
  let start = Instant::now();
  let computed = eval(&program_ast);
  let time = start.elapsed().as_nanos();
  println!("Computed Value: {:#?}", computed);
  println!("Expected Value: {}", 7 + (7 * (7 + (7 * 7))));
  println!("Time for AST compute: {}ns", time);
}


fn test3() {
  // (80 - 21) * (76 / 7)
  let program_ast = Expr::Operation {
    op1: Box::new(
      Expr::Operation {
        op1: Box::new(
          Expr::Val(Value::Int(80)),
        ),
        op2: Box::new(
          Expr::Val(Value::Int(21)),
        ),
        op: Operator::Sub,
      }
    ),
    op2: Box::new(
      Expr::Operation {
        op1: Box::new(
          Expr::Val(Value::Int(76)),
        ),
        op2: Box::new(
          Expr::Val(Value::Int(7)),
        ),
        op: Operator::Div,
      }
    ),
    op: Operator::Mul,
  };
  
  let generated_assembly = generate_assembly_from_ast(&program_ast);

  println!("AST:\n{:#?}", program_ast);
  println!("Generated Assembly:\n{}", generated_assembly);
  let start = Instant::now();
  let computed = eval(&program_ast);
  let time = start.elapsed().as_nanos();
  println!("Computed Value: {:#?}", computed);
  println!("Expected Value: {}", (80 - 21) * (76 / 7));
  println!("Time for AST compute: {}ns", time);
}

fn main() {
  // ast-to-assembly-generation tests
  test1();
  test2();
  test3();
}

// rustc -O run (Termux, android, redmi 15 5g, snapdragon 6s gen3)
/*

AST:
Operation {
    op1: Val(
        Int(                                    5,                              ),                              ),
    op2: Operation {
        op1: Val(
            Int(                                    3,                              ),
        ),
        op2: Val(
            Int(                                    7,                              ),                              ),
        op: Add,
    },
    op: Mul,                        }                                   Generated Assembly:
mov x0, #5
sub sp, sp, #16
str x0, [sp]                        mov x0, #3                          mov x1, #7                          add x0, x0, x1
mov x1, x0
ldr x0, [sp]
add sp, sp, #16                     mul x0, x0, x1                      
Computed Value: Ok(
    Int(
        50,                             ),                              )                                   Expected Value: 50
Time for AST compute: 573ns
AST:
Operation {                             op1: Val(                               Int(
            7,
        ),
    ),                                  op2: Operation {                        op1: Val(                               Int(
                7,
            ),
        ),                                  op2: Operation {                        op1: Val(
                Int(
                    7,
                ),                              ),                                  op2: Operation {                        op1: Val(
                    Int(
                        7,
                    ),                              ),                                  op2: Val(
                    Int(
                        7,                              ),
                ),
                op: Mul,                        },
            op: Add,                        },                                  op: Mul,                        },
    op: Add,                        }
Computed Value: Ok(                     Int(                                    399,                            ),
)
Expected Value: 399
Time for AST compute: 469ns         AST:
Operation {
    op1: Operation {
        op1: Val(                               Int(                                    80,                             ),
        ),
        op2: Val(
            Int(
                21,                             ),                              ),
        op: Sub,
    },                                  op2: Operation {
        op1: Val(                               Int(
                76,
            ),
        ),                                  op2: Val(
            Int(                                    7,                              ),                              ),
        op: Div,
    },
    op: Mul,                        }
Generated Assembly:
mov x0, #80
mov x1, #21                         sub x0, x0, x1                      sub sp, sp, #16                     str x0, [sp]
mov x0, #76
mov x1, #7
div x0, x0, x1
mov x1, x0                          ldr x0, [sp]                        add sp, sp, #16
mul x0, x0, x1
                                    Computed Value: Ok(
    Int(                                    590,
    ),
)
Expected Value: 590
Time for AST compute: 417ns

*/
