//! Layouts of rustfmt that the shared shapes reproduce for Rust (each expected text is rustfmt's).

/// Formats with every check of the shared helper (round trip, meaning, idempotency).
#[track_caller]
fn check(input: &str, expected: &str) {
    let out = provider_api::format_testing::assert_formats(lang_rust::provider(), "a.rs", input);
    assert_eq!(out, expected);
}

/// shared: shapes::braced_arrow `head_group`, binary_chain: a guard that does not fit goes below
/// the pattern and the arm's brace on a line of its own
#[test]
fn a_guard_that_does_not_fit_goes_below_the_pattern() {
    check(
        "fn guard() {\n    match question {\n        Choice { criteria, .. }\n            if !(1..=255).contains(&criteria.len()) && sssssssssssssssssssssssssssssssssssssssssssssss =>\n        {\n            return 1;\n        }\n        _ => {}\n    }\n}\n",
        "fn guard() {\n    match question {\n        Choice { criteria, .. }\n            if !(1..=255).contains(&criteria.len())\n                && sssssssssssssssssssssssssssssssssssssssssssssss =>\n        {\n            return 1;\n        }\n        _ => {}\n    }\n}\n",
    );
}

/// shared: assignment layout, the `else` of a let-else on its own line after a multi-line init
#[test]
fn a_let_else_with_a_moved_init_puts_else_on_its_own_line() {
    check(
        "fn f() {\n    let Some(value) = compute_the_value_of_something(first_argument_here, second_argument_here, third_arg) else {\n        return;\n    };\n}\n",
        "fn f() {\n    let Some(value) =\n        compute_the_value_of_something(first_argument_here, second_argument_here, third_arg)\n    else {\n        return;\n    };\n}\n",
    );
}

/// shared: binary_chain `break_kinds`, a let chain breaks before every `&&`
#[test]
fn a_let_chain_breaks_at_each_operator() {
    check(
        "fn f() {\n    if let Some(a) = first_option_value_here && let Some(b) = second_option_value_here && a.is_valid_enough(b) {\n        run();\n    }\n}\n",
        "fn f() {\n    if let Some(a) = first_option_value_here\n        && let Some(b) = second_option_value_here\n        && a.is_valid_enough(b)\n    {\n        run();\n    }\n}\n",
    );
}

/// shared: fill of short or-pattern alternatives
#[test]
fn short_or_alternatives_fill_the_line() {
    check(
        "fn f() {\n    match x {\n        aaa | bbb | ccc | ddd | eee | fff | ggg | hhh | iii | jjj | kkk | lll | mmm | nnn | ooo | ppp | qqq | rrr => 1,\n    }\n}\n",
        "fn f() {\n    match x {\n        aaa | bbb | ccc | ddd | eee | fff | ggg | hhh | iii | jjj | kkk | lll | mmm | nnn | ooo\n        | ppp | qqq | rrr => 1,\n    }\n}\n",
    );
}

/// shared: bracket_list `sole_calls`, a sole call hugs when its last argument is a block closure
#[test]
fn a_sole_method_call_hugs_its_block_closure() {
    check(
        "fn f() {\n    items.iter().for_each(|item| { item.process(); item.finish(); });\n}\n",
        "fn f() {\n    items.iter().for_each(|item| {\n        item.process();\n        item.finish();\n    });\n}\n",
    );
}

/// shared: declaration annotation blank, a blank line after an attribute stays
#[test]
fn a_blank_line_after_an_attribute_stays() {
    check(
        "#[derive(Debug)]\n\nstruct A {\n    a: u8,\n}\n",
        "#[derive(Debug)]\n\nstruct A {\n    a: u8,\n}\n",
    );
}

/// shared: comments `continue_trailing`, a comment line under a trailing comment in its column
/// continues it
#[test]
fn a_comment_under_a_trailing_comment_continues_it() {
    check(
        "fn f() {\n    let x = 1; // first part\n               // second part\n}\n",
        "fn f() {\n    let x = 1; // first part\n               // second part\n}\n",
    );
}

