use crate::{
    ast::{BinPat, ConsPat, ErrorPat, IntPat, ListPat, ParenPat, Pat, StrPat, WildPat},
    parse::{Parser, Token, binary},
};

pub fn is_pat(token: Token) -> bool {
    matches!(
        token,
        Token::Int(..)
            | Token::Str(..)
            | Token::Ident(..)
            | Token::Under
            | Token::LParen
            | Token::LBracket,
    )
}

pub fn pat(parser: &mut Parser<'_>, allow_cons: bool) -> Pat {
    bin_pat(parser, allow_cons)
}

pub fn bin_pat(parser: &mut Parser<'_>, allow_cons: bool) -> Pat {
    binary(
        parser,
        |parser| term_pat(parser, allow_cons),
        |op, lhs, rhs| {
            Pat::Bin(BinPat {
                span: lhs.span().join(rhs.span()),
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            })
        },
    )
}

pub fn term_pat(parser: &mut Parser<'_>, allow_cons: bool) -> Pat {
    match parser.peek() {
        Token::Str(str) => str_pat(parser, str),
        Token::Int(int) => int_pat(parser, int),
        Token::Ident(..) => cons_pat(parser, allow_cons),
        Token::Under => wild_pat(parser),
        Token::LParen => paren_pat(parser),
        Token::LBracket => list_pat(parser),

        _ => {
            let span = parser.expected("pattern");
            Pat::Error(ErrorPat { span })
        }
    }
}

pub fn paren_pat(parser: &mut Parser<'_>) -> Pat {
    let start = parser.expect(Token::LParen);

    let pat = pat(parser, true);
    let end = parser.expect(Token::RParen);

    Pat::Paren(ParenPat {
        pat:  Box::new(pat),
        span: start.join(end),
    })
}

pub fn str_pat(parser: &mut Parser<'_>, str: String) -> Pat {
    let span = parser.consume();

    Pat::Str(StrPat { str, span })
}

pub fn int_pat(parser: &mut Parser<'_>, int: i64) -> Pat {
    let span = parser.consume();

    Pat::Int(IntPat { int, span })
}

pub fn cons_pat(parser: &mut Parser<'_>, allow_cons: bool) -> Pat {
    let span = parser.span();

    let Some(mut var) = parser.expect_ident() else {
        return Pat::Error(ErrorPat { span });
    };

    let mut path = Vec::new();

    while parser.peek() == Token::Dot && allow_cons {
        parser.expect(Token::Dot);

        match parser.expect_ident() {
            Some(ident) => {
                path.push(var);
                var = ident;
            }

            None => {
                return Pat::Error(ErrorPat { span });
            }
        }
    }

    let mut args = Vec::new();

    while is_pat(parser.peek()) && allow_cons {
        args.push(term_pat(parser, false));
    }

    Pat::Cons(ConsPat {
        path,
        var,
        args,
        span,
    })
}

pub fn wild_pat(parser: &mut Parser<'_>) -> Pat {
    let span = parser.expect(Token::Under);

    Pat::Wild(WildPat { span })
}

pub fn list_pat(parser: &mut Parser<'_>) -> Pat {
    let start = parser.expect(Token::LBracket);
    let end = parser.expect(Token::RBracket);

    Pat::List(ListPat {
        span: start.join(end),
    })
}
