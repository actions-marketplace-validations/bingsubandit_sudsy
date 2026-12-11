//! JSON rules on values: the opt-in `unsafe-numbers`.
//!
//! concept: number-precision

use crate::generated::{Literal, kind};
use core_rules::RuleContext;
use core_rules::rule;
use core_syntax::SyntaxNode;
use core_syntax::ast::AstNode;

rule! {
    pub UnsafeNumbers {
        id: "unsafe-numbers",
        category: Suspicious,
        default: Warn,
        description: "Reports a number that a double-precision parser (JavaScript and most JSON libraries) \
                  cannot hold exactly: an integer beyond 2^53 - 1, a value that overflows to infinity, \
                  or one that underflows to zero or is subnormal.",
        why: "JSON allows any number of digits, but most parsers read numbers as 64-bit floating \
                  point. A large integer such as an id then changes silently (`12345678901234567890` \
                  becomes `12345678901234567000`), and `1e999` becomes infinity, so the receiver sees \
                  a different value from the one that was written.\n\
                  To fix, write the value as a string.",
        example: "{ \"id\": 12345678901234567890, \"x\": 1e999 }   // both reported",
        kinds: &[kind::LITERAL],
    }

    fn check(&self, node: &SyntaxNode, ctx: &mut RuleContext<'_>) {
        let Some(token) = Literal::cast(node.clone()).and_then(|l| l.value()) else {
            return;
        };
        if token.kind() != kind::NUMBER {
            return;
        }
        if let Some(reason) = core_rules::number_precision::unsafe_reason(token.text()) {
            ctx.report(
                token.text_range(),
                format!("number `{}` {reason}", token.text()),
            );
        }
    }
}
