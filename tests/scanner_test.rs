// testing scanner
use mavix::scanner::*;

#[test]
fn handle_one_char_tokens() {
    let source = "(( ))";
    let mut scanner = Scanner::new(&source);
    scanner
        .scan_tokens()
        .expect("should handle one character token");

    assert_eq!(scanner.tokens.len(), 5);
    assert_eq!(scanner.tokens[0].token_type, TokenType::LeftParen);

    println!("{:#?}", scanner.tokens);
}

#[test]
fn handle_two_char_tokens() {
    let source = "! != == >=";
    let mut scanner = Scanner::new(source);
    scanner
        .scan_tokens()
        .expect("should handle two character tokens");

    assert_eq!(scanner.tokens[0].token_type, TokenType::Bang);
    assert_eq!(scanner.tokens[1].token_type, TokenType::BangEqual);
    assert_eq!(scanner.tokens[2].token_type, TokenType::EqualEqual);
    assert_eq!(scanner.tokens[3].token_type, TokenType::GreaterEqual);
    assert_eq!(scanner.tokens[4].token_type, TokenType::Eof);
}

#[test]
fn handle_string_lit() {
    let source = "\"mrinmoy\"";
    let mut scanner = Scanner::new(source);
    scanner
        .scan_tokens()
        .expect("scanning string should succeed");

    assert_eq!(scanner.tokens.len(), 2);
    assert_eq!(scanner.tokens[0].token_type, TokenType::StringLit);
    match scanner.tokens[0].literal.as_ref().unwrap() {
        LiteralValue::StringValue(val) => assert_eq!(val, "mrinmoy"),
        _ => panic!("Incorrect literal type"),
    }

    // print the literal val
    match scanner.tokens[0].literal.as_ref().unwrap() {
        LiteralValue::StringValue(val) => println!("String value: {}", val),
        _ => panic!("Incorrect literal type"),
    }
}
