#!/usr/bin/env python3
"""configs.py SECTION...|all: counts the explicit values of the formatter tools' config files (fetch.py leaves them in
WORK/confs/<project>/) that map to a Sudsy option of the section, per project. The mapping is data: config_map.toml.
The result goes to data/<section>.json under "configs"."""

import configparser
import fnmatch
import json
import os
import re
import sys
import tomllib
from collections import defaultdict

import yaml

from lib import DATA, HERE, WORK, load_repos, schema_options, split_pin


def strip_json_comments(s):
    out, i, n, in_str = [], 0, len(s), False
    while i < n:
        c = s[i]
        if in_str:
            out.append(c)
            if c == "\\":
                out.append(s[i + 1 : i + 2])
                i += 1
            elif c == '"':
                in_str = False
        elif c == '"':
            in_str = True
            out.append(c)
        elif s.startswith("//", i):
            while i < n and s[i] != "\n":
                i += 1
            continue
        elif s.startswith("/*", i):
            j = s.find("*/", i + 2)
            i = n if j < 0 else j + 1
        else:
            out.append(c)
        i += 1
    return re.sub(r",(\s*[}\]])", r"\1", "".join(out))


def parse_json(text):
    try:
        return json.loads(text)
    except Exception:
        return json.loads(strip_json_comments(text))


def parse_ini(text):
    cp = configparser.RawConfigParser(
        strict=False, allow_no_value=True, interpolation=None
    )
    cp.optionxform = str
    cp.read_string(text)
    return {s: dict(cp.items(s)) for s in cp.sections()}


def parse_file(path, fmt):
    text = open(path, encoding="utf8", errors="replace").read()
    ext = (
        path.rsplit(".", 1)[-1].lower()
        if "." in os.path.basename(path).lstrip(".")
        else ""
    )
    if fmt == "auto":
        fmt = {
            "json": "json",
            "jsonc": "json",
            "json5": "json",
            "yaml": "yaml",
            "yml": "yaml",
            "toml": "toml",
            "js": "js",
            "cjs": "js",
            "mjs": "js",
            "ts": "js",
        }.get(ext, "")
    if fmt == "json":
        return parse_json(text)
    if fmt == "yaml":
        return next(iter(yaml.safe_load_all(text)), None)
    if fmt == "toml":
        return tomllib.loads(text)
    if fmt == "ini":
        return parse_ini(text)
    if fmt == "":  # `.prettierrc`: JSON or YAML
        try:
            return parse_json(text)
        except Exception:
            return next(iter(yaml.safe_load_all(text)), None)
    return text  # js, php: regex on the text


def lookup(d, parts):
    """Walk a `/` path through nested dicts; a key may itself hold `/` (RuboCop's `Layout/LineLength`)."""
    if not parts:
        return d
    if not isinstance(d, dict):
        return None
    for j in range(len(parts), 0, -1):
        k = "/".join(parts[:j])
        if k in d:
            r = lookup(d[k], parts[j:])
            if r is not None:
                return r
    return None


def norm(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, (int, float)):
        return str(v)
    if isinstance(v, str):
        return v.strip().lower()
    return None


def regex_value(text, key, php):
    k = re.escape(key.rsplit("/", 1)[-1])
    if php:
        m = re.search(
            r"""['"]%s['"]\s*=>\s*(true|false|\[|array\(|'[^']*'|"[^"]*")""" % k, text
        )
        if not m:
            return None
        v = m.group(1)
        return "array" if v in ("[", "array(") else v.strip("'\"").lower()
    m = re.search(
        r"""(?<![\w.])['"]?%s['"]?\s*[:=]\s*(true|false|-?\d+|'[^']*'|"[^"]*")""" % k,
        text,
    )
    return m.group(1).strip("'\"").lower() if m else None


def to_option(raw, mapping, d):
    """The Sudsy value of a tool value, or None when it does not map."""
    if raw is None:
        return None
    if mapping is not None:
        raw = mapping.get(raw)
        if raw is None:
            return None
    t = d.get("type")
    if t == "boolean":
        return raw if raw in ("true", "false") else None
    if t == "integer":
        try:
            n = int(raw)
        except ValueError:
            return None
        return str(n) if d.get("minimum", 0) <= n <= d.get("maximum", 10**9) else None
    if "enum" in d:
        return raw if raw in [str(x).lower() for x in d["enum"]] else None
    return None


def glob_re(g):
    out, i = "", 0
    while i < len(g):
        c = g[i]
        if g.startswith("**", i):
            out += ".*"
            i += 2
            continue
        if c == "*":
            out += "[^/]*"
        elif c == "?":
            out += "[^/]"
        elif c == "{":
            j = g.find("}", i)
            if j < 0:
                out += re.escape(c)
            else:
                out += (
                    "(?:"
                    + "|".join(re.escape(p) for p in g[i + 1 : j].split(","))
                    + ")"
                )
                i = j
        elif c == "[":
            j = g.find("]", i)
            if j < 0:
                out += re.escape(c)
            else:
                out += "[" + g[i + 1 : j].replace("!", "^", 1) + "]"
                i = j
        else:
            out += re.escape(c)
        i += 1
    return re.compile(out + "$")


def reps(sec):
    r = []
    for e in sec.get("exts", []):
        r.append("x." + e)
    for n in sec.get("names", []):
        r.append(n.replace("*", "x"))
    if "path_re" in sec:
        r.append(".github/workflows/x.yml")
    return r


