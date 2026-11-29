# First-use sweep

Latest results of `scripts/first-use.sh`: Sudsy with default settings (no `sudsy.yaml`) on 29 well-known repositories, each cloned shallow at the commit in the table. The script deletes each clone after its run; its outputs stay in `$CARGO_TARGET_DIR/firstuse/` (per repo: `NAME.summary.json`, `NAME.samples.json`, `NAME.check.json`, and `evidence/NAME/`, the original file of each crash, unstable and refused file). The findings below are the input for the fixes; fixed findings are marked.

Build: `cargo build --release -p cli` and the C# worker in Release. Linux agent host. Time is wall clock per step; memory is the peak RSS of the step's process (the host has no `/usr/bin/time`).

## Repositories and totals

Each repo runs `check --format json`, then `format`, then `format --check`; a file the second `format --check` still wants to change is unstable. Crash entries count file errors per step (check, format, format --check), so one file can count up to three times.

| repo                               | commit    | files | errors | warnings | check s | check MB | format s | format MB | fmtcheck s | crash entries | unstable | refused |
| ---------------------------------- | --------- | ----- | ------ | -------- | ------- | -------- | -------- | --------- | ---------- | ------------- | -------- | ------- |
| App-vNext-Polly                    | b00fab782 | 969   | 708    | 12       | 12.36   | 204.40   | 3.28     | 206.90    | 2.52       | 2             | 0        | 0       |
| BurntSushi-ripgrep                 | 3e85c6c14 | 51    | 38     | 9        | 0.18    | 90.30    | 0.18     | 79.90     | 0.11       | 2             | 0        | 0       |
| actions-checkout                   | f548e57e5 | 98    | 127    | 23       | 0.32    | 136.10   | 0.19     | 140.60    | 0.11       | 3             | 0        | 1       |
| django-django                      | c896b3e53 | 3623  | 740    | 427      | 3.09    | 427.80   | 3.12     | 371.90    | 2.47       | 117           | 2        | 1       |
| docker-awesome-compose             | 503c0dcef | 367   | 319    | 76       | 2.11    | 224.10   | 1.03     | 187.80    | 0.68       | 8             | 0        | 0       |
| expressjs-express                  | 43fca52d2 | 169   | 166    | 7        | 0.38    | 109.40   | 0.57     | 114.40    | 0.24       | 4             | 0        | 0       |
| facebook-react                     | edae846a9 | 6950  | 5625   | 651      | 4.45    | 576.30   | 6.60     | 478.30    | 3.27       | 1834          | 2        | 0       |
| gin-gonic-gin                      | eb4d4b52e | 122   | 8      | 1        | 0.28    | 107.20   | 0.15     | 105.40    | 0.14       | 0             | 0        | 0       |
| golang-example                     | 7f05d2178 | 55    | 16     | 4        | 0.30    | 83.00    | 0.22     | 69.30     | 0.12       | 0             | 0        | 0       |
| h5bp-html5-boilerplate             | 7fa0bd6c9 | 62    | 16     | 11       | 0.10    | 81.10    | 0.08     | 73.60     | 0.05       | 0             | 0        | 0       |
| jbogard-MediatR                    | 1fad4c7a3 | 212   | 168    | 14       | 5.12    | 97.20    | 1.14     | 80.10     | 0.87       | 0             | 0        | 0       |
| jekyll-jekyll                      | 97c3bdc82 | 659   | 350    | 40       | 0.49    | 147.90   | 0.81     | 135.60    | 0.35       | 32            | 0        | 0       |
| kubernetes-examples                | 22934a040 | 429   | 305    | 219      | 0.31    | 83.20    | 0.54     | 68.00     | 0.16       | 4             | 0        | 0       |
| microsoft-vscode-extension-samples | ea85cf901 | 1073  | 892    | 7        | 0.59    | 237.80   | 1.84     | 233.80    | 0.38       | 2             | 0        | 0       |
| nvm-sh-nvm                         | 585b6ec91 | 53    | 52     | 149      | 0.26    | 89.10    | 0.21     | 80.00     | 0.16       | 10            | 0        | 0       |
| ohmyzsh-ohmyzsh                    | f8277e504 | 456   | 316    | 83       | 0.48    | 103.30   | 0.83     | 94.90     | 0.33       | 16            | 0        | 0       |
| pallets-flask                      | 49943b5a9 | 138   | 42     | 11       | 0.18    | 91.10    | 0.11     | 80.40     | 0.08       | 4             | 0        | 0       |
| psf-black                          | 573c81eb4 | 543   | 450    | 9582     | 0.75    | 287.60   | 0.90     | 263.50    | 0.46       | 15            | 3        | 0       |
| psf-requests                       | 3c7baaa05 | 78    | 26     | 34       | 0.59    | 182.40   | 0.54     | 177.30    | 0.50       | 0             | 0        | 0       |
| rust-lang-mdBook                   | 656301c92 | 568   | 139    | 57       | 0.59    | 186.80   | 0.63     | 179.80    | 0.53       | 2             | 0        | 0       |
| sinatra-sinatra                    | 2e3f79139 | 183   | 75     | 14       | 0.26    | 139.00   | 0.26     | 131.30    | 0.12       | 0             | 0        | 0       |
| sindresorhus-got                   | c196ad006 | 217   | 207    | 13       | 0.76    | 245.30   | 0.77     | 213.60    | 0.46       | 0             | 2        | 0       |
| spf13-cobra                        | adbc88139 | 60    | 17     | 2        | 0.18    | 98.80    | 0.15     | 77.00     | 0.10       | 0             | 0        | 0       |
| spring-projects-spring-petclinic   | 6b2ad3e46 | 98    | 85     | 7        | 0.33    | 151.60   | 0.45     | 150.00    | 0.27       | 2             | 1        | 0       |
| square-okhttp                      | 0d4911ee3 | 788   | 613    | 56       | 1.25    | 160.70   | 1.81     | 154.20    | 0.78       | 7             | 0        | 1       |
| tiangolo-fastapi                   | 05e6df7e9 | 3082  | 1543   | 2709     | 6.02    | 394.60   | 7.06     | 343.10    | 4.17       | 1             | 0        | 0       |
| toml-lang-toml                     | beacf5736 | 8     | 4      | 1        | 0.11    | 55.20    | 0.05     | 41.70     | 0.06       | 0             | 0        | 0       |
| twbs-bootstrap                     | ace67b724 | 511   | 410    | 93       | 0.90    | 272.40   | 1.12     | 242.70    | 0.56       | 2             | 1        | 0       |
| vercel-next.js                     | 7225f6786 | 30462 | 26860  | 771      | 9.49    | 1542.60  | 18.45    | 1126.10   | 7.04       | 123           | 12       | 17      |
| **total**                          | 29 repos  | 52084 | 40317  | 15083    | 52.2    | max 1543 | 53.1     | max 1126  | 27.1       | 2190          | 23       | 20      |

