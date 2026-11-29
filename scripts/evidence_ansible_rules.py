"""Verdicts of the ansible-lint 26.11.1 findings over the Ansible corpus (docs/ai/design/ansible.md), read from 3 to 4 findings per frequent rule.

RULE {code: (needs, verdict, note)}: needs `line` (the node or line), `file` (the whole file), `flow` (other files: the role name from the path, tasks of the role);
verdict keep / taste / bug / env / artifact. A note starting with `*` marks a rule judged by name and message only (under 60 findings).
FAMILY {code: Sudsy mechanism}: `yamllint` = the yamllint-equivalent rules and the formatter; `module table` = pattern rules over a data table of module names.
"""

RULE = {
    "fqcn[action-core]": (
        "file",
        "keep",
        "module key of a task is a short ansible.builtin name; data: the ~70 builtin names and their redirects",
    ),
    "fqcn[action]": (
        "file",
        "env",
        "module name of an installed collection: the name to FQCN table comes from the collections (94 installed in the full run); none without them",
    ),
    "fqcn[canonical]": ("file", "env", "*alias of a module renamed in a collection"),
    "name[missing]": ("line", "keep", "task or block without `name`"),
    "name[casing]": (
        "line",
        "taste",
        "name starts with a lowercase letter; the corpus style of tests and roles",
    ),
    "name[template]": (
        "line",
        "taste",
        "Jinja in the middle of a name; needs a Jinja tokenizer",
    ),
    "name[play]": (
        "line",
        "keep",
        "*play without name; 8 of 19 in a test fixture of ansible-navigator",
    ),
    "var-naming[no-role-prefix]": (
        "flow",
        "taste",
        "variable of a role without the role name as prefix; role name from the path; test targets count as roles",
    ),
    "var-naming[pattern]": ("line", "keep", "name against ^[a-z_][a-z0-9_]*$"),
    "var-naming[read-only]": ("line", "keep", "*set_fact of a reserved name"),
    "var-naming[no-reserved]": (
        "line",
        "keep",
        "*name of a Python keyword or playbook keyword; data: list from ansible-core",
    ),
    "yaml[truthy]": (
        "line",
        "keep",
        "yamllint truthy: yes, no, True; Sudsy ambiguous-booleans",
    ),
    "yaml[indentation]": (
        "file",
        "keep",
        "yamllint indentation (sequences must be indented under a key); Prettier writes it",
    ),
    "yaml[line-length]": (
        "line",
        "keep",
        "yamllint line-length 160 by the ansible-lint config; Sudsy max-line-length",
    ),
    "yaml[brackets]": (
        "line",
        "keep",
        "yamllint braces/brackets, one space inside braces allowed, none in brackets",
    ),
    "yaml[colons]": ("line", "keep", "yamllint colons"),
    "yaml[octal-values]": (
        "line",
        "keep",
        "mode: 0755 (forbid implicit octal); Sudsy no-octal-values",
    ),
    "yaml[comments]": ("line", "keep", "yamllint comments: starting space"),
    "yaml[trailing-spaces]": (
        "line",
        "keep",
        "yamllint trailing-spaces; Sudsy no-trailing-whitespace",
    ),
    "yaml[empty-lines]": ("line", "keep", "yamllint empty-lines"),
    "yaml[new-line-at-end-of-file]": (
        "file",
        "keep",
        "yamllint new-line-at-end-of-file",
    ),
    "no-changed-when": (
        "line",
        "keep",
        "command/shell/raw task without changed_when, creates, removes; ~12 module names",
    ),
    "no-free-form": (
        "line",
        "keep",
        "`module: key=value` text; the command family is exempt (module table)",
    ),
    "risky-file-permissions": (
        "line",
        "keep",
        "file, copy, template ... without mode or with an unquoted octal; module table",
    ),
    "jinja[spacing]": (
        "line",
        "taste",
        "warn-list by default in ansible-lint; spacing of {{ }} and operators: needs a Jinja tokenizer (a formatter of expressions for the fix)",
    ),
    "jinja[invalid]": ("line", "keep", "*Jinja syntax error; needs a Jinja parser"),
    "key-order[task]": (
        "line",
        "taste",
        "name first, block/rescue/always last; keys are facts of the file",
    ),
    "ignore-errors": (
        "line",
        "taste",
        "ignore_errors: true without a reason; advice of the tool",
    ),
    "role-name[path]": (
        "line",
        "keep",
        "role: with a path in it; 67 findings in one project (kubespray)",
    ),
    "risky-shell-pipe": (
        "line",
        "keep",
        "shell string with a pipe and no pipefail; needs the shell parser (shell leg exists)",
    ),
    "internal-error": (
        "file",
        "bug",
        "ansible-playbook --syntax-check exits 1 and the tool reports its own failure",
    ),
    "syntax-check[specific]": (
        "flow",
        "env",
        "ansible-playbook --syntax-check: roles not found, undefined or invalid keywords; needs ansible-core and the roles installed",
    ),
    "syntax-check[unknown-module]": (
        "flow",
        "env",
        "module of a collection that is not installed (75 without the collections, 1 with them)",
    ),
    "args[module]": (
        "line",
        "env",
        "module argument specs of installed collections (required, choices, types); no collection no finding",
    ),
    "schema[meta]": (
        "file",
        "keep",
        "JSON schema of meta/main.yml (min_ansible_version must be a string); schema data",
    ),
    "schema[tasks]": (
        "file",
        "keep",
        "JSON schema of tasks (become_method values, `include` removed); schema data",
    ),
    "schema[role-arg-spec]": ("file", "keep", "*JSON schema of argument_specs.yml"),
    "schema[meta-runtime]": ("file", "keep", "*JSON schema of meta/runtime.yml"),
    "command-instead-of-shell": ("line", "keep", "shell without a shell feature"),
    "command-instead-of-module": (
        "line",
        "keep",
        "git, systemctl, curl ... in command; module table",
    ),
    "no-handler": ("line", "keep", "when: x.changed"),
    "package-latest": ("line", "keep", "*state: latest of a package module"),
    "latest[git]": ("line", "keep", "*git with version: HEAD"),
    "literal-compare": ("line", "keep", "*== true"),
    "no-jinja-when": ("line", "keep", "*when with {{ }}"),
    "deprecated-local-action": ("line", "keep", "*local_action"),
    "deprecated-module": (
        "line",
        "env",
        "*list of deprecated modules from the installed collections",
    ),
    "partial-become[task]": ("line", "keep", "*become_user without become"),
    "run-once[task]": ("line", "keep", "*run_once with the free strategy"),
    "meta-incorrect": (
        "file",
        "keep",
        "default galaxy_info values left (company, author)",
    ),
    "meta-no-tags": ("file", "keep", "*galaxy_tags format"),
    "meta-runtime[unsupported-version]": (
        "file",
        "env",
        "*requires_ansible against the versions supported today (date dependent)",
    ),
    "complexity[tasks]": ("file", "keep", "*more than 100 tasks"),
    "warning[outdated-tag]": ("file", "env", "*tag of a rule that was renamed"),
}
FAMILY = {c: "yamllint family (exists)" for c in RULE if c.startswith("yaml[")}
FAMILY.update(
    {
        c: "module table + pattern-rules"
        for c in (
            "fqcn[action-core]",
            "no-free-form",
            "risky-file-permissions",
            "no-changed-when",
            "command-instead-of-module",
            "command-instead-of-shell",
            "package-latest",
        )
    }
)
FAMILY.update(
    {
        c: "Jinja tokenizer + pattern-rules"
        for c in ("jinja[spacing]", "jinja[invalid]", "name[template]")
    }
)