/// shared: bracket_list `rest_inline`, the fields of a pattern with `..` stay on one line inside
/// broken braces when they fit `struct_lit_width`
#[test]
fn a_pattern_with_dots_keeps_its_fields_on_one_line() {
    check(
        "fn f() {\n    match x {\n        EngineEvent::HookFinished { job_id, outcome, .. } => 1,\n        Foo { aaaaaaaa, bbbbbbbbbbb, .. } => 2,\n    }\n}\n",
        "fn f() {\n    match x {\n        EngineEvent::HookFinished {\n            job_id, outcome, ..\n        } => 1,\n        Foo {\n            aaaaaaaa,\n            bbbbbbbbbbb,\n            ..\n        } => 2,\n    }\n}\n",
    );
}

/// shared: braced_arrow, a block arm after a guard that moved below the pattern takes no `,`
#[test]
fn a_block_arm_after_a_broken_guard_takes_no_comma() {
    check(
        "fn f() {\n    match q {\n        Choice\n            if aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa && ssssssssssssssssssssssssssssssssssssssssssssssss =>\n        {\n            foo();\n        }\n    }\n}\n",
        "fn f() {\n    match q {\n        Choice\n            if aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n                && ssssssssssssssssssssssssssssssssssssssssssssssss =>\n        {\n            foo();\n        }\n    }\n}\n",
    );
}

/// shared: core-format bracket_list HugKinds root_width
#[test]
fn a_sole_chain_argument_of_a_macro_wider_than_the_call_width_is_not_hugged() {
    check(
        "fn f() {\n    assert!(some_object.some_method_with_long_name(first_argument).another_method_name().third_method_name());\n}\n",
        "fn f() {\n    assert!(some_object\n        .some_method_with_long_name(first_argument)\n        .another_method_name()\n        .third_method_name());\n}\n",
    );
}

/// shared: core-format arrow with_statement
#[test]
fn an_if_else_in_a_wrapped_closure_body_is_a_statement() {
    check(
        "fn f() {\n    let handler = move |request: Request| if request.is_authenticated() { process_the_request(request) } else { reject_the_request(request) };\n}\n",
        "fn f() {\n    let handler = move |request: Request| {\n        if request.is_authenticated() {\n            process_the_request(request)\n        } else {\n            reject_the_request(request)\n        }\n    };\n}\n",
    );
}

/// shared: core-format compound conditional_chain
#[test]
fn a_binary_condition_that_breaks_puts_the_brace_below() {
    check(
        "fn f() {\n    if first_condition_is_quite_long(argument) && second_condition_is_quite_long(argument) && third(x) {\n        body();\n    }\n}\n",
        "fn f() {\n    if first_condition_is_quite_long(argument)\n        && second_condition_is_quite_long(argument)\n        && third(x)\n    {\n        body();\n    }\n}\n",
    );
}

/// shared: core-format fill reserve
#[test]
fn an_or_pattern_with_a_comment_and_reserved_columns_breaks_per_alternative() {
    check(
        "fn f() {\n    match x {\n        Aaaaaaaaaaaaaaaaaaaa | Bbbbbbbbbbbbbbbbbbbbbbbbb | Cccccccccccccccccccccccc | Dddddddddddddd => 1,\n        _ => 2,\n    }\n}\n",
        "fn f() {\n    match x {\n        Aaaaaaaaaaaaaaaaaaaa\n        | Bbbbbbbbbbbbbbbbbbbbbbbbb\n        | Cccccccccccccccccccccccc\n        | Dddddddddddddd => 1,\n        _ => 2,\n    }\n}\n",
    );
}

