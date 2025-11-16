use crate::repl::REPL;

#[derive(Debug)]
pub enum Statement {
  LetStatement {
    ident: String,
    expr:  Option<Box<Expr>>,
  },
  ConstStatement {
    ident: String,
    expr:  Box<Expr>,
  },
  Expression(Box<Expr>),
  FunctionDecl {
    name:       String,
    args:       Vec<String>,
    statements: Vec<Statement>,
  },
  Return(Option<Box<Expr>>),
}

impl Statement {
  pub fn execute(&self, repl: &mut REPL) -> Result<(), String> {
    match self {
      Self::LetStatement { ident, expr } => {
        let value = expr.as_ref().map_or(Ok(0), |expr| expr.evaluate(repl))?;

        let stack_frame = repl.stack.last_mut();

        if stack_frame.as_ref().unwrap().contains_key(ident) {
          return Err(format!("Reallocation of variable \"{ident}\""));
        }

        stack_frame.unwrap().insert(ident.clone(), value);
        println!("{ident} = {value}");
      }
      Self::ConstStatement { ident, expr } => {
        let value = expr.evaluate(repl)?;

        let stack_frame = repl.stack.last_mut();

        if stack_frame.as_ref().unwrap().contains_key(ident) {
          return Err(format!("Reallocation of variable \"{ident}\""));
        }

        stack_frame.unwrap().insert(ident.clone(), value);
        println!("{ident} = {value}");
      }
      Self::Expression(expr) => {
        let value = expr.evaluate(repl)?;
        println!("{value}");
      }
      _ => unimplemented!(),
    };
    Ok(())
  }
}

#[derive(Debug)]
pub enum Expr {
  Number(isize),
  Identifier(String),
  Op(Box<Expr>, Opcode, Box<Expr>),
}

impl Expr {
  fn evaluate(&self, repl: &REPL) -> Result<isize, String> {
    match self {
      Self::Number(n) => Ok(n.clone()),
      Self::Identifier(ident) => {
        if let Some(value) = repl.stack.last().unwrap().get(ident) {
          Ok(value.clone())
        } else {
          Err(String::from("Unknown identifier {ident}"))
        }
      }
      Self::Op(e1, opcode, e2) => {
        let v1 = e1.evaluate(repl)?;
        let v2 = e2.evaluate(repl)?;
        match opcode {
          Opcode::Add => Ok(v1 + v2),
          Opcode::Sub => Ok(v1 - v2),
          Opcode::Mul => Ok(v1 * v2),
          Opcode::Div => Ok(v1 / v2),
        }
      }
    }
  }
}

#[derive(Debug)]
pub enum Opcode {
  Add,
  Sub,
  Mul,
  Div,
}
