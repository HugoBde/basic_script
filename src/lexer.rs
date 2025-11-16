#[derive(Debug, PartialEq)]
pub enum Token {
  // Special tokens
  Illegal,
  EOF,

  Identifier(String),
  Integer(usize),

  AssignOp,

  PlusOp,
  PlusAssignOp,
  SubOp,
  SubAssignOp,
  MulOp,
  MulAssignOp,
  DivOp,
  DivAssignOp,
  NotOp,

  LessThanOp,
  LessEqualOp,
  GreaterThanOp,
  GreaterEqualOp,
  EqualOp,
  NotEqualOp,

  Comma,
  SemiColon,

  LeftParen,
  RightParen,

  LeftBrace,
  RightBrace,

  FunctionKw,
  LetKw,
  ReturnKw,
  IfKw,
  ElseKw,
  TrueKw,
  FalseKw,
}

struct Lexer<'source> {
  source:     &'source [u8],
  source_len: usize,
  pos:        usize,
  next:       usize,
  curr:       u8,
}

impl<'source> Lexer<'source> {
  fn read_char(&mut self) {
    if self.next >= self.source_len {
      self.curr = 0;
    } else {
      self.curr = self.source[self.next];
      self.pos += 1;
      self.next += 1;
    }
  }

  fn read_identifier(&mut self) -> &'source [u8] {
    let start = self.pos;

    while self.peek().is_ascii_alphabetic() || self.peek() == b'_' {
      self.read_char();
    }

    let end = self.pos;

    return &self.source[start..=end];
  }

  fn read_integer(&mut self) -> usize {
    let mut num: usize = (self.curr - b'0') as usize;

    while self.source[self.next].is_ascii_digit() {
      num *= 10;
      num += (self.curr - b'0') as usize;
      self.read_char();
    }

    return num;
  }

  fn skip_whitespace(&mut self) {
    while self.curr.is_ascii_whitespace() {
      self.read_char();
    }
  }

  fn peek(&self) -> u8 {
    if self.next < self.source_len {
      self.source[self.next]
    } else {
      0
    }
  }

  fn next_token(&mut self) -> Token {
    match self.curr {
      b'=' => match self.peek() {
        b'=' => {
          self.read_char();
          Token::EqualOp
        }
        _ => Token::AssignOp,
      },
      b'!' => match self.peek() {
        b'=' => {
          self.read_char();
          Token::NotEqualOp
        }
        _ => Token::NotOp,
      },
      b'+' => match self.peek() {
        b'=' => {
          self.read_char();
          Token::PlusAssignOp
        }
        _ => Token::PlusOp,
      },
      b'-' => match self.peek() {
        b'=' => {
          self.read_char();
          Token::SubAssignOp
        }
        _ => Token::SubOp,
      },
      b'*' => match self.peek() {
        b'=' => {
          self.read_char();
          Token::MulAssignOp
        }
        _ => Token::MulOp,
      },
      b'/' => match self.peek() {
        b'=' => {
          self.read_char();
          Token::DivAssignOp
        }
        _ => Token::DivOp,
      },
      b'>' => match self.peek() {
        b'=' => {
          self.read_char();
          Token::GreaterEqualOp
        }
        _ => Token::GreaterThanOp,
      },
      b'<' => match self.peek() {
        b'=' => {
          self.read_char();
          Token::LessEqualOp
        }
        _ => Token::LessThanOp,
      },
      b',' => Token::Comma,
      b';' => Token::SemiColon,
      b'(' => Token::LeftParen,
      b')' => Token::RightParen,
      b'{' => Token::LeftBrace,
      b'}' => Token::RightBrace,
      b'a'..=b'z' | b'A'..=b'Z' => match self.read_identifier() {
        b"fn" => Token::FunctionKw,
        b"return" => Token::ReturnKw,
        b"let" => Token::LetKw,
        b"true" => Token::TrueKw,
        b"false" => Token::FalseKw,
        b"if" => Token::IfKw,
        b"else" => Token::ElseKw,
        ident => Token::Identifier(String::from_utf8_lossy(ident).to_string()),
      },
      b'0'..=b'9' => Token::Integer(self.read_integer()),
      _ => Token::Illegal,
    }
  }
}

