//! Read the same EBNF as kuai-syntax. Keep grammar notation out of the
//! Tree-sitter emitter and reject undefined references before generating files.
use ebnf::{Node, RegexExtKind, SymbolKind};
use std::collections::BTreeMap;

pub type Rules = BTreeMap<String, Expr>;

#[derive(Debug)]
pub enum Expr {
    Name(String),
    Literal(String),
    Regex(String),
    Seq(Vec<Expr>),
    Choice(Vec<Expr>),
    Optional(Box<Expr>),
    Repeat(Box<Expr>),
    Repeat1(Box<Expr>),
}

fn normalize(node: Node) -> Result<Expr, String> {
    Ok(match node {
        Node::Terminal(s) => Expr::Name(s),
        Node::String(s) => Expr::Literal(s),
        // ebnf preserves the escape layer inside #'...'.
        Node::RegexString(s) => Expr::Regex(s.replace(r"\\", r"\")),
        Node::Group(inner) => return normalize(*inner),
        Node::Optional(inner) | Node::RegexExt(inner, RegexExtKind::Optional) => {
            Expr::Optional(Box::new(normalize(*inner)?))
        }
        Node::Repeat(inner) | Node::RegexExt(inner, RegexExtKind::Repeat0) => {
            Expr::Repeat(Box::new(normalize(*inner)?))
        }
        Node::RegexExt(inner, RegexExtKind::Repeat1) => Expr::Repeat1(Box::new(normalize(*inner)?)),
        Node::Multiple(nodes) => {
            Expr::Seq(nodes.into_iter().map(normalize).collect::<Result<_, _>>()?)
        }
        Node::Symbol(a, SymbolKind::Alternation, b) => {
            let mut arms = vec![normalize(*a)?];
            match normalize(*b)? {
                Expr::Choice(others) => arms.extend(others),
                other => arms.push(other),
            }
            Expr::Choice(arms)
        }
        Node::Symbol(a, SymbolKind::Concatenation, b) => {
            Expr::Seq(vec![normalize(*a)?, normalize(*b)?])
        }
        Node::Unknown => return Err("unknown EBNF node".into()),
    })
}

pub fn parse(input: &str) -> Result<Rules, String> {
    let grammar = ebnf::get_grammar(input).map_err(|e| format!("invalid EBNF: {e}"))?;
    let mut rules = Rules::new();
    for production in grammar.expressions {
        let name = production.lhs;
        if rules
            .insert(name.clone(), normalize(production.rhs)?)
            .is_some()
        {
            return Err(format!("duplicate production {name}"));
        }
    }
    Ok(rules)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_regex_and_rejects_conflicting_rules() {
        let grammar = parse(r"module ::= NUM*; NUM ::= #'\\d+';").unwrap();
        assert!(matches!(&grammar["NUM"], Expr::Regex(r) if r == r"\d+"));
        assert!(parse("module ::= A; module ::= B;").is_err());
        assert!(parse("module ::= A; bad ::= ( ;").is_err());
    }
}
