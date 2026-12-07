// testing scanner
use mavix::scanner::*;

#[test]
fn handle_one_char_tokens() {
    let source = "(( ))";
    let mut scanner = Scanner::new(&source);
    scanner.scan_tokens().expect("scanning should succeed");

    assert_eq!(scanner.tokens.len(), 5);
    assert_eq!(scanner.tokens[0].token_type, TokenType::LeftParen);

    println!("{:#?}", scanner.tokens);
}
