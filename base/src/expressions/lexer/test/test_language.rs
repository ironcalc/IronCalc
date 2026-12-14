#![allow(clippy::unwrap_used)]

use crate::{
    expressions::{
        lexer::{Lexer, LexerMode},
        token::{Error, OpSum, TokenType},
    },
    language::get_language,
    locale::get_default_locale,
};

fn new_language_lexer<'a>(formula: &str, language: &str) -> Lexer<'a> {
    let locale = get_default_locale();
    let language = get_language(language).unwrap();
    Lexer::new(formula, LexerMode::A1, locale, language)
}

// Spanish

#[test]
fn test_verdadero_falso() {
    let mut lx = new_language_lexer("IF(A1, VERDADERO, FALSO)", "es");
    assert_eq!(lx.next_token(), TokenType::Ident("IF".to_string()));
    assert_eq!(lx.next_token(), TokenType::LeftParenthesis);
    assert!(matches!(lx.next_token(), TokenType::Reference { .. }));
    assert_eq!(lx.next_token(), TokenType::Comma);
    assert_eq!(lx.next_token(), TokenType::Boolean(true));
    assert_eq!(lx.next_token(), TokenType::Comma);
    assert_eq!(lx.next_token(), TokenType::Boolean(false));
    assert_eq!(lx.next_token(), TokenType::RightParenthesis);
    assert_eq!(lx.next_token(), TokenType::EOF);
}

#[test]
fn test_spanish_errors_ref() {
    let mut lx = new_language_lexer("#¡REF!", "es");
    assert_eq!(lx.next_token(), TokenType::Error(Error::REF));
    assert_eq!(lx.next_token(), TokenType::EOF);
}

// German

#[test]
fn test_wahr_falsch() {
    let mut lx = new_language_lexer("IF(A1, WAHR, FALSCH)", "de");
    assert_eq!(lx.next_token(), TokenType::Ident("IF".to_string()));
    assert_eq!(lx.next_token(), TokenType::LeftParenthesis);
    assert!(matches!(lx.next_token(), TokenType::Reference { .. }));
    assert_eq!(lx.next_token(), TokenType::Comma);
    assert_eq!(lx.next_token(), TokenType::Boolean(true));
    assert_eq!(lx.next_token(), TokenType::Comma);
    assert_eq!(lx.next_token(), TokenType::Boolean(false));
    assert_eq!(lx.next_token(), TokenType::RightParenthesis);
    assert_eq!(lx.next_token(), TokenType::EOF);
}

#[test]
fn test_german_errors_ref() {
    let mut lx = new_language_lexer("#BEZUG!", "de");
    assert_eq!(lx.next_token(), TokenType::Error(Error::REF));
    assert_eq!(lx.next_token(), TokenType::EOF);
}

// French

#[test]
fn test_vrai_faux() {
    let mut lx = new_language_lexer("IF(A1, VRAI, FAUX)", "fr");
    assert_eq!(lx.next_token(), TokenType::Ident("IF".to_string()));
    assert_eq!(lx.next_token(), TokenType::LeftParenthesis);
    assert!(matches!(lx.next_token(), TokenType::Reference { .. }));
    assert_eq!(lx.next_token(), TokenType::Comma);
    assert_eq!(lx.next_token(), TokenType::Boolean(true));
    assert_eq!(lx.next_token(), TokenType::Comma);
    assert_eq!(lx.next_token(), TokenType::Boolean(false));
    assert_eq!(lx.next_token(), TokenType::RightParenthesis);
    assert_eq!(lx.next_token(), TokenType::EOF);
}

#[test]
fn test_french_errors_ref() {
    let mut lx = new_language_lexer("#REF!", "fr");
    assert_eq!(lx.next_token(), TokenType::Error(Error::REF));
    assert_eq!(lx.next_token(), TokenType::EOF);
}

// English with errors

#[test]
fn test_english_with_spanish_words() {
    let mut lx = new_language_lexer("IF(A1, VERDADERO, FALSO)", "en");
    assert_eq!(lx.next_token(), TokenType::Ident("IF".to_string()));
    assert_eq!(lx.next_token(), TokenType::LeftParenthesis);
    assert!(matches!(lx.next_token(), TokenType::Reference { .. }));
    assert_eq!(lx.next_token(), TokenType::Comma);
    assert_eq!(lx.next_token(), TokenType::Ident("VERDADERO".to_string()));
    assert_eq!(lx.next_token(), TokenType::Comma);
    assert_eq!(lx.next_token(), TokenType::Ident("FALSO".to_string()));
    assert_eq!(lx.next_token(), TokenType::RightParenthesis);
    assert_eq!(lx.next_token(), TokenType::EOF);
}

// Error literals are case-insensitive, like booleans and function names

#[test]
fn test_errors_any_case() {
    for id in ["en", "es", "fr", "de", "it"] {
        let language = get_language(id).unwrap();
        let errors = &language.errors;
        let all = [
            (&errors.r#ref, Error::REF),
            (&errors.name, Error::NAME),
            (&errors.value, Error::VALUE),
            (&errors.div, Error::DIV),
            (&errors.na, Error::NA),
            (&errors.num, Error::NUM),
            (&errors.error, Error::ERROR),
            (&errors.nimpl, Error::NIMPL),
            (&errors.spill, Error::SPILL),
            (&errors.calc, Error::CALC),
            (&errors.null, Error::NULL),
            (&errors.circ, Error::CIRC),
        ];
        for (text, error) in all {
            for formula in [text.to_lowercase(), text.to_uppercase()] {
                let formula = format!("{formula}+1");
                let mut lx = new_language_lexer(&formula, id);
                assert_eq!(
                    lx.next_token(),
                    TokenType::Error(error.clone()),
                    "{id}: {formula}"
                );
                assert_eq!(
                    lx.next_token(),
                    TokenType::Addition(OpSum::Add),
                    "{id}: {formula}"
                );
            }
        }
    }
}

#[test]
fn test_errors_mixed_case() {
    let mut lx = new_language_lexer("#Ref!", "en");
    assert_eq!(lx.next_token(), TokenType::Error(Error::REF));
    assert_eq!(lx.next_token(), TokenType::EOF);
    let mut lx = new_language_lexer("#n/A", "en");
    assert_eq!(lx.next_token(), TokenType::Error(Error::NA));
    assert_eq!(lx.next_token(), TokenType::EOF);
}

#[test]
fn test_lowercase_spill_still_spill() {
    // `A1#` is the spill operator, whatever follows
    let mut lx = new_language_lexer("A1#+1", "en");
    assert!(matches!(lx.next_token(), TokenType::Reference { .. }));
    assert_eq!(lx.next_token(), TokenType::Spill);
    assert_eq!(lx.next_token(), TokenType::Addition(OpSum::Add));
}