No repo was skipped. Swapped in for size: psf/black (for pandas), square/okhttp (guava), jbogard/MediatR (dotnet/runtime), App-vNext/Polly (aspnetcore-docs-samples), sinatra/sinatra (rails).

Crash, as the sweep defines it: exit above 1, or a panic-like line. The run has no panic, fatal, stack overflow or abort text in any output. All crash entries are exit 2 on a named file: parse errors on input the parser refuses (findings 9 to 14) and safety refusals (findings 1 to 3). Exit 2 is the documented "a file could not be processed" status (`docs/configuration.md`).

Meaning change: not measured. The sweep has no reference output; the formatter's safety check was the only guard, and it refused 20 files.

## Findings

Each finding gives the kind, the language, the rule or check, a minimal input (checked with the release binary; a reduced input keeps the message, not the meaning), the command, actual against expected, and the hits in the sweep.

### Formatter

1. **fixed** (a comment before a block statement moved into it) · TypeScript/JavaScript · formatter safety check. Input:
   ```text
   (c=>{((2),{s:{}})
   if((s().h)){}g=():g=>{if(n=''){}}
   for(w of a){for(u of s){}}x(...[].p((r).h))//
   {for(;;){}}for(e of a){for(;;i++){}}})
   ```
   `sudsy format --check input.ts`. Actual: `internal error, file not changed: the rewritten source does not parse: Expected a semicolon or an implicit semicolon after a statement`. Expected: formatted output that parses. Hits: 18 files (vercel-next.js 17, actions-checkout `dist/index.js`, which is 1.1 MB and not reduced).

