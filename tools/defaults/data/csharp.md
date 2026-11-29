# csharp: evidence for the format defaults

Corpus: 40 of 40 projects, 400 files swept (0 rejected by the formatter). Under the defaults 321 files and 12205 lines change (the offset every value shares). 100 runs in 193.2 s with `sudsy 0.0.4`.

Configs: 37 of 40 projects have a config file of a tool that maps to an option (editorconfig 37).
Reference tool: CSharpier 1.x; guides: Microsoft C# coding conventions / .NET runtime coding style, StyleCop.Analyzers default.

Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; `keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. `loss` is how many more lines the current default changes than the winner.

| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |
|---|---|---|---|---|---|---|---|
| accessor_blank_lines | preserve | all runs failed | | |  | preset:csharp/csharpier-compat=remove | |
| assignment_conditional | always | always (0.5%) | 0.0% | weak |  | preset:csharp/csharpier-compat=binary_test |  |
| assignment_conditional_test_kinds | [] | not swept (list) | | | | | |
| assignment_indent | 1 | 1 (0.47%) | 0.0% | weak |  |  |  |
| assignment_inline_test_kinds | [] | not swept (list) | | | | | |
| assignment_layout | compact | fluid (0.57%) | 0.57% | clear |  | preset:csharp/csharpier-compat=fluid |  |
| attached_except_kinds | ['PropertyDeclaration'] | not swept (list) | | | | | |
| attached_parent_kinds | ['SimpleAssignmentExpression', 'EqualsValueClause'] | not swept (list) | | | | | |
| attached_value_kinds | ['ObjectInitializerExpression', 'CollectionInitializerExpression', 'ArrayInitializerExpression', 'ComplexElementInitializerExpression', 'WithInitializerExpression', 'CollectionExpression'] | not swept (list) | | | | | |
| base_list_layout | inline | hanging (0.07%) | 0.07% | none |  | preset:csharp/csharpier-compat=hanging |  |
| binary_group_mixed_chains | true | false (tie: false, true) | 0.0% | none |  | preset:csharp/csharpier-compat=false |  |
| binary_group_single | false | true (0.09%) | 0.09% | none |  | preset:csharp/csharpier-compat=true |  |
| binary_hug | assignment | statement (0.02%) | 0.02% | none |  |  |  |
| binary_indent | 1 | 1 (0.02%) | 0.0% | none |  |  |  |
| binary_inline_right_kinds | ['RecursivePattern'] | not swept (list) | | | | | |
| binary_open_kinds | [] | not swept (list) | | | | | |
| binary_operator_line | start | start (0.08%) | 0.0% | none |  |  |  |
| blank_after_block_kinds | ['GetAccessorDeclaration', 'SetAccessorDeclaration', 'InitAccessorDeclaration', 'AddAccessorDeclaration', 'RemoveAccessorDeclaration', 'UnknownAccessorDeclaration'] | not swept (list) | | | | | |
| blank_compact_kinds | ['FieldDeclaration', 'UsingDirective', 'ExternAliasDirective'] | not swept (list) | | | | | |
| blank_directives_attach | ['#pragma'] | not swept (list) | | | | | |
| blank_directives_skip | ['#if', '#el', '#endif', '#endregion'] | not swept (list) | | | | | |
| blank_line_after_comment | preserve | all runs failed | | |  | preset:csharp/stylecop=remove | |
| blank_line_before_comment | preserve | all runs failed | | |  | preset:csharp/stylecop=require | |
| blank_lines_after_block | preserve | all runs failed | | |  | preset:csharp/stylecop=require | |
| blank_lines_between_members | preserve | separate (1.85%) | % | weak |  | preset:csharp/csharpier-compat=separate; preset:csharp/stylecop=always |  |
| brace_newline | all | all (31.79%) | 0.0% | clear | all:24, none:2 | tool=all; microsoft=all; stylecop=all; preset:csharp/google=none |  |
| brace_same_line | [] | not swept (list) | | | | | |
| catch_line | inherit | new_line (0.61%) | % | weak | new_line:27 |  |  |
| clause_keyword_line | new_line | new_line (2.54%) | 0.0% | weak |  | preset:csharp/google=same_line |  |
| closing_paren_line | same_line | same_line (10.86%) | 10.86% | clear |  | preset:csharp/csharpier-compat=own_line; preset:csharp/google=own_line; preset:csharp/stylecop=same_line |  |
| collection_blank_lines | preserve | all runs failed | | |  | preset:csharp/csharpier-compat=remove | |
| conditional_indent | 1 | 1 (0.38%) | 0.0% | weak |  |  |  |
| conditional_ladder_item_kinds | ['Argument'] | not swept (list) | | | | | |
| conditional_ladder_parent_kinds | ['ReturnStatement'] | not swept (list) | | | | | |
| conditional_layout | indented | indented (0.05%) | 0.0% | none |  | preset:csharp/csharpier-compat=ladder |  |
| constructor_initializer_line | same_line | new_line (0.26%) | 0.26% | none |  | preset:csharp/csharpier-compat=new_line |  |
| declarator_own_line_except_kinds | ['ForStatement'] | not swept (list) | | | | | |
| declarator_own_line_kinds | [] | not swept (list) | | | | | |
| derive_symbol_sets | false | false (3.23%) | 0.0% | clear |  | preset:csharp/csharpier-compat=true |  |
| do_while_line | new_line | new_line (0.02%) | 0.0% | none |  | preset:csharp/csharpier-compat=same_line |  |
| else_line | inherit | new_line (1.6%) | % | weak | new_line:27 |  |  |
| empty_braces | space | expanded (0.71%) | 0.71% | weak |  | preset:csharp/google=tight; preset:csharp/stylecop=expanded |  |
| end_of_line | auto | lf (70.87%) | % | clear | lf:11, crlf:9 | tool=keep |  |
| final_newline | true | true (2.13%) | 0.0% | weak | true:27, false:4 | tool=true; microsoft=true |  |
| finally_line | inherit | new_line (0.25%) | % | none | new_line:26 |  |  |
| generated_header_markers | ['<autogenerated', '<auto-generated'] | not swept (list) | | | | | |
| generated_header_skip | ['#'] | not swept (list) | | | | | |
| generated_names | ['TemporaryGeneratedFile_*', '*.designer', '*.generated', '*.g', '*.g.i'] | not swept (list) | | | | | |
| hang_operand_kinds | [] | not swept (list) | | | | | |
| hanging_clause_inline_after | ['SwitchExpressionArm', 'DiscardPattern'] | not swept (list) | | | | | |
| hanging_clause_kinds | [] | not swept (list) | | | | | |
| hug_last_argument | last | last (0.55%) | 0.0% | weak |  | preset:csharp/csharpier-compat=sole_bare |  |
| indent_nested_binary | false | false (tie: false, true) | 0.0% | none |  | preset:csharp/csharpier-compat=true |  |
| indent_size | 4 | 4 (70.02%) | 0.0% | clear | 4:33, 2:4 | tool=4; microsoft=4; stylecop=4; preset:csharp/google=2 |  |
| indent_style | space | space (71.53%) | 0.0% | clear | space:35, tab:4 | tool=space; microsoft=space; stylecop=space |  |
| indent_switch_section_block | true | true (0.31%) | 0.0% | weak | true:20 | preset:csharp/csharpier-compat=false |  |
| initializer_collapse | preserve | all runs failed | | |  | preset:csharp/csharpier-compat=always | |
| initializer_expand | fit | fit (0.25%) | 0.0% | none |  | preset:csharp/csharpier-compat=crowded |  |
| initializer_group | own | creation (tie: creation, own) | 0.0% | none |  | preset:csharp/csharpier-compat=creation |  |
| inline_accessor_bodies | false | false (0.27%) | 0.0% | none |  | preset:csharp/csharpier-compat=true; preset:csharp/dotnet-runtime=true |  |
| label_blank_line | false | false (tie: false, true) | 0.0% | none |  | preset:csharp/csharpier-compat=true |  |
| label_indent | no_change | flush_left (tie: flush_left, one_less) | % | none |  |  |  |
| line_width | 120 | 120 (24.36%) | 0.0% | clear | 140:1, 300:1 | tool=100; microsoft=120; preset:csharp/csharpier-compat=100; preset:csharp/google=100 | monotone: a larger value keeps more of the source |
| member_attribute_line | own_line | all runs failed | | |  | preset:csharp/unity=keep | |
| member_chain_break_on_block | never | never (0.08%) | 0.0% | none |  | preset:csharp/csharpier-compat=inner |  |
| member_chain_factory_heads | true | false (tie: false, true) | 0.0% | none |  | preset:csharp/csharpier-compat=false |  |
| member_chain_hold_comments | false | false (0.01%) | 0.0% | none |  | preset:csharp/csharpier-compat=true |  |
| member_chain_hug_calls | 0 | 0 (tie: 0, 1, 2) | 0.0% | none |  | preset:csharp/csharpier-compat=1 |  |
| member_chain_indent | 1 | 1 (0.51%) | 0.0% | weak |  |  |  |
| member_chain_indent_head | false | false (tie: false, true) | 0.0% | none |  | preset:csharp/csharpier-compat=true |  |
| member_chain_keep_accesses | never | always (tie: always, head) | 0.02% | none |  | preset:csharp/csharpier-compat=always |  |
| member_chain_min_calls | 3 | 2 (0.51%) | 0.51% | weak |  |  |  |
| member_chain_short_head | 4 | 8 (0.02%) | 0.03% | none |  |  |  |
| member_chain_style | fluent | soft (0.16%) | 0.38% | weak |  | preset:csharp/csharpier-compat=grouped |  |
| parameter_attribute_layout | inline | hanging (0.08%) | 0.08% | none |  | preset:csharp/csharpier-compat=hanging |  |
| paren_condition_kinds | ['IfStatement', 'WhileStatement', 'DoStatement', 'LockStatement', 'SwitchStatement'] | not swept (list) | | | | | |
| preprocessor_symbol_sets | [] | not swept (list) | | | | | |
| preprocessor_symbols | [] | not swept (list) | | | | | |
| preserve_query_breaks | false | false (tie: false, true) | 0.0% | none |  |  |  |
| preserve_single_line_blocks | false | true (3.64%) **<** | 3.64% | clear | true:17 |  |  |
| preserve_single_line_statements | false | true (1.85%) | 1.85% | weak | true:9, false:6 |  |  |
| separate_using_groups | false | false (tie: false, true) | 0.0% | none | false:6 | microsoft=false |  |
| skip_generated | true | false (tie: false, true) | 0.0% | none |  |  |  |
| sort_usings | false | false (0.43%) | 0.0% | weak |  | tool=true; microsoft=false; preset:csharp/csharpier-compat=true |  |
| sort_usings_system_first | true | false (tie: false, true) | 0.0% | none | true:25 | tool=true; microsoft=true; stylecop=true |  |
| space_after_delegate | true | false (tie: false, true) | 0.0% | none |  | preset:csharp/stylecop=false |  |
| space_after_empty_last_for_clause | false | false (tie: false, true) | 0.0% | none |  | preset:csharp/csharpier-compat=true |  |
| space_between_empty_for_clauses | false | true (0.01%) | 0.01% | none |  | preset:csharp/csharpier-compat=true; preset:csharp/stylecop=true |  |
| stacked_flush_kinds | [] | not swept (list) | | | | | |
| switch_arm_layout | inline | assignment (tie: assignment, inline) | 0.0% | none |  | preset:csharp/csharpier-compat=assignment |  |
| trailing_commas | multiline | never (0.58%) | % | weak |  | tool=multiline; preset:csharp/csharpier-compat=multiline; preset:csharp/google=multiline; preset:csharp/stylecop=multiline |  |
| unbreakable_single_item_lists | false | true (0.74%) | 0.74% | weak |  | preset:csharp/csharpier-compat=true |  |
| wrapped_brace_line | creation | all (tie: all, creation) | 0.0% | weak |  | preset:csharp/csharpier-compat=all; preset:csharp/google=none |  |

Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):

| space2 | space4 | space8 | tab | winner |
|---|---|---|---|---|
| 40717 | 12205 | 43532 | 42867 | space4 |
