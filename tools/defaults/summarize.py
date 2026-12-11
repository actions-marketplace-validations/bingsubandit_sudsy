#!/usr/bin/env python3
"""summarize.py: merges reference.toml and the presets into data/<section>.json ("reference") and writes
data/<section>.md (one table per language: option, current default, sweep winner with margin, config counts,
reference defaults, signal) and data/cross-language.md (the shared keys)."""

import glob
import json
import os
import tomllib

import yaml

from lib import DATA, HERE, ROOT, schema_options

KEEPISH = {"keep", "preserve", "auto", "inherit", "no_change", "leave", "consistent"}
MONOTONE = {"line_width", "max_blank_lines"}
NONE_PCT, WEAK_PCT, LOSS_PCT = 0.3, 3.0, 3.0
SHARED = [
    "indent_size",
    "indent_style",
    "line_width",
    "quote_style",
    "single_quote",
    "semi",
    "trailing_commas",
    "bracket_spacing",
    "final_newline",
    "max_blank_lines",
]


def presets():
    """{section: {option: {preset name: value}}} of the format options that presets set."""
    out = {}
    for p in glob.glob(os.path.join(ROOT, "crates", "lang-*", "presets", "*.yaml")):
        name = (
            os.path.basename(os.path.dirname(os.path.dirname(p))).removeprefix("lang-")
            + "/"
            + os.path.basename(p)[:-5]
        )
        try:
            d = yaml.safe_load(open(p)) or {}
        except Exception:
            continue
        tops = {
            k: v
            for k, v in d.items()
            if isinstance(v, dict) and isinstance(v.get("format"), dict)
        }
        for sec, v in tops.items():
            for o, val in v["format"].items():
                out.setdefault(sec, {}).setdefault(o, {})[name] = val
        if isinstance(d.get("format"), dict):  # shared keys: every language of the preset's crate
            lang = name.split("/")[0]
            for o, val in d["format"].items():
                out.setdefault(lang, {}).setdefault(o, {})[name] = val
    return out


def analyse(e):
    """winner, margin, signal, default loss of one swept option."""
    vals = e["values"]
    cand = {
        k: v for k, v in vals.items() if k not in KEEPISH and not v.get("cfg_error")
    } or {k: v for k, v in vals.items() if not v.get("cfg_error")}
    if len(cand) < 2:
        return None
    order = sorted(cand.items(), key=lambda kv: (kv[1]["lines"], kv[1]["changed"]))
    best, second, worst = order[0], order[1], order[-1]
    d = (
        str(e["default"]).lower()
        if isinstance(e["default"], bool)
        else str(e["default"])
    )
    spread = 100.0 * (worst[1]["lines"] - best[1]["lines"]) / max(1, worst[1]["lines"])
    margin = (
        100.0 * (second[1]["lines"] - best[1]["lines"]) / max(1, second[1]["lines"])
    )
    signal = "none" if spread < NONE_PCT else "weak" if spread < WEAK_PCT else "clear"
    tie = [
        k
        for k, v in order
        if v["lines"] == best[1]["lines"] and v["changed"] == best[1]["changed"]
    ]
    dl = vals.get(d)
    loss = (
        100.0 * (dl["lines"] - best[1]["lines"]) / max(1, dl["lines"])
        if dl and not dl.get("cfg_error") and d not in KEEPISH
        else None
    )
    return {
        "winner": best[0],
        "tie": tie,
        "margin": round(margin, 2),
        "spread": round(spread, 2),
        "signal": signal,
        "default_loss": None if loss is None else round(loss, 2),
    }


def joint_winner(j):
    ok = {k: v for k, v in j.items() if not v.get("cfg_error")}
    return min(ok, key=lambda k: ok[k]["lines"]) if ok else ""


def fmt_cfg(c):
    vs = sorted(c.items(), key=lambda kv: -kv[1]["projects"])
    return ", ".join(f"{v}:{x['projects']}" for v, x in vs[:4]) + (
        " ..." if len(vs) > 4 else ""
    )