2. **fixed** (the `;` of an empty loop body was dropped; the reduced one-liner is not valid Kotlin) · Kotlin · formatter safety check. Reduced to one line (125 bytes; it is not valid Kotlin, the reducer kept only the message): `class t(){private fun():k fun(){({d(){}}).b}private fun(){((e)){}}fun(){({fun():e{(l){while((a));}}}).i}fun(){({}).b}class s}`. Actual: `Expecting an expression`. Hits: 1 (square-okhttp `HttpOverHttp2Test.kt`).

3. **refused** · JavaScript (minified) · formatter safety check. Actual: `Invalid Character Ⓐ`. Hits: 1 (django `select2.full.min.js`, 79 KB on one line, reduced to 38 KB and not further). The character alone formats fine (`var x = "Ⓐ"`).

4. **fixed** (a comment after the `]` of an inner subscript broke it) · Python · `format`, then `format --check`. Input: `n[t,p[i]#` / `]:p` (a comment inside a subscript in an annotation). Actual: `would reformat`. Expected: stable. Also `x[a,b[i]#c` / `]: p` reproduces. Hits: 1 of the 3 black files (`fmtskip_line_closes_earlier_bracket.py`); the other two are not reduced.

5. **fixed** (a comment after the declaration keyword broke the layout) · JavaScript · `format`, then `format --check`. Input: `let//` / `x=1` (a line comment right after a declaration keyword; `export const//` is the same cause). Hits: 1 (vercel-next.js, `46/output.js` reduces to it); the other vercel files are not reduced.

6. **fixed for the react file** (its cause was a JS block comment after the last comma of an object, `{ a, /* c */}`); the reduced input below is still refused, see `bugs.md` · Markdown · a list item with an indented fence. Input:
   ````text
      -
        ```
        }
       ```
   ````
   Actual: `would reformat`. Hits: 1 (react `docs/passes/28-propagateEarlyReturns.md`).

7. **fixed** (the tuple of a `yield` is laid out like a `return` value) · Python · a tuple `yield` with calls, one line: `def g():rst,econd=(yield get_first.asynq(first_argument),get_second.asynq(second_argument))`. Hits: 1 (black `preview_redundant_yield_parentheses.py`).

8. **partly fixed, rest in `bugs.md`** (Python `testcases.py` and `preview_redundant_generator_parentheses_skip_mtc.py` are fixed: doubled pairs; also fixed: a chain in an assignment target and `((x := 1))` produced output that did not parse), 14 files still change on a second format: not minimised: django `testcases.py` (reduced to 8 lines), django `xregexp.js` (40 lines), react `App.js` (78), got `test/arguments.ts` (71), petclinic `PostgresIntegrationTests.java` (7 lines), bootstrap `snippets.js` (6 lines), next.js `tracer.test.ts` (311), `_document.tsx` (449), `storage.ts` (41), eight more next.js files and one black file. The partial reductions are in `firstuse/reduced*/`. Unstable files in total: 23 (django 2, react 2, black 3, got 2, petclinic 1, bootstrap 1, vercel-next.js 12).

### Parse errors (exit 2)

9. **crash (parse)** · JavaScript · `Flow is not supported`. Input: `// @flow` / `function f(x: number): number { return x }`. Actual: `1:1: Flow is not supported`. Expected: parsed, or the documented unsupported-dialect status (check `docs/languages.md`). Hits: 843 files (facebook-react 841, vercel-next.js 2), with more Flow errors in the same repo (`Expected ',' or ')' but found ':'`, 28 files).

10. **fixed** (the file names that tools read as JSONC are matchers of `lang-json`: `tsconfig*.json`, `jsconfig*.json`, `devcontainer*.json`, `.eslintrc.json`, ...; 15 of the 19 files parse; the `.postcssrc.json`, `invalid.json` fixtures and the trailing-comma theme file are not such files) · JSON · `comments are not allowed in JSON (use the jsonc dialect)`. Input (any `.json` name): `{` / `  // c` / `  "a": 1` / `}`. Expected: JSONC files that their tools read as JSONC (`tsconfig.json`, `devcontainer.json`, `tsconfig.consumer.json`) parse. Hits: 19 files (vercel-next.js 15, docker-awesome-compose 2, jekyll 1, bootstrap 1). A VS Code theme `.json` with trailing commas is a 20th (microsoft/vscode-extension-samples).

11. **fixed** (the default `target_version` is 3.15; the formatter keeps `lazy` in `lazy from ... import`) · Python · `Cannot use lazy import statement on Python 3.14 (syntax was added in Python 3.15)`. Input: `lazy import os`. Hits: 1 (black `tests/data/cases/python315.py`). Expected: the 3.15 syntax parses, or the version is an option.

