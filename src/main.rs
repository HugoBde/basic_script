use std::io::stdin;

use basic_script::lang::grammar;
use basic_script::repl::REPL;
use lalrpop_util::ParseError;

fn main() {
  let parser = grammar::StatementParser::new();
  let mut buf = String::new();
  let mut repl = REPL::new();

  loop {
    stdin().read_line(&mut buf).unwrap();
    let res = parser.parse(&buf);
    match res {
      Ok(statement) => {
        if let Err(e) = statement.execute(&mut repl) {
          println!("EXECUTION ERROR {e}");
        }
        buf.clear();
      }
      Err(ParseError::UnrecognizedEof { .. }) => {} // continue with appending
      Err(e) => {
        println!("PARSING ERROR {e}: {buf}");
        buf.clear();
      }
    }
  }
}