pub fn tokenize<'source>(source: &'source [u8]) -> Vec<Token> {
  if source.len() == 0 {
    return vec![Token::EOF];
  }

  let mut lexer = Lexer {
    source,
    source_len: source.len(),
    pos: 0,
    next: 1,
    curr: source[0],
  };

  let mut tokens = vec![];

  while lexer.curr != 0 {
    tokens.push(lexer.next_token());
    lexer.read_char();
    lexer.skip_whitespace();
  }

  tokens.push(Token::EOF);

  tokens
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn empty_code() {
    let code = b"";
    let tokens = tokenize(code);

    let expected_tokens = vec![Token::EOF];

    assert_eq!(tokens, expected_tokens,);
  }

  #[test]
  fn all_the_operators() {
    let source = br#"= 
+
+=
-
-=
*
*=
/
/=
<
<=
>
>=
!
!=
==
"#;

    let expected_tokens = vec![
      Token::AssignOp,
      Token::PlusOp,
      Token::PlusAssignOp,
      Token::SubOp,
      Token::SubAssignOp,
      Token::MulOp,
      Token::MulAssignOp,
      Token::DivOp,
      Token::DivAssignOp,
      Token::LessThanOp,
      Token::LessEqualOp,
      Token::GreaterThanOp,
      Token::GreaterEqualOp,
      Token::NotOp,
      Token::NotEqualOp,
      Token::EqualOp,
      Token::EOF,
    ];

    let tokens = tokenize(source);

    assert_eq!(tokens, expected_tokens);
  }

  #[test]
  fn all_the_keywords() {
    let code = b"fn let return if else true false my_identifier";

    let tokens = tokenize(code);

    let expected_tokens = vec![
      Token::FunctionKw,
      Token::LetKw,
      Token::ReturnKw,
      Token::IfKw,
      Token::ElseKw,
      Token::TrueKw,
      Token::FalseKw,
      Token::Identifier(String::from("my_identifier")),
      Token::EOF,
    ];

    assert_eq!(tokens, expected_tokens,);
  }

  #[test]
  fn function_call_and_more_operators() {
    let code = br#"fn my_function() {
        let add = fn (a, b) {
          return a + b;
        };
        let c = add(3, 2);
        return c * 2 / 4 - 3;
      }"#;

    let expected_tokens = vec![
      Token::FunctionKw,
      Token::Identifier(String::from("my_function")),
      Token::LeftParen,
      Token::RightParen,
      Token::LeftBrace,
      Token::LetKw,
      Token::Identifier(String::from("add")),
      Token::AssignOp,
      Token::FunctionKw,
      Token::LeftParen,
      Token::Identifier(String::from("a")),
      Token::Comma,
      Token::Identifier(String::from("b")),
      Token::RightParen,
      Token::LeftBrace,
      Token::ReturnKw,
      Token::Identifier(String::from("a")),
      Token::PlusOp,
      Token::Identifier(String::from("b")),
      Token::SemiColon,
      Token::RightBrace,
      Token::SemiColon,
      Token::LetKw,
      Token::Identifier(String::from("c")),
      Token::AssignOp,
      Token::Identifier(String::from("add")),
      Token::LeftParen,
      Token::Integer(3),
      Token::Comma,
      Token::Integer(2),
      Token::RightParen,
      Token::SemiColon,
      Token::ReturnKw,
      Token::Identifier(String::from("c")),
      Token::MulOp,
      Token::Integer(2),
      Token::DivOp,
      Token::Integer(4),
      Token::SubOp,
      Token::Integer(3),
      Token::SemiColon,
      Token::RightBrace,
      Token::EOF,
    ];

    let tokens = tokenize(code);

    assert_eq!(tokens, expected_tokens,);
  }
}
