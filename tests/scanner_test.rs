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

    // println!("{:#?}", scanner.tokens);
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
    // match scanner.tokens[0].literal.as_ref().unwrap() {
    //     LiteralValue::StringValue(val) => println!("String value: {}", val),
    //     _ => panic!("Incorrect literal type"),
    // }
}

#[test]
fn handle_numbers() {
    let source = "123.2356\n4\n6";
    let mut scanner = Scanner::new(source);
    scanner.scan_tokens().unwrap();

    for token in &scanner.tokens {
        println!("{:?}", token.token_type);
    }

    assert_eq!(scanner.tokens.len(), 4);
    for i in 0..3 {
        assert_eq!(scanner.tokens[i].token_type, TokenType::Number);
    }

    match scanner.tokens[0].literal {
        Some(LiteralValue::FValue(val)) => assert_eq!(val, 123.2356),
        _ => panic!("Incorrect literal type"),
    }
    match scanner.tokens[1].literal {
        Some(LiteralValue::FValue(val)) => assert_eq!(val, 4.0),
        _ => panic!("Incorrect literal type"),
    }
    match scanner.tokens[2].literal {
        Some(LiteralValue::FValue(val)) => assert_eq!(val, 6.0),
        _ => panic!("Incorrect literal type"),
    }
}

#[test]
fn get_identifier() {
    let source = "this_is_a_test = 32;";
    let mut scanner = Scanner::new(source);
    scanner.scan_tokens().unwrap();

    for token in &scanner.tokens {
        println!("{:?}", token.token_type);
    }
    assert_eq!(scanner.tokens.len(), 5);

    assert_eq!(scanner.tokens[0].token_type, TokenType::Identifier);
    assert_eq!(scanner.tokens[1].token_type, TokenType::Equal);
    assert_eq!(scanner.tokens[2].token_type, TokenType::Number);
    assert_eq!(scanner.tokens[3].token_type, TokenType::Semicolon);
    assert_eq!(scanner.tokens[4].token_type, TokenType::Eof);
}

#[test]
fn get_keywords() {
    let source = "var this_is_var = 12;\nwhile true { print 3 };";
    let mut scanner = Scanner::new(source);
    scanner.scan_tokens().unwrap();

    for token in &scanner.tokens {
        println!("{:?}", token.token_type);
    }

    assert_eq!(scanner.tokens.len(), 13);
    assert_eq!(scanner.tokens[0].token_type, TokenType::Var);
    assert_eq!(scanner.tokens[1].token_type, TokenType::Identifier);
    assert_eq!(scanner.tokens[2].token_type, TokenType::Equal);
    assert_eq!(scanner.tokens[3].token_type, TokenType::Number);
    assert_eq!(scanner.tokens[4].token_type, TokenType::Semicolon);
    assert_eq!(scanner.tokens[5].token_type, TokenType::While);
    assert_eq!(scanner.tokens[6].token_type, TokenType::True);
    assert_eq!(scanner.tokens[7].token_type, TokenType::LeftBrace);
    assert_eq!(scanner.tokens[8].token_type, TokenType::Print);
    assert_eq!(scanner.tokens[9].token_type, TokenType::Number);
    assert_eq!(scanner.tokens[10].token_type, TokenType::RightBrace);
    assert_eq!(scanner.tokens[11].token_type, TokenType::Semicolon);
    assert_eq!(scanner.tokens[12].token_type, TokenType::Eof);
}