def fmt_ref(r):
    return "; ".join(
        f"{k}={str(v).lower() if isinstance(v, bool) else v}" for k, v in r.items()
    )


def build(section, ref, pre):
    p = os.path.join(DATA, f"{section}.json")
    data = json.load(open(p))
    r = ref.get(section, {})
    refopts = {}
    for o, srcs in (r.get("options") or {}).items():
        refopts[o] = dict(srcs)
    for o, ps in pre.get(section, {}).items():
        refopts.setdefault(o, {}).update({"preset:" + k: v for k, v in ps.items()})
    data["reference"] = {
        "tool": r.get("tool_name", ""),
        "guides": r.get("guides", {}),
        "options": refopts,
    }
    sw = data.get("sweep", {})
    rows = []
    opts = schema_options().get(section, {})
    analysed = {}
    for o, e in sw.get("options", {}).items():
        a = analyse(e)
        analysed[o] = a
    data["analysis"] = analysed
    with open(p, "w", newline="\n") as f:
        json.dump(data, f, indent=1, sort_keys=True)
    # markdown
    m = sw.get("meta", {})
    cfg = data.get("configs", {})
    L = [f"# {section}: evidence for the format defaults", ""]
    if "unavailable" in m:
        L += [f"Sweep not run: {m['unavailable'][:160]}", ""]
    else:
        L.append(
            f"Corpus: {m.get('projects')} of {m.get('projects_listed')} projects, {m.get('files_swept')} files swept ({m.get('files_rejected')} rejected by the formatter). "
            f"Under the defaults {m.get('baseline_changed')} files and {m.get('baseline_lines')} lines change (the offset every value shares). "
            f"{m.get('runs')} runs in {m.get('runtime_s')} s with `{m.get('sudsy')}`."
        )
        if (m.get("files_swept") or 0) < 60:
            L.append("")
            L.append("Small corpus (under 60 files): read the sweep as a hint only.")
    L += [
        "",
        f"Configs: {cfg.get('projects_with_config')} of {cfg.get('projects')} projects have a config file of a tool that maps to an option ({', '.join(f'{t} {n}' for t, n in cfg.get('tool_projects', {}).items()) or 'none'}).",
        f"Reference tool: {data['reference']['tool'] or 'none'}; guides: {', '.join(data['reference']['guides'].values()) or 'none'}.",
        "",
        "Sweep: lines changed per value (lower is closer to the code as written); the margin is the winner against the runner-up, the spread the best against the worst value; "
        "`keep`-like values (preserve, auto, keep) are left out of the winner. Signal: none (spread under 0.3%), weak (under 3%), clear. "
        "`loss` is how many more lines the current default changes than the winner.",
        "",
        "| option | default | winner (margin) | loss | signal | configs (value:projects) | reference | note |",
        "|---|---|---|---|---|---|---|---|",
    ]
    for o in sorted(opts):
        d = opts[o]
        if d.get("type") == "array":
            rows.append(f"| {o} | {d.get('default')} | not swept (list) | | | | | |")
            continue
        a = analysed.get(o)
        cfgo = cfg.get("options", {}).get(o)
        refo = refopts.get(o)
        if a is None:
            w = "no run" if "unavailable" in m else "all runs failed"
            rows.append(
                f"| {o} | {d.get('default')} | {w} | | | {fmt_cfg(cfgo) if cfgo else ''} | {fmt_ref(refo) if refo else ''} | |"
            )
            continue
        errs = [k for k, v in sw["options"][o]["values"].items() if v.get("cfg_error")]
        note = ("crash/config error at " + ", ".join(errs)) if errs else ""
        if o in MONOTONE:
            note = (
                note + "; " if note else ""
            ) + "monotone: a larger value keeps more of the source"
        w = a["winner"] + (
            f" (tie: {', '.join(a['tie'])})"
            if len(a["tie"]) > 1
            else f" ({a['margin']}%)"
        )
        dflt = (
            str(d.get("default")).lower()
            if isinstance(d.get("default"), bool)
            else d.get("default")
        )
        mark = (
            " **<**"
            if a["signal"] != "none"
            and a["winner"] != str(dflt)
            and (a["default_loss"] or 0) >= LOSS_PCT
            else ""
        )
        rows.append(
            f"| {o} | {dflt} | {w}{mark} | {a['default_loss'] if a['default_loss'] is not None else ''}% | {a['signal']} | {fmt_cfg(cfgo) if cfgo else ''} | {fmt_ref(refo) if refo else ''} | {note} |"
        )
    L += rows
    j = sw.get("joint_indent")
    if j:
        L += [
            "",
            "Indentation, style and width swept together (lines changed; the default is the pair of the two defaults):",
            "",
            "| " + " | ".join(j) + " | winner |",
            "|" + "---|" * (len(j) + 1),
            "| "
            + " | ".join(str(v["lines"]) for v in j.values())
            + f" | {joint_winner(j)} |",
        ]
    with open(os.path.join(DATA, f"{section}.md"), "w", newline="\n") as f:
        f.write("\n".join(L) + "\n")
    return data