def editorconfig_hits(text, rep_names):
    """[(generic?, key, value)] of the headers that cover a file of the section."""
    hits, header = [], None
    for line in text.splitlines():
        line = line.strip()
        if not line or line[0] in "#;":
            continue
        if line.startswith("[") and line.endswith("]"):
            header = line[1:-1]
            continue
        m = re.match(r"([^=:]+?)\s*[=:]\s*(.*)$", line)
        if not m or header is None:
            continue
        pat = header
        try:
            rx = glob_re(pat.lstrip("/"))
        except re.error:
            continue
        for rn in rep_names:
            target = rn if "/" in pat else rn.rsplit("/", 1)[-1]
            if rx.match(target):
                hits.append(
                    (
                        header in ("*", "**", "**/*"),
                        m.group(1).lower(),
                        m.group(2).strip().lower().split(" #")[0].split(" ;")[0],
                    )
                )
                break
    return hits


def scan_section(section, cfg, tools, opts):
    sec = cfg[section]
    keys = [split_pin(r)[0].replace("/", "__") for r in sec["repos"]]
    keys = [k for k in keys if os.path.isdir(os.path.join(WORK, "confs", k))]
    counts = defaultdict(
        lambda: defaultdict(lambda: defaultdict(set))
    )  # option -> value -> tool -> projects
    unmapped = defaultdict(lambda: defaultdict(set))
    tool_files = defaultdict(set)
    any_conf = set()
    rep_names = reps(sec)
    for key in keys:
        base = os.path.join(WORK, "confs", key)
        for dp, _, fns in os.walk(base):
            for fn in fns:
                path = os.path.join(dp, fn)
                for tool in tools:
                    if not any(fnmatch.fnmatchcase(fn, g) for g in tool["files"]):
                        continue
                    tsecs = tool["sections"]
                    if tsecs != "*" and section not in tsecs:
                        continue
                    try:
                        data = parse_file(
                            path,
                            tool["fmt"] if tool["fmt"] != "editorconfig" else "none",
                        )
                    except Exception:
                        continue
                    rel = path[len(base) + 1 :]
                    prefix = tool.get("prefixes", {}).get(fn, "")
                    found = False
                    pairs = []  # (tool label, key, raw value)
                    if tool["fmt"] == "editorconfig":
                        for generic, k, v in editorconfig_hits(data, rep_names):
                            pairs.append(
                                (tool["name"] + ("[*]" if generic else ""), k, v)
                            )
                    else:
                        for k in tool["keys"]:
                            full = (prefix + "/" + k) if prefix else k
                            if isinstance(data, str):
                                raw = regex_value(data, full, tool["fmt"] == "php")
                            elif tool["fmt"] == "ini":
                                sect, _, kk = full.rpartition("/")
                                raw = (
                                    norm(data.get(sect, {}).get(kk))
                                    if isinstance(data, dict)
                                    else None
                                )
                            else:
                                raw = (
                                    norm(lookup(data, full.split("/")))
                                    if isinstance(data, (dict, list))
                                    else None
                                )
                            if raw is not None:
                                pairs.append((tool["name"], k, raw))
                    for label, k, raw in pairs:
                        specs = tool["keys"].get(k)
                        if specs is None:
                            continue
                        for spec in specs if isinstance(specs, list) else [specs]:
                            if "sections" in spec and section not in spec["sections"]:
                                continue
                            opt = spec["option"]
                            if opt not in opts:
                                continue
                            found = True
                            mapping = (
                                {a.lower(): b for a, b in spec["map"].items()}
                                if "map" in spec
                                else None
                            )
                            val = to_option(raw, mapping, opts[opt])
                            if val is None:
                                unmapped[opt][raw].add(key)
                            else:
                                counts[opt][val][label].add(key)
                    if found:
                        tool_files[tool["name"]].add(key)
                        any_conf.add(key)
    out = {
        "projects": len(keys),
        "projects_with_config": len(any_conf),
        "tool_projects": {t: len(s) for t, s in sorted(tool_files.items())},
        "options": {},
        "unmapped": {},
    }
    for opt, vals in counts.items():
        out["options"][opt] = {
            v: {
                "projects": len(set().union(*t.values())),
                "tools": {k: len(s) for k, s in sorted(t.items())},
            }
            for v, t in sorted(vals.items())
        }
    for opt, vals in unmapped.items():
        out["unmapped"][opt] = {
            v: len(s) for v, s in sorted(vals.items(), key=lambda kv: -len(kv[1]))[:8]
        }
    return out


def main(argv):
    cfg = load_repos()
    with open(os.path.join(HERE, "config_map.toml"), "rb") as f:
        tools = tomllib.load(f)["tool"]
    schema = schema_options()
    for t in tools:
        for k, specs in t["keys"].items():
            for spec in specs if isinstance(specs, list) else [specs]:
                for s in spec.get("sections") or (
                    schema.keys() if t["sections"] == "*" else t["sections"]
                ):
                    if (
                        s in schema
                        and spec["option"] not in schema[s]
                        and spec.get("sections")
                    ):
                        sys.exit(
                            f"config_map.toml: {t['name']} {k}: section {s} has no option {spec['option']}"
                        )
    secs = list(cfg) if argv == ["all"] else argv
    os.makedirs(DATA, exist_ok=True)
    for s in secs:
        res = scan_section(s, cfg, tools, schema.get(s, {}))
        p = os.path.join(DATA, f"{s}.json")
        data = json.load(open(p)) if os.path.exists(p) else {"section": s}
        data["configs"] = res
        with open(p, "w", newline="\n") as f:
            json.dump(data, f, indent=1, sort_keys=True)
        print(
            f"{s}: {res['projects']} projects, {res['projects_with_config']} with a mapped config, {sum(len(v) for v in res['options'].values())} option values"
        )


if __name__ == "__main__":
    main(sys.argv[1:])
