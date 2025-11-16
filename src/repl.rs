use std::collections::HashMap;

pub struct REPL {
  pub stack: Vec<HashMap<String, isize>>,
}

impl REPL {
  pub fn new() -> REPL {
    REPL {
      stack: vec![HashMap::new()],
    }
  }
}