/// shared: lang-rust SKIP_ATTRS
#[test]
fn rustfmt_skip_keeps_an_item_as_written() {
    check(
        "#[rustfmt::skip]\nfn f() { let  x  =  1 ; }\nfn g() { let  x  =  1 ; }\n",
        "#[rustfmt::skip]\nfn f() { let  x  =  1 ; }\nfn g() {\n    let x = 1;\n}\n",
    );
}

/// shared: lang-rust format.rules `::` rows
#[test]
fn a_path_after_a_keyword_keeps_its_leading_colons_spaced() {
    check(
        "fn f() { let a = <T as ::core::default::Default>::default(); let b = match x { _ => ::std::mem::take(&mut y) }; }\n",
        "fn f() {\n    let a = <T as ::core::default::Default>::default();\n    let b = match x {\n        _ => ::std::mem::take(&mut y),\n    };\n}\n",
    );
}

/// shared: lang-rust variant list sibling rule
#[test]
fn a_variant_with_a_doc_comment_is_judged_alone() {
    check(
        "enum E {\n    /// d\n    A { a: usize },\n    /// d\n    B { width: u32, height: u32, wh: usize, pc: usize },\n}\nenum F {\n    A { a: usize },\n    B { width: u32, height: u32, wh: usize, pc: usize },\n}\n",
        "enum E {\n    /// d\n    A { a: usize },\n    /// d\n    B {\n        width: u32,\n        height: u32,\n        wh: usize,\n        pc: usize,\n    },\n}\nenum F {\n    A {\n        a: usize,\n    },\n    B {\n        width: u32,\n        height: u32,\n        wh: usize,\n        pc: usize,\n    },\n}\n",
    );
}

/// shared: lang-rust verbatim [x; n] with comments
#[test]
fn a_vec_repeat_with_comments_is_kept() {
    check(
        "fn f() { let v = vec![0u8; /* n */ 4]; }\n",
        "fn f() {\n    let v = vec![0u8; /* n */ 4];\n}\n",
    );
}

/// shared: core-format printer prefer_run snug
#[test]
fn a_hugged_closure_first_line_keeps_room_for_its_closer() {
    check(
        "fn f() {\n    let file = cloth_file(&settings.game_romfs, Some(&settings), maaaaaaaaaaaaaaa).ok_or_else(|| {\n        Error(format!(\"{}: the game has no cloth for this model\", crate::project::model_name(model)))\n    })?;\n}\n",
        "fn f() {\n    let file =\n        cloth_file(&settings.game_romfs, Some(&settings), maaaaaaaaaaaaaaa).ok_or_else(|| {\n            Error(format!(\n                \"{}: the game has no cloth for this model\",\n                crate::project::model_name(model)\n            ))\n        })?;\n}\n",
    );
}

/// shared: core-format arrow keep_block
#[test]
fn a_closure_with_a_return_type_keeps_a_one_expression_block_on_a_line() {
    check(
        "fn f() {\n    let a = |x: u8| -> u8 { x + 1 };\n    let b = |x: u8| -> u8 { let y = x; y + 1 };\n    let c = |x: u8| -> u8 { match x {} };\n    let d = |x: u8| -> u8 { if x > 1 { 1 } else { 2 } };\n}\n",
        "fn f() {\n    let a = |x: u8| -> u8 { x + 1 };\n    let b = |x: u8| -> u8 {\n        let y = x;\n        y + 1\n    };\n    let c = |x: u8| -> u8 { match x {} };\n    let d = |x: u8| -> u8 {\n        if x > 1 {\n            1\n        } else {\n            2\n        }\n    };\n}\n",
    );
}

/// shared: core-format bracket_list rest_inline
#[test]
fn a_rest_pattern_counts_its_dots_in_the_one_line_width() {
    check(
        "fn f() {\n    let S { a, b, .. } = x;\n    let S { job_id, outcom, .. } = x;\n    let S { job_id, outcome, .. } = x;\n}\n",
        "fn f() {\n    let S { a, b, .. } = x;\n    let S { job_id, outcom, .. } = x;\n    let S {\n        job_id, outcome, ..\n    } = x;\n}\n",
    );
}