12. **fixed** (the worker parses with the `FileBasedProgram` feature) · C# · `'#:' directives can be only used in file-based programs`. Input: `#:package Foo@1.0.0` then `Console.WriteLine(1);`. Hits: 1 (App-vNext/Polly `cake.cs`). Expected: .NET 10 file-based programs parse.

13. **crash (parse)** · shell (zsh syntax in a `.sh` file) · `syntax error`. Input: `echo ${(k)parameters[@]}`. Actual: `1:6: syntax error`. Hits: 8 files (ohmyzsh-ohmyzsh). Expected: a decision: zsh is not bash; refuse as an unsupported dialect with a clear message, or parse it.

14. **crash (parse)** · HTML templates · `unexpected text`, `unexpected end tag`, `raw character in text`. Input (`.html`): `<a href="{% url "x" %}">y</a>` gives `1:20: unexpected text`. Template files are not HTML. Hits: about 70 files (format step: 43 `unexpected text`, 24 `unexpected end tag`, 6 `raw character in text`; django-django, jekyll, pallets, express, docker, kubernetes).

### Lint, false positives (sampled)

15. **false positive** · Dockerfile · `copy-from-unknown-stage` (warning). Input: `FROM alpine` / `COPY --from=gloursdocker/docker / /`. Docker accepts an image name in `--from`. Expected: no finding. Hits: 26 findings (docker-awesome-compose), 10 of 10 sampled are false positives. **Fixed.**

16. **false positive** · Markdown · `from-first` (error). Input: a `dockerfile` fence in a `.md` file whose first line is `RUN true`. The fence is checked as a whole file. Expected: fence snippets are fragments (or not checked). Hits: 87 findings (nvm, fastapi docs in ten languages, vercel-next.js), 10 of 10 sampled are false positives. **Fixed.**

17. **false positive** · Markdown · `yield-outside-function` (warning) and `invalid-syntax` (error). Input: a `python` fence with `burgers = await get_burgers(2)`. Fences are checked as whole files. Hits: 75 and 70 findings (fastapi docs fences; black docs). Sampled false positives: 5 of 10 and 6 of 10. **Fixed.**

18. **false positive** · CSS, Sass, Less, Markdown · `at-rule-no-unknown` (warning). Input: `@use "a" as *;` in a `.css` file. Also `@value` (CSS Modules), and Sass or Less in Markdown fences. Expected: a dialect per file or fence. Hits: 53 findings; 10 of 10 sampled are false positives. **Fixed.**

19. **false positive** · CSS · `property-no-unknown` (warning). Input (`.module.css`): `.a { composes: b from "c.css"; }`. Also SCSS map keys (`"danger": (`) in Markdown fences. Hits: 62 findings; 7 of 10 sampled are false positives (3 unsure: IE hacks such as `*zoom`). **Fixed** (IE hacks such as `*zoom` stay reported).

20. **false positive** · SCSS · `no-invalid-position-at-import-rule` (error). Input: `a { b: c; }` / `@import "x";` in a `.scss` file. Sass accepts `@import` anywhere. Hits: 17 findings (jekyll, petclinic, docker, vercel-next.js); 10 of 10 sampled are false positives. **Fixed.**

21. **false positive** · Markdown · `no-missing-space-atx` (warning). Input: `# T`, blank line, `- #20 item`. The line is a list item, not a heading. Hits: 22 findings (react `rust-port-orchestrator-log.md`, Polly CHANGELOG, fastapi test data); 10 of 10 sampled are false positives. **Fixed.**

22. **false positive** · Markdown · `no-empty-links` (warning). Input: `- [Draft]()`. An empty destination is mdBook's draft chapter syntax in `SUMMARY.md`. Hits: 23 findings; 3 of 10 sampled are false positives (the others are real empty links). **Fixed.**

23. **false positive, check the decision** · Python · flake8 `# noqa` comments are not honoured. Inputs: `def f(x=[]):  # noqa: B006` (`mutable-argument-default`), `import os  # noqa: F811` / `import os` (`redeclared-variable`), `getattr(x, "__call__", None)  # noqa: B004` (`hasattr-call`). Hits: fastapi (7 hasattr-call, 1 mutable default), requests (1 redeclared). Decide first whether Sudsy should honour `noqa` (its suppression syntax is in `docs/ai/rules/engine.md`).

