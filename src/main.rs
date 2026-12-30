// Copyright (C) 2026 Arabior
// SPDX-License-Identifier: GPL-3.0-only

use std::fs;
use std::io;
#[allow(non_camel_case_types)]
#[derive(Debug)]
enum Token {
    // Variable
    Ident,
    Init,
    Function,
    Int(u8), // Integer
    String, // String
    Noth, // ~= nil/None
    Real,  // Real number
    Bool(u8), // Boolean
    Mva, // Memory variable access
    File, // File
    Table, // Table
    Char, // Character
    Uvttu, //Unchecked variable-type table unit (can hold any type)

    // Character
    Open_quot,
    Close_quot,
    Semi_Colon,
    Open_Paren,
    Close_Paren,
    Equal,
    Smallest,
    Tallest,
    Pipe,
    Ampersand,
    Hyphen,
    Anti_Slash,
    Slash,
    Plus,
    Exclamation,
    Asterisk,
    Percent,
    Open_Brace,
    Close_Brace,
    Open_Bracket,
    Close_Bracket,
    Interrogation,

    // Processor
    If,
    Else,
    Elseif,
    While,
    For,
    Loop,
    Match,
    Case,

    // Control
    Continue,
    Break,
    Return,
    Retry,
    Repeat,

    // Built-in functions
    Log,
    Owner_Memory,
    Free,
    Read,
    Write,
    Open,
    Input,
    Resize,
    Error,
    Close,

}

fn lexer(source: &str) -> Vec<(String, Token, usize)>{

    let mut chars = source.chars().peekable();

    let mut stringactived = false;
    let mut invariabledefinition = false;

    let mut list_count: usize = 0;
    let mut tokens: Vec<(String, Token, usize)> = Vec::new();

    fn DefineToken(tokens: &mut Vec<(String, Token, usize)>,
        token_type: Token,
        name: &str,
        list_count: &mut usize,) {

        tokens.push((name.to_string(), token_type, *list_count));
        *list_count+=1;

    }

    while let Some(c) = chars.next() {

        match c {
            c if c.is_ascii_alphabetic() => {
                let mut word = String::new();
                word.push(c);
                let word = loop {
                    match chars.peek() {
                        Some(&n) if n.is_ascii_alphabetic() => {
                            word.push(n);
                            chars.next();
                        }
                        _ => break word,
                    }
                };
                let token_type = match word.as_str() {
                    _ if stringactived => Token::String,
                    "log" => Token::Log,
                    _ => Token::Ident,
                };
                DefineToken(&mut tokens, token_type, &word, &mut list_count);
            }
            ';' => DefineToken(&mut tokens, Token::Semi_Colon, ";", &mut list_count),
            '(' => DefineToken(&mut tokens, Token::Open_Paren, "(", &mut list_count),
            ')' => DefineToken(&mut tokens, Token::Close_Paren, ")", &mut list_count),
            '{' => DefineToken(&mut tokens, Token::Open_Brace, "{", &mut list_count),
            '}' => DefineToken(&mut tokens, Token::Close_Brace, "}", &mut list_count),
            '"' =>{ if stringactived {DefineToken(&mut tokens, Token::Close_quot, "\"", &mut list_count)}else {DefineToken(&mut tokens, Token::Open_quot, "\"", &mut list_count)} stringactived = !stringactived;}
            '[' => DefineToken(&mut tokens, Token::Open_Bracket, "[", &mut list_count),
            ']' => DefineToken(&mut tokens, Token::Close_Bracket, "]", &mut list_count),
            '<' => DefineToken(&mut tokens, Token::Smallest, "<", &mut list_count),
            '>' => DefineToken(&mut tokens, Token::Tallest, ">", &mut list_count),
            _ => {}
        }

    }
    println!("{:?}", tokens);
    return tokens;

}

fn codeGen(){

}

fn main() {
    let source = std::fs::read_to_string("rabbiorob-bootstrap.rbl").unwrap();
    let tokens = lexer(&source);
    codeGen();
}