/// shared: lang-rust format.rules
#[test]
fn a_macro_rules_with_parentheses_keeps_its_name_against_them() {
    check(
        "macro_rules! a(\n    () => { 1 };\n);\n",
        "macro_rules! a(\n    () => { 1 };\n);\n",
    );
}

/// shared: lang-rust format.rules
#[test]
fn a_negative_literal_in_a_range_pattern_has_no_blank() {
    check(
        "fn f() { match x { ..=-5 => 1, -3..=-1 => 2, i128::MIN..=-151 | 151..=200 => 3, _ => 4 } }\n",
        "fn f() {\n    match x {\n        ..=-5 => 1,\n        -3..=-1 => 2,\n        i128::MIN..=-151 | 151..=200 => 3,\n        _ => 4,\n    }\n}\n",
    );
}

/// shared: core-format assignment BelowIfFits fits_alone
#[test]
fn a_type_alias_moves_its_value_below_before_breaking_its_generics() {
    check(
        "pub type FxIndexMap<K, V> = indexmap::IndexMap<K, V, std::hash::BuildHasherDefault<rustc_hash::FxHasher>>;\n",
        "pub type FxIndexMap<K, V> =\n    indexmap::IndexMap<K, V, std::hash::BuildHasherDefault<rustc_hash::FxHasher>>;\n",
    );
}

/// shared: core-format signature generics
#[test]
fn generics_that_break_take_the_parameters_with_them() {
    check(
        "pub fn run_scenes<SR: Clone + PartialEq + Debug + 'static, SN: Clone + PartialEq + Debug + 'static>(width: usize) {\n    a();\n}\n",
        "pub fn run_scenes<\n    SR: Clone + PartialEq + Debug + 'static,\n    SN: Clone + PartialEq + Debug + 'static,\n>(\n    width: usize,\n) {\n    a();\n}\n",
    );
}

/// shared: core-format call_chain_fitted near_line_start
#[test]
fn a_short_head_after_an_operator_keeps_its_first_link() {
    check(
        "fn f() {\n    let full_path = ctx.book_config.src.to_str().unwrap_or_default().to_owned()\n        + ch.source_path.clone().unwrap_or_default().to_str().unwrap_or_default();\n}\n",
        "fn f() {\n    let full_path = ctx.book_config.src.to_str().unwrap_or_default().to_owned()\n        + ch.source_path\n            .clone()\n            .unwrap_or_default()\n            .to_str()\n            .unwrap_or_default();\n}\n",
    );
}

/// shared: core-format call_chain_fitted head_spans_lines
#[test]
fn a_chain_below_a_multi_line_string_head_stays_at_its_indent() {
    check(
        "fn f() {\n    let s = \"line one\nline two\".to_string().replace(\"a\", \"b\").trim().to_owned().chars().rev().collect::<String>();\n}\n",
        "fn f() {\n    let s = \"line one\nline two\"\n        .to_string()\n        .replace(\"a\", \"b\")\n        .trim()\n        .to_owned()\n        .chars()\n        .rev()\n        .collect::<String>();\n}\n",
    );
}

/// shared: core-rules imports segments cmp_path
#[test]
fn a_use_list_orders_an_alias_after_the_shorter_path() {
    check(
        "use language::{semantics::ProtocolSemantics, semantics as traits};\n",
        "use language::{semantics as traits, semantics::ProtocolSemantics};\n",
    );
}

/// shared: core-format context continues_trailing
#[test]
fn an_own_line_comment_under_a_trailing_comment_stays_under_it() {
    check(
        "fn f() {\n    let a = 1; // first\n                 // second\n    let b = 2;\n}\n",
        "fn f() {\n    let a = 1; // first\n               // second\n    let b = 2;\n}\n",
    );
}