24. **false positive** · Python · `no-duplicate-case` (error). Input: `match x:` / `    case 1 if x:` / `        pass` / `    case 1 if not x:` / `        pass`. Guarded cases are not duplicates. Hits: 21 findings (django, black); 7 of 10 sampled are false positives. **Fixed.**

25. **false positive** · Python · `forward-annotation-syntax-error` (error). Input: `def f(a: "int" "str") -> None:`. Python joins implicit string concatenation, so the annotation is `"intstr"`. Hits: 16 findings (black); 10 of 10 sampled are false positives. **Fixed.**

26. **false positive** · `.editorconfig` · `invalid-property-value` (warning). Input: `csharp_style_var_for_built_in_types = true:hint`. The `value:severity` form is valid Roslyn syntax. Hits: 19 findings (MediatR 5 of 10 sampled false positives; the nvm values are real errors). **Fixed.**

27. **false positive** · C# · `no-self-assign` (warning). Input: `var p = new B { T = T };`. The left side is a member of the new object, not a self assignment. Hits: 34 findings in the sweep; 1 of 10 sampled (App-vNext/Polly). Reproduced on a standalone `.cs` file. **Fixed.**

28. **false positive** · Dockerfile · `no-secret-in-env` (warning). Input: `ARG USERNAME=vscode`. A user name is not a secret. Hits: 1 (jekyll `.devcontainer/Dockerfile`). **Fixed.**

29. **false positive** · Python · `undefined-variable` (warning). Input: `x = frozendict()`. `frozendict` is a built-in from Python 3.15 (PEP 814); the default target does not know it. Hits: 2 of 10 sampled (django). The rule has 9,495 findings in the sweep, most of them correct. **Fixed.**

Rules where most sampled findings were false positives: `from-first`, `at-rule-no-unknown`, `no-invalid-position-at-import-rule`, `no-missing-space-atx`, `no-missing-references` (Django and Flask template tags inside attribute values), `copy-from-unknown-stage`, `forward-annotation-syntax-error`, `invalid-syntax` (6 of 10), `no-invalid-position-declaration` (SCSS maps in fences), `invalid-runs-on` (6 of 6, GitHub-hosted labels only; org runner labels are valid, not reproduced standalone), `property-no-unknown`, `no-duplicate-case`, `syntax-error` (7 of 10: templates, Flow, JSONC, Logstash), `hasattr-call` (7 of 8, the `noqa` case). Half-false-positive rules: `function-call-in-default` (FastAPI `Depends` and `Default`), `redeclared-variable`, `yield-outside-function`, `attribute-allowed-values` (template tags), `invalid-property-value`.

## Lint sample verdicts

Method: for each rule with findings, up to 10 findings spread over the rule's list across the repos. Each was read with its source line and the two lines above it (five lines were saved at sweep time, so a verdict needs that much context). Correct, false positive, or unsure. Bundles, minified vendor code and control-flow rules often showed too little context, so they are unsure. Counts are from the summaries; the verdicts are from the samples.

