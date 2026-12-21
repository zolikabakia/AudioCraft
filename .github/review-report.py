#!/usr/bin/env python3
"""Turn `cargo clippy --message-format=json` and `cargo audit --json` output into a Markdown
fix list for this project's own code (vendor/ is skipped).

    python review-report.py clippy.json [audit.json [full.md]] > report.md

The report printed is cut to fit a GitHub issue; `full.md`, when given, gets the whole list (the
workflow uploads it as the run's `review-report` artifact; ISSUES #583).
"""
import collections
import glob
import json
import os
import sys
from urllib.parse import quote

LIMIT = 60000
# lints that point at likely bugs or dead code rather than style: listed first
FIRST = {"error", "dead_code", "unused_variables", "unused_imports", "unused_mut", "unreachable_code",
         "clippy::neg_cmp_op_on_partial_ord", "clippy::approx_constant", "clippy::drop_non_drop",
         "clippy::excessive_precision", "clippy::int_plus_one", "clippy::manual_clamp",
         "clippy::suspicious_arithmetic_impl", "clippy::float_cmp", "clippy::unwrap_used",
         "clippy::indexing_slicing", "clippy::cast_possible_truncation", "clippy::let_underscore_future",
         "clippy::await_holding_lock", "clippy::mut_from_ref", "clippy::not_unsafe_ptr_arg_deref",
         "clippy::uninit_vec", "clippy::while_immutable_condition", "clippy::never_loop"}  # GitHub issue bodies hold 65536 characters


def clippy(path):
    """The findings, and whether clippy ran at all: cargo ends a build with `build-finished`;
    without it, or a failed build with no error in our own code, cargo stopped before compiling
    (Cargo.lock out of date, a vendored crate missing) and "0 findings" would be untrue."""
    seen, items = set(), []
    finished, success = False, False
    try:
        lines = open(path, encoding="utf-8", errors="replace").readlines()
    except OSError:
        lines = []
    for line in lines:
        try:
            m = json.loads(line)
        except ValueError:
            continue
        if m.get("reason") == "build-finished":
            finished, success = True, bool(m.get("success"))
            continue
        if m.get("reason") != "compiler-message":
            continue
        msg = m["message"]
        if msg.get("level") not in ("warning", "error"):
            continue
        spans = [s for s in msg.get("spans", []) if s.get("is_primary")]
        if not spans:
            continue
        s = spans[0]
        f = s["file_name"].replace("\\", "/")
        if f.startswith(("vendor/", "/")) or "/vendor/" in f or "registry/src" in f:
            continue
        code = (msg.get("code") or {}).get("code") or msg["level"]
        key = (code, f, s["line_start"], msg["message"])
        if key in seen:
            continue
        seen.add(key)
        fix = ""
        for c in msg.get("children", []):
            if c.get("level") != "help" or c["message"].startswith(("for further information", "to override", "`#[warn")):
                continue
            sug = [x.get("suggested_replacement") for x in c.get("spans", []) if x.get("suggested_replacement") is not None]
            one = sug[0].strip() if sug else ""
            fix = c["message"] + (f": `{one[:100]}`" if one and "\n" not in one and "`" not in one else "")
            break
        items.append({"code": code, "level": msg["level"], "file": f, "line": s["line_start"], "msg": msg["message"], "fix": fix})
    # a failed build counts as run only when one of its errors is in this project's own code:
    # an error in vendor/ stopped clippy before it reached the app, and was reported as a run
    # with 0 errors (REVIEW item 584)
    own_errors = sum(1 for i in items if i["level"] == "error")
    ran = finished and (success or own_errors > 0)
    return items, ran


def audit(path):
    try:
        d = json.load(open(path, encoding="utf-8"))
    except (OSError, ValueError):
        return None
    out = []
    for v in d.get("vulnerabilities", {}).get("list", []):
        a, p = v["advisory"], v["package"]
        fixed = ", ".join(v.get("versions", {}).get("patched", [])) or "no fixed version yet"
        out.append(f"- [ ] **{p['name']} {p['version']}**: {a['id']} {a['title']} (fix: upgrade to {fixed})")
    for kind, lst in (d.get("warnings") or {}).items():
        for w in lst:
            a, p = w.get("advisory") or {}, w.get("package") or {}
            out.append(f"- [ ] **{p.get('name')} {p.get('version')}**: {kind} {a.get('id', '')} {a.get('title', '')}".rstrip())
    return out