def cross(all_data):
    schema = schema_options()
    L = [
        "# Shared keys across languages",
        "",
        "Per key and language: the current default, the sweep winner (signal; `<` marks a clear signal against the default), "
        "the config files' majority (value:projects) and the reference tool's / guides' values. Generated by `summarize.py`.",
        "",
    ]
    for key in SHARED:
        L += [
            f"## {key}",
            "",
            "| language | default | sweep winner | signal | configs | reference |",
            "|---|---|---|---|---|---|",
        ]
        for sec in sorted(all_data):
            if key not in schema.get(sec, {}):
                continue
            d = all_data[sec]
            e = d.get("sweep", {}).get("options", {}).get(key)
            a = d.get("analysis", {}).get(key)
            dflt = schema[sec][key].get("default")
            dflt = str(dflt).lower() if isinstance(dflt, bool) else dflt
            win = sig = ""
            if a:
                win = a["winner"] + ("" if len(a["tie"]) == 1 else " (tie)")
                sig = a["signal"] + (
                    " <"
                    if a["signal"] != "none"
                    and a["winner"] != str(dflt)
                    and (a["default_loss"] or 0) >= LOSS_PCT
                    else ""
                )
            elif e is None:
                win = "n/a"
            c = d.get("configs", {}).get("options", {}).get(key)
            r = d.get("reference", {}).get("options", {}).get(key)
            L.append(
                f"| {sec} | {dflt} | {win} | {sig} | {fmt_cfg(c) if c else ''} | {fmt_ref(r) if r else ''} |"
            )
        L.append("")
    L += [
        "## indentation, style and width together",
        "",
        "Lines changed per pair (current default marked `*`); `tab` is indent_style tab.",
        "",
        "| language | default | space2 | space4 | space8 | tab | winner |",
        "|---|---|---|---|---|---|---|",
    ]
    for sec in sorted(all_data):
        j = all_data[sec].get("sweep", {}).get("joint_indent")
        if not j:
            continue
        o = schema.get(sec, {})
        dstyle, dsize = o["indent_style"].get("default"), o["indent_size"].get(
            "default"
        )
        dk = "tab" if dstyle == "tab" else f"space{dsize}"
        cells = [
            f"{j[k]['lines']}{'*' if k == dk else ''}" if k in j else ""
            for k in ("space2", "space4", "space8", "tab")
        ]
        L.append(f"| {sec} | {dk} | " + " | ".join(cells) + f" | {joint_winner(j)} |")
    L.append("")
    with open(os.path.join(DATA, "cross-language.md"), "w", newline="\n") as f:
        f.write("\n".join(L))


def main():
    with open(os.path.join(HERE, "reference.toml"), "rb") as f:
        ref = tomllib.load(f)
    pre = presets()
    all_data = {}
    for p in sorted(glob.glob(os.path.join(DATA, "*.json"))):
        sec = os.path.basename(p)[:-5]
        all_data[sec] = build(sec, ref, pre)
    cross(all_data)
    print(f"{len(all_data)} languages summarized")


if __name__ == "__main__":
    main()