| rule                                                | findings | sampled | correct | false positive | unsure |
| --------------------------------------------------- | -------: | ------: | ------: | -------------: | -----: |
| `undefined-variable`                                |     9495 |      10 |       6 |              2 |      2 |
| `syntax-error`                                      |     1535 |      10 |       2 |              7 |      1 |
| `redeclared-variable`                               |      964 |      10 |       4 |              5 |      1 |
| `no-useless-expression`                             |      740 |      10 |       8 |              2 |      0 |
| `function-call-in-default`                          |      571 |      10 |       5 |              5 |      0 |
| `quote-variable`                                    |      552 |      10 |      10 |              0 |      0 |
| `no-empty-block`                                    |      430 |      10 |       7 |              1 |      2 |
| `no-empty-catch`                                    |      328 |      10 |       8 |              0 |      2 |
| `no-constant-condition`                             |      213 |      10 |      10 |              0 |      0 |
| `require-yield`                                     |      155 |      10 |      10 |              0 |      0 |
| `no-func-assign`                                    |      124 |      10 |       6 |              0 |      4 |
| `no-constant-comparison`                            |      114 |      10 |       9 |              0 |      1 |
| `f-string-missing-placeholders`                     |      101 |      10 |      10 |              0 |      0 |
| `cd-without-exit`                                   |       97 |      10 |      10 |              0 |      0 |
| `from-first`                                        |       87 |      10 |       0 |             10 |      0 |
| `no-control-regex`                                  |       84 |      10 |       8 |              0 |      2 |
| `no-fallthrough`                                    |       83 |      10 |       1 |              0 |      9 |
| `unreachable-code`                                  |       80 |      10 |       1 |              0 |      9 |
| `yield-outside-function`                            |       75 |      10 |       5 |              5 |      0 |
| `invalid-syntax`                                    |       70 |      10 |       2 |              6 |      2 |
| `property-no-unknown`                               |       62 |      10 |       0 |              7 |      3 |
| `percent-format-positional-count-mismatch`          |       56 |      10 |      10 |              0 |      0 |
| `no-self-compare`                                   |       55 |      10 |       7 |              0 |      3 |
| `at-rule-no-unknown`                                |       53 |      10 |       0 |             10 |      0 |
| `return-outside-function`                           |       47 |      10 |       9 |              1 |      0 |
| `quote-command-substitution`                        |       43 |      10 |       8 |              2 |      0 |
| `no-unsafe-finally`                                 |       42 |      10 |      10 |              0 |      0 |
| `attribute-allowed-values`                          |       35 |      10 |       5 |              5 |      0 |
| `no-self-assign`                                    |       34 |      10 |       6 |              1 |      3 |
| `undefined-export`                                  |       32 |      10 |       9 |              0 |      1 |
| `mutable-argument-default`                          |       30 |      10 |       9 |              1 |      0 |
| `no-empty-pattern`                                  |       29 |      10 |      10 |              0 |      0 |
| `redundant-tuple-in-exception-handler`              |       28 |      10 |      10 |              0 |      0 |
| `no-duplicate-keys`                                 |       27 |      10 |      10 |              0 |      0 |
| `copy-from-unknown-stage`                           |       26 |      10 |       0 |             10 |      0 |
| `json-cmd-entrypoint`                               |       25 |      10 |      10 |              0 |      0 |
| `invalid-escape-sequence`                           |       24 |      10 |      10 |              0 |      0 |
| `no-empty-links`                                    |       23 |      10 |       7 |              3 |      0 |
| `no-missing-space-atx`                              |       22 |      10 |       0 |             10 |      0 |
| `no-duplicate-case`                                 |       21 |      10 |       0 |              7 |      3 |
| `no-missing-references`                             |       20 |      10 |       0 |             10 |      0 |
| `no-debugger`                                       |       19 |      10 |       8 |              2 |      0 |
| `invalid-property-value`                            |       19 |      10 |       5 |              5 |      0 |
| `no-broad-catch`                                    |       18 |      10 |      10 |              0 |      0 |
| `no-invalid-position-at-import-rule`                |       17 |      10 |       0 |             10 |      0 |
| `shadowed-variable`                                 |       16 |      10 |      10 |              0 |      0 |
| `no-loss-of-precision`                              |       16 |      10 |      10 |              0 |      0 |
| `forward-annotation-syntax-error`                   |       16 |      10 |       0 |             10 |      0 |
| `no-eval`                                           |       14 |      10 |      10 |              0 |      0 |
| `getter-return`                                     |       13 |      10 |       1 |              0 |      9 |
| `no-sparse-arrays`                                  |       12 |      10 |      10 |              0 |      0 |
| `quote-at-expansion`                                |       11 |      10 |      10 |              0 |      0 |
| `no-compare-neg-zero`                               |       10 |      10 |       8 |              0 |      2 |
| `no-duplicate-id`                                   |        9 |       9 |       5 |              0 |      4 |
| `no-deprecated-attr`                                |        9 |       9 |       9 |              0 |      0 |
| `hasattr-call`                                      |        8 |       8 |       1 |              7 |      0 |
| `pipefail-shell`                                    |        8 |       8 |       8 |              0 |      0 |
| `ineffective-access-modifier`                       |        8 |       8 |       8 |              0 |      0 |
| `type-comparison`                                   |        7 |       7 |       7 |              0 |      0 |
| `assert-false`                                      |        7 |       7 |       7 |              0 |      0 |
| `test-and-or`                                       |        7 |       7 |       7 |              0 |      0 |
| `string-dot-format-missing-arguments`               |        7 |       7 |       0 |              0 |      7 |
| `no-invalid-position-declaration`                   |        7 |       7 |       0 |              7 |      0 |
| `no-import-assign`                                  |        7 |       7 |       7 |              0 |      0 |
| `cached-method`                                     |        6 |       6 |       6 |              0 |      0 |
| `no-misleading-character-class`                     |        6 |       6 |       1 |              1 |      4 |
| `string-dot-format-extra-positional-arguments`      |        6 |       6 |       6 |              0 |      0 |
| `no-regex-spaces`                                   |        6 |       6 |       6 |              0 |      0 |
| `invalid-runs-on`                                   |        6 |       6 |       0 |              6 |      0 |
| `bare-raise-outside-handler`                        |        5 |       5 |       0 |              0 |      5 |
| `no-unexpected-multiline`                           |        5 |       5 |       5 |              0 |      0 |
| `string-dot-format-extra-named-arguments`           |        5 |       5 |       5 |              0 |      0 |
| `no-class-assign`                                   |        4 |       4 |       4 |              0 |      0 |
| `no-dupe-else-if`                                   |        4 |       4 |       3 |              1 |      0 |
| `declaration-block-no-duplicate-custom-properties`  |        4 |       4 |       4 |              0 |      0 |
| `use-isnan`                                         |        4 |       4 |       4 |              0 |      0 |
| `media-feature-name-no-unknown`                     |        3 |       3 |       3 |              0 |      0 |
| `no-shadow-restricted-names`                        |        3 |       3 |       0 |              0 |      3 |
| `no-irregular-whitespace`                           |        3 |       3 |       3 |              0 |      0 |
| `declaration-block-no-shorthand-property-overrides` |        3 |       3 |       3 |              0 |      0 |
| `use-before-define`                                 |        3 |       3 |       0 |              0 |      3 |
| `no-dupe-class-members`                             |        3 |       3 |       0 |              0 |      3 |
| `find-xargs-print0`                                 |        2 |       2 |       0 |              0 |      2 |
| `no-const-assign`                                   |        2 |       2 |       2 |              0 |      0 |
| `empty-title`                                       |        2 |       2 |       2 |              0 |      0 |
| `mixed-regexp-capture-types`                        |        2 |       2 |       2 |              0 |      0 |
| `iterate-ls-output`                                 |        2 |       2 |       2 |              0 |      0 |
| `is-literal`                                        |        2 |       2 |       2 |              0 |      0 |
| `percent-format-extra-named-arguments`              |        2 |       2 |       2 |              0 |      0 |
| `percent-format-missing-argument`                   |        2 |       2 |       2 |              0 |      0 |
| `valid-typeof`                                      |        2 |       2 |       0 |              0 |      2 |
| `inline-comment`                                    |        1 |       1 |       1 |              0 |      0 |
| `no-process`                                        |        1 |       1 |       1 |              0 |      0 |
| `require-default-prop`                              |        1 |       1 |       1 |              0 |      0 |
| `no-secret-in-env`                                  |        1 |       1 |       0 |              1 |      0 |
| `function-linear-gradient-no-nonstandard-direction` |        1 |       1 |       1 |              0 |      0 |
| `doctype-html`                                      |        1 |       1 |       1 |              0 |      0 |
| `no-ls-grep`                                        |        1 |       1 |       1 |              0 |      0 |
| `invalid-expression`                                |        1 |       1 |       1 |              0 |      0 |
| `late-future-import`                                |        1 |       1 |       0 |              0 |      1 |
| `useless-access-modifier`                           |        1 |       1 |       1 |              0 |      0 |
| `no-async-promise-executor`                         |        1 |       1 |       1 |              0 |      0 |
| `trap-expands-now`                                  |        1 |       1 |       1 |              0 |      0 |
| `no-invalid-double-slash-comments`                  |        1 |       1 |       1 |              0 |      0 |
| `no-octal`                                          |        1 |       1 |       1 |              0 |      0 |
| **all 105 rules**                                   |    17008 |     725 |     472 |            160 |     93 |

## Not run

- Meaning change: no reference outputs in this sweep.
- Reduction stopped at a budget for the big inputs (find the partial results in `firstuse/reduced*/`): the 1.1 MB `dist/index.js` and the 79 KB select2 bundle, and the unstable files listed in finding 8.
- Lint verdicts are judged from five lines of context per sample; unsure rows need the full file.
- The Django `location__point__union` sample of `undefined-variable` did not reproduce in a standalone file; it is counted as unsure.