def open_list():
    """The open issues list: ISSUES(N).md, N being the number of open issues."""
    here = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    found = sorted(os.path.basename(p) for p in glob.glob(os.path.join(here, "ISSUES(*).md")))
    return found[0] if found else "ISSUES(N).md"


def main():
    items, ran = clippy(sys.argv[1])
    adv = audit(sys.argv[2]) if len(sys.argv) > 2 else None
    repo, sha = os.environ.get("GITHUB_REPOSITORY", ""), os.environ.get("GITHUB_SHA", "")[:7]
    errors = sum(1 for i in items if i["level"] == "error")
    issues = open_list()
    # the list's name comes from this checkout, so link to this commit, not to main, whose
    # ISSUES(N).md can have another count (REVIEW item 445)
    ref = os.environ.get("GITHUB_SHA", "") or "main"
    out = ["<!-- automated review -->", "# Automated review: fix list", ""]
    out.append(f"Updated by the Review workflow{f' for commit `{sha}`' if sha else ''}. "
               f"Manual review findings are in [{issues}](https://github.com/{repo}/blob/{ref}/{quote(issues)}) (open) and [FIXED.md](https://github.com/{repo}/blob/{ref}/FIXED.md) (fixed)." if repo else f"Manual review findings are in {issues} (open) and FIXED.md (fixed).")
    out.append("")
    lint = (f"**{len(items)} lint findings** ({errors} errors) in this project's own code (checked on Linux: code for Windows or macOS only can show as unused); "
            if ran else "**clippy did not run** (cargo stopped before compiling: see the Clippy step's log); ")
    out.append(lint
               + ("**no known vulnerable dependencies**." if adv == [] else
                  f"**{len(adv)} dependency advisories**." if adv else "dependency audit did not run."))
    out.append("")
    if adv:
        out += ["## Dependencies (cargo audit)", ""] + adv + [""]
    by = collections.Counter(i["code"] for i in items)
    if by:
        out += ["## Lints by kind", "", "| Lint | Count |", "|---|---|"]
        out += [(f"| **`{c}`** | {n} |" if c in FIRST else f"| `{c}` | {n} |") for c, n in sorted(by.items(), key=lambda x: (x[0] not in FIRST, -x[1]))]
        out.append("")
        out += ["## Fix list", "", "Likely bugs first (**bold** in the table), then the most frequent kinds. `cargo clippy --fix` applies the machine-fixable ones.", ""]
    rank = [c for c, _ in by.most_common()]
    rank = [c for c in rank if c in FIRST] + [c for c in rank if c not in FIRST]
    order = {c: k for k, c in enumerate(rank)}
    items.sort(key=lambda i: (i["level"] != "error", order[i["code"]], i["file"], i["line"]))
    url = f"https://github.com/{repo}/blob/{os.environ.get('GITHUB_SHA', 'main')}" if repo else ""
    full = sys.argv[3] if len(sys.argv) > 3 else None

    def listed(limit):
        """The items under their lint's heading, and how many did not fit `limit` characters
        (None: all). A heading comes only with an item under it: one added before a cut item
        stayed empty (ISSUES #583)."""
        cur, body, cut = None, [], 0
        for i in items:
            loc = f"{i['file']}:{i['line']}"
            link = f"[{loc}]({url}/{i['file']}#L{i['line']})" if url else f"`{loc}`"
            line = f"- [ ] {link}: {i['msg']}" + (f" (fix: {i['fix']})" if i["fix"] else "")
            add = ([f"\n### `{i['code']}`\n"] if i["code"] != cur else []) + [line]
            if limit is not None and sum(map(len, out)) + sum(map(len, body)) + sum(map(len, add)) > limit:
                cut += 1
                continue
            cur = i["code"]
            body += add
        return body, cut

    body, cut = listed(LIMIT)
    if full:
        with open(full, "w", encoding="utf-8") as f:
            f.write("\n".join(out + listed(None)[0]) + "\n")
    if cut:
        where = f"the run's `review-report` artifact, `{os.path.basename(full)}`" if full else "the Review workflow's run"
        out_cut = out + body + ["", f"... and {cut} more (full list in {where})."]
    else:
        out_cut = out + body
    print("\n".join(out_cut))


if __name__ == "__main__":
    main()