/// shared: second-format fixture of corpus file 141: a closure body that is an if/else without braces and does not fit one line becomes a block with a broken if/else
#[test]
fn an_unbraced_if_else_closure_body_that_wraps_becomes_a_statement() {
    check(
        "fn f() {\n    for u in uses {\n        let (f, b) = mine.fold((0_usize, 0_usize), |(f, b), v| if v.forward { (f + 1, b) } else { (f, b + 1) });\n    }\n}\n",
        "fn f() {\n    for u in uses {\n        let (f, b) = mine.fold((0_usize, 0_usize), |(f, b), v| {\n            if v.forward {\n                (f + 1, b)\n            } else {\n                (f, b + 1)\n            }\n        });\n    }\n}\n",
    );
}

/// shared: second-format fixture of corpus file 181: a trailing comment ends a fill row of an array and the next row starts after it
#[test]
fn a_trailing_comment_ends_the_row_of_an_array_fill() {
    check(
        "fn f() {\n    let s = [\n        0x0048u16, 0x0065u16, 0x006cu16, 0x006cu16, 0x006fu16, // \"Hello\"\n        0x0020u16, //                                             \" \"\n        0x0057u16, 0x006fu16, 0x0072u16, 0x006cu16, 0x0064u16, // \"World\"\n        0x0021u16, //                                             \"!\"\n    ];\n}\n",
        "fn f() {\n    let s = [\n        0x0048u16, 0x0065u16, 0x006cu16, 0x006cu16, 0x006fu16, // \"Hello\"\n        0x0020u16, //                                             \" \"\n        0x0057u16, 0x006fu16, 0x0072u16, 0x006cu16, 0x0064u16, // \"World\"\n        0x0021u16, //                                             \"!\"\n    ];\n}\n",
    );
}

/// shared: second-format fixture of corpus file 300: a line comment after the signature keeps the one-line signature and the brace below it
#[test]
fn a_comment_before_the_fn_body_brace_keeps_the_signature_on_a_line() {
    check(
        "impl Command {\n    pub fn get_arg_conflicts_with(&self, arg: &Arg) -> Vec<&Arg> // FIXME: This could probably have been an iterator\n    {\n        self.go()\n    }\n}\n",
        "impl Command {\n    pub fn get_arg_conflicts_with(&self, arg: &Arg) -> Vec<&Arg> // FIXME: This could probably have been an iterator\n    {\n        self.go()\n    }\n}\n",
    );
}

/// shared: second-format fixture of corpus file 320: a trailing comment after the last element of a row ends that row (databend permit_entry, files 320 and 337)
#[test]
fn a_comment_after_a_list_row_ends_the_row() {
    check(
        "fn f() {\n    assert_eq!(\n        vec![\n            1, // version\n            0, 0, 0, 4, // string len\n            116, 101, 115, 116, // string \"test\"\n            0, 0, 0, 0, 0, 0, 0, 1 // value\n        ],\n        buf\n    );\n}\n",
        "fn f() {\n    assert_eq!(\n        vec![\n            1, // version\n            0, 0, 0, 4, // string len\n            116, 101, 115, 116, // string \"test\"\n            0, 0, 0, 0, 0, 0, 0, 1 // value\n        ],\n        buf\n    );\n}\n",
    );
}

/// shared: second-format fixture of corpus file 786: a trailing comment after each element keeps the elements on their lines
#[test]
fn a_comment_after_each_element_keeps_one_element_per_line() {
    check(
        "fn f() {\n    let mut cmd = vec![\n        \"ls\", // BSD version of ls\n        \"-l\", // long listing format\n        \"-h\", // is not available\n    ];\n}\n",
        "fn f() {\n    let mut cmd = vec![\n        \"ls\", // BSD version of ls\n        \"-l\", // long listing format\n        \"-h\", // is not available\n    ];\n}\n",
    );
}
