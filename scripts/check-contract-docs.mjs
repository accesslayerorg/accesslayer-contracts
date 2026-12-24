#!/usr/bin/env node
//
// Checks that every public contract entrypoint is documented, and prints a
// per-crate coverage report.
//
// An entrypoint is a `pub fn` inside an `impl` block marked `#[contractimpl]`
// in code that is compiled into a contract WASM; test modules and modules gated
// on `not(target_family = "wasm")` are skipped. The check covers every contract
// crate (`cdylib`) that is a workspace member or a local path dependency of one.
//
// Rules, each reported with the file and line of the entrypoint:
//
//   missing-doc       The entrypoint has no `///` doc comment.
//   missing-signer    The entrypoint calls `require_auth` on one of its own
//                     parameters, directly or through a crate-local helper,
//                     and no doc line about authorization names it.
//   missing-auth      The entrypoint requires authorization from an address it
//                     reads from storage (an admin, a position owner, ...) and
//                     no doc line talks about authorization.
//   missing-error     The entrypoint body returns a contract error variant
//                     (`Enum::Variant` of a `#[contracterror]` enum) that the
//                     doc does not mention.
//   unknown-error     The doc names `Enum::Variant` of a `#[contracterror]`
//                     enum, but that variant does not exist, so the doc no
//                     longer matches the code.
//
// Why not rustc's `missing_docs` lint: on soroban-sdk 22 the `#[contracttype]`,
// `#[contracterror]` and `#[contract]` macros emit public statics, spec
// functions and client structs with no doc comment, so the lint fires on code
// the crate cannot document. This script applies the same rule to the items
// that matter for integrators: the contract entrypoints.
//
// Usage:
//   node scripts/check-contract-docs.mjs                  # check, exit 1 on violations
//   node scripts/check-contract-docs.mjs --report out.md  # also write a Markdown report
//   node scripts/check-contract-docs.mjs --list           # print every entrypoint and its status

import { existsSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const scriptDir = path.dirname(fileURLToPath(import.meta.url));
const repoRoot = path.resolve(scriptDir, "..");

// ---------------------------------------------------------------------------
// Rust source masking
// ---------------------------------------------------------------------------

// Returns `src` with the contents of comments, string literals and char
// literals replaced by spaces. Newlines are kept, so offsets and line numbers
// in the masked text match the original.
function mask(src) {
    const out = src.split("");
    const n = src.length;
    let i = 0;
    const blank = (from, to) => {
        for (let k = from; k < to && k < n; k++) {
            if (out[k] !== "\n") out[k] = " ";
        }
    };
    while (i < n) {
        const c = src[i];
        const next = src[i + 1];
        if (c === "/" && next === "/") {
            const end = src.indexOf("\n", i);
            const stop = end === -1 ? n : end;
            blank(i, stop);
            i = stop;
        } else if (c === "/" && next === "*") {
            let depth = 1;
            let j = i + 2;
            while (j < n && depth > 0) {
                if (src[j] === "/" && src[j + 1] === "*") {
                    depth++;
                    j += 2;
                } else if (src[j] === "*" && src[j + 1] === "/") {
                    depth--;
                    j += 2;
                } else {
                    j++;
                }
            }
            blank(i, j);
            i = j;
        } else if ((c === "r" || (c === "b" && next === "r")) && /[r#"]/.test(src[i + 1] ?? "")) {
            // Raw string: r"..", r#".."#, br"..".
            let j = c === "b" ? i + 2 : i + 1;
            let hashes = 0;
            while (src[j] === "#") {
                hashes++;
                j++;
            }
            const prev = src[i - 1] ?? " ";
            if (src[j] !== '"' || /[A-Za-z0-9_]/.test(prev)) {
                i++;
                continue;
            }
            const closing = '"' + "#".repeat(hashes);
            const end = src.indexOf(closing, j + 1);
            const stop = end === -1 ? n : end + closing.length;
            blank(j + 1, stop - closing.length);
            i = stop;
        } else if (c === '"') {
            let j = i + 1;
            while (j < n && src[j] !== '"') {
                j += src[j] === "\\" ? 2 : 1;
            }
            blank(i + 1, j);
            i = j + 1;
        } else if (c === "'") {
            // Char literal ('a', '\n', '\u{..}') or a lifetime ('a).
            if (next === "\\") {
                const end = src.indexOf("'", i + 2);
                blank(i + 1, end);
                i = end + 1;
            } else if (src[i + 2] === "'") {
                blank(i + 1, i + 2);
                i += 3;
            } else {
                i++;
            }
        } else {
            i++;
        }
    }
    return out.join("");
}

function matchClose(text, openIndex, open = "{", close = "}") {
    let depth = 0;
    for (let i = openIndex; i < text.length; i++) {
        if (text[i] === open) depth++;
        else if (text[i] === close) {
            depth--;
            if (depth === 0) return i;
        }
    }
    return -1;
}

function lineOf(text, index) {
    let line = 1;
    for (let i = 0; i < index; i++) if (text[i] === "\n") line++;
    return line;
}

// Reads the outer attributes directly in front of `index` (an item start) in
// the masked text. Returns their source text, in order.
function attributesBefore(src, masked, index) {
    const attrs = [];
    let i = index - 1;
    for (;;) {
        while (i >= 0 && /\s/.test(masked[i])) i--;
        if (i < 0 || masked[i] !== "]") break;
        // Walk back to the matching `#[`.
        let depth = 0;
        let j = i;
        for (; j >= 0; j--) {
            if (masked[j] === "]") depth++;
            else if (masked[j] === "[") {
                depth--;
                if (depth === 0) break;
            }
        }
        if (j <= 0 || masked[j - 1] !== "#") break;
        attrs.unshift(src.slice(j - 1, i + 1));
        i = j - 2;
    }
    return attrs;
}

// True for a `#[cfg(...)]` that keeps an item out of the contract WASM: test
// code, and native-only code gated on `not(target_family = "wasm")`.
function isNonContractCfg(attr) {
    const compact = attr.replace(/\s+/g, "");
    if (!compact.startsWith("#[cfg(")) return false;
    if (/not\(target_family="wasm"\)|not\(target_arch="wasm32"\)/.test(compact)) return true;
    if (/not\(test\)/.test(compact)) return false;
    return /\btest\b/.test(compact);
}

// Doc comment lines (`///`) directly above the line at `lineIndex` (0-based),
// skipping attributes and blank lines between them.
function docLinesAbove(lines, lineIndex) {
    const docs = [];
    let i = lineIndex - 1;
    let inAttr = false;
    while (i >= 0) {
        const t = lines[i].trim();
        if (inAttr) {
            if (t.startsWith("#[")) inAttr = false;
            i--;
            continue;
        }
        if (t.startsWith("///")) {
            docs.unshift(t.replace(/^\/\/\/ ?/, ""));
        } else if (t.startsWith("#[doc")) {
            const m = t.match(/#\[doc\s*=\s*"(.*)"\]/);
            if (m) docs.unshift(m[1]);
        } else if (t.startsWith("#[")) {
            if (!t.endsWith("]")) inAttr = false;
        } else if (t.endsWith(")]") || t.endsWith("]")) {
            // Last line of a multi-line attribute.
            inAttr = true;
        } else if (t !== "") {
            break;
        } else if (docs.length > 0) {
            // A blank line ends a doc block.
            break;
        }
        i--;
    }
    return docs;
}

// ---------------------------------------------------------------------------
// Crate discovery
// ---------------------------------------------------------------------------

function readToml(file) {
    return readFileSync(file, "utf8");
}

function workspaceMembers() {
    const toml = readToml(path.join(repoRoot, "Cargo.toml"));
    const block = toml.match(/^members\s*=\s*\[([\s\S]*?)^\]/m);
    if (!block) throw new Error("no [workspace] members in Cargo.toml");
    return Array.from(new Set(block[1].match(/"[^"]+"/g).map((s) => s.slice(1, -1))));
}

function crateName(dir) {
    const toml = readToml(path.join(repoRoot, dir, "Cargo.toml"));
    const m = toml.match(/^name\s*=\s*"([^"]+)"/m);
    return m ? m[1] : dir;
}

function pathDependencies(dir) {
    const toml = readToml(path.join(repoRoot, dir, "Cargo.toml"));
    const deps = [];
    for (const m of toml.matchAll(/path\s*=\s*"([^"]+)"/g)) {
        const rel = path.relative(repoRoot, path.resolve(repoRoot, dir, m[1]));
        if (existsSync(path.join(repoRoot, rel, "Cargo.toml"))) deps.push(rel);
    }
    return deps;
}

function discoverCrates() {
    const seen = new Set();
    const queue = workspaceMembers();
    while (queue.length > 0) {
        const dir = queue.shift();
        if (seen.has(dir)) continue;
        if (!existsSync(path.join(repoRoot, dir, "Cargo.toml"))) continue;
        seen.add(dir);
        queue.push(...pathDependencies(dir));
    }
    return Array.from(seen)
        .filter((dir) => /cdylib/.test(readToml(path.join(repoRoot, dir, "Cargo.toml"))))
        .sort();
}

// Follows `mod x;` declarations from src/lib.rs, skipping modules that are not
// compiled into the contract WASM, and returns every source file that is.
function crateSources(dir) {
    const files = [];
    const root = path.join(repoRoot, dir, "src", "lib.rs");
    if (!existsSync(root)) return files;
    const visit = (file, childDir) => {
        if (files.some((f) => f.file === file)) return;
        const src = readFileSync(file, "utf8");
        const masked = mask(src);
        files.push({ file, src, masked });
        for (const m of masked.matchAll(/\bmod\s+([A-Za-z_][A-Za-z0-9_]*)\s*;/g)) {
            const attrs = attributesBefore(src, masked, itemStart(masked, m.index));
            if (attrs.some(isNonContractCfg)) continue;
            const pathAttr = attrs.map((a) => a.match(/#\[path\s*=\s*"([^"]+)"\]/)).find(Boolean);
            let target;
            if (pathAttr) {
                target = path.resolve(path.dirname(file), pathAttr[1]);
            } else {
                const flat = path.join(childDir, `${m[1]}.rs`);
                const nested = path.join(childDir, m[1], "mod.rs");
                target = existsSync(flat) ? flat : nested;
            }
            if (!existsSync(target)) continue;
            const base = path.basename(target);
            const nextDir =
                base === "mod.rs" ? path.dirname(target) : path.join(path.dirname(target), base.replace(/\.rs$/, ""));
            visit(target, nextDir);
        }
    };
    visit(root, path.dirname(root));
    return files;
}

// Start of the item whose keyword is at `index`: steps back over `pub`,
// `pub(crate)` and similar visibility.
function itemStart(masked, index) {
    const before = masked.slice(0, index);
    const m = before.match(/(pub(\s*\([^)]*\))?\s+)$/);
    return m ? index - m[1].length : index;
}

// Ranges of the masked text that belong to items left out of the contract
// WASM (`#[cfg(test)]` and native-only items).
function nonContractRanges(src, masked) {
    const ranges = [];
    for (const m of masked.matchAll(/#\s*\[\s*cfg\s*\(/g)) {
        const close = matchClose(masked, m.index + 1, "[", "]");
        if (close === -1) continue;
        if (!isNonContractCfg(src.slice(m.index, close + 1))) continue;
        // The item ends at the first `;` or the end of its first `{}` block.
        let i = close + 1;
        while (i < masked.length && masked[i] !== "{" && masked[i] !== ";") i++;
        if (masked[i] === ";") {
            ranges.push([m.index, i]);
        } else {
            const end = matchClose(masked, i);
            ranges.push([m.index, end === -1 ? masked.length : end]);
        }
    }
    return ranges;
}

const inRanges = (ranges, index) => ranges.some(([a, b]) => index >= a && index <= b);

// ---------------------------------------------------------------------------
// Crate analysis
// ---------------------------------------------------------------------------

function splitTopLevel(text, sep = ",") {
    const parts = [];
    let depth = 0;
    let cur = "";
    for (let i = 0; i < text.length; i++) {
        const ch = text[i];
        if ("([{".includes(ch)) depth++;
        else if (")]}".includes(ch)) depth--;
        else if (ch === "<" && /[A-Za-z0-9_:\s]/.test(text[i - 1] ?? "") && text[i + 1] !== "=") depth++;
        else if (ch === ">" && text[i - 1] !== "-" && text[i - 1] !== "=") depth--;
        if (ch === sep && depth === 0) {
            parts.push(cur);
            cur = "";
        } else {
            cur += ch;
        }
    }
    if (cur.trim() !== "") parts.push(cur);
    return parts;
}

const NOT_CALLS = new Set(["if", "while", "match", "for", "return", "in", "loop", "as", "fn", "let", "move", "else"]);

// Calls to plain functions in a masked body (method calls are left out), with
// the callee name, its qualifying path and its arguments.
function callsIn(masked) {
    const calls = [];
    const re = /(?<![.\w])((?:[A-Za-z_][A-Za-z0-9_]*\s*::\s*)*)([a-z_][a-z0-9_]*)\s*(?:::\s*<[^()]*?>\s*)?\(/g;
    for (const m of masked.matchAll(re)) {
        if (NOT_CALLS.has(m[2])) continue;
        const open = m.index + m[0].length - 1;
        const close = matchClose(masked, open, "(", ")");
        if (close === -1) continue;
        const qualifier = m[1]
            .split("::")
            .map((s) => s.trim())
            .filter(Boolean);
        calls.push({
            name: m[2],
            qualifier: qualifier[qualifier.length - 1] ?? null,
            args: splitTopLevel(masked.slice(open + 1, close)).map((a) => a.trim()),
        });
    }
    return calls;
}

function paramNames(paramText) {
    return splitTopLevel(paramText).map((p) => {
        const m = p.trim().match(/^(?:mut\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*:/);
        return m ? m[1] : null;
    });
}

function modulePath(dir, file) {
    const rel = path.relative(path.join(repoRoot, dir, "src"), file).replace(/\\/g, "/");
    return rel
        .replace(/(^|\/)(lib|mod)\.rs$/, "")
        .replace(/\.rs$/, "")
        .split("/")
        .filter(Boolean);
}

// Strips `&`, `&mut`, `*` and a trailing `.clone()` from a call argument.
function normalizeArg(arg) {
    return arg
        .replace(/^&\s*(mut\s+)?/, "")
        .replace(/^\*/, "")
        .replace(/\.clone\(\s*\)$/, "")
        .trim();
}

function analyzeCrate(dir, sharedErrorEnums = new Map()) {
    const sources = crateSources(dir);
    const errorEnums = new Map(sharedErrorEnums);
    const functions = []; // every fn with a body, for the call graph
    const entrypoints = [];

    for (const source of sources) {
        const { file, src, masked } = source;
        const skip = nonContractRanges(src, masked);
        const mod = modulePath(dir, file);
        for (const m of masked.matchAll(/#\s*\[\s*contracterror\b[^\]]*\]/g)) {
            if (inRanges(skip, m.index)) continue;
            const em = masked.slice(m.index).match(/\benum\s+([A-Za-z_][A-Za-z0-9_]*)\s*\{/);
            if (!em) continue;
            const open = m.index + em.index + em[0].length - 1;
            const body = masked.slice(open + 1, matchClose(masked, open));
            errorEnums.set(em[1], new Set(Array.from(body.matchAll(/\b([A-Z][A-Za-z0-9_]*)\s*=/g), (v) => v[1])));
        }
        for (const m of masked.matchAll(/\bfn\s+([A-Za-z_][A-Za-z0-9_]*)\s*(<[^{;]*?>)?\s*\(/g)) {
            if (inRanges(skip, m.index)) continue;
            const parenOpen = m.index + m[0].length - 1;
            const parenClose = matchClose(masked, parenOpen, "(", ")");
            let i = parenClose + 1;
            while (i < masked.length && masked[i] !== "{" && masked[i] !== ";") i++;
            if (masked[i] !== "{") continue;
            const end = matchClose(masked, i);
            functions.push({
                name: m[1],
                source,
                mod,
                start: m.index,
                bodyStart: i,
                params: paramNames(masked.slice(parenOpen + 1, parenClose)),
                body: masked.slice(i, end + 1),
            });
        }
    }

    const byName = new Map();
    for (const fn of functions) {
        if (!byName.has(fn.name)) byName.set(fn.name, []);
        byName.get(fn.name).push(fn);
    }

    // Resolves a call by name: a module qualifier picks functions in that
    // module, a bare call prefers the caller's own file.
    const resolve = (caller, call) => {
        const all = byName.get(call.name) ?? [];
        const q = call.qualifier;
        if (q && !["crate", "self", "super", "Self"].includes(q) && /^[a-z]/.test(q)) {
            return all.filter((fn) => fn.mod[fn.mod.length - 1] === q);
        }
        if (q && /^[A-Z]/.test(q) && q !== "Self") return all;
        const local = all.filter((fn) => fn.source === caller.source);
        return local.length > 0 ? local : all;
    };

    // Who must authorize a function: `{ param: index, path }` for one of its
    // own parameters, or `{ label }` for anything else (a stored admin, ...).
    const signerMemo = new Map();
    const signersOf = (fn, stack = new Set()) => {
        if (signerMemo.has(fn)) return signerMemo.get(fn);
        if (stack.has(fn)) return [];
        stack.add(fn);
        const signers = [];
        const add = (s) => {
            if (!signers.some((x) => JSON.stringify(x) === JSON.stringify(s))) signers.push(s);
        };
        const re =
            /(?<![.\w])([A-Za-z_][A-Za-z0-9_]*(?:\s*\.\s*[A-Za-z_][A-Za-z0-9_]*(?:\(\s*\))?)*)\s*\.\s*require_auth(?:_for_args)?\s*\(/g;
        for (const m of fn.body.matchAll(re)) {
            const expr = m[1].replace(/\s+/g, "");
            if (expr.startsWith("env.")) continue;
            const root = expr.split(".")[0];
            const index = fn.params.indexOf(root);
            add(index >= 0 ? { param: index, path: expr } : { label: expr });
        }
        for (const call of callsIn(fn.body)) {
            for (const callee of resolve(fn, call)) {
                if (callee === fn) continue;
                for (const s of signersOf(callee, stack)) {
                    const via = s.via ?? callee.name;
                    if (s.label) {
                        add({ label: s.label, via });
                        continue;
                    }
                    const arg = call.args[s.param];
                    if (arg === undefined) continue;
                    const expr = normalizeArg(arg).replace(/\s+/g, "");
                    const root = expr.split(".")[0];
                    const index = fn.params.indexOf(root);
                    if (/^[A-Za-z_][A-Za-z0-9_.]*$/.test(expr) && index >= 0) add({ param: index, path: expr, via });
                    else add({ label: expr, via });
                }
            }
        }
        stack.delete(fn);
        signerMemo.set(fn, signers);
        return signers;
    };

    const directErrors = (body) => {
        const found = new Set();
        for (const m of body.matchAll(/\b([A-Z][A-Za-z0-9_]*)\s*::\s*([A-Z][A-Za-z0-9_]*)\b/g)) {
            if (errorEnums.has(m[1]) && errorEnums.get(m[1]).has(m[2])) found.add(`${m[1]}::${m[2]}`);
        }
        return found;
    };

    for (const source of sources) {
        const { file, src, masked } = source;
        const skip = nonContractRanges(src, masked);
        const lines = src.split("\n");
        for (const m of masked.matchAll(/#\s*\[\s*contractimpl\b[^\]]*\]/g)) {
            if (inRanges(skip, m.index)) continue;
            const implMatch = masked.slice(m.index).match(/\bimpl\b[^{]*\{/);
            if (!implMatch) continue;
            const open = m.index + implMatch.index + implMatch[0].length - 1;
            const close = matchClose(masked, open);
            let depth = 0;
            for (let i = open; i <= close; i++) {
                const ch = masked[i];
                if (ch === "{") depth++;
                else if (ch === "}") depth--;
                if (depth !== 1 || /[A-Za-z0-9_]/.test(masked[i - 1])) continue;
                const fm = masked.slice(i, i + 200).match(/^pub\s+fn\s+([A-Za-z_][A-Za-z0-9_]*)\b/);
                if (!fm) continue;
                const fn = functions.find((f) => f.source === source && f.start === i + fm[0].indexOf("fn"));
                if (!fn) continue;
                const line = lineOf(src, i);
                entrypoints.push({
                    crate: dir,
                    file: path.relative(repoRoot, file),
                    line,
                    name: fn.name,
                    fn,
                    params: fn.params,
                    signers: signersOf(fn),
                    errors: directErrors(fn.body),
                    doc: docLinesAbove(lines, line - 1),
                });
                i = fn.bodyStart;
                // The body opens a block; step past it so nested items are skipped.
                i = matchClose(masked, fn.bodyStart);
            }
        }
    }

    for (const ep of entrypoints) ep.violations = checkEntrypoint(ep, errorEnums);
    return { entrypoints, errorEnums };
}

// ---------------------------------------------------------------------------
// Rules
// ---------------------------------------------------------------------------

const AUTH_WORDS = /\b(auth\w*|sign\w*|signer|signature|admin\w*|owner|governance)\b/i;

function mentionsWord(text, word) {
    return new RegExp(`(^|[^A-Za-z0-9_])${word}([^A-Za-z0-9_]|$)`).test(text);
}

function checkEntrypoint(ep, errorEnums) {
    const violations = [];
    if (ep.doc.length === 0) {
        violations.push({ rule: "missing-doc", detail: "no doc comment" });
        return violations;
    }
    const docText = ep.doc.join("\n");
    const authLines = ep.doc.filter((l) => AUTH_WORDS.test(l));

    const signerParams = new Set(ep.signers.filter((s) => s.param !== undefined).map((s) => ep.params[s.param]));
    for (const name of signerParams) {
        if (!authLines.some((l) => mentionsWord(l, name))) {
            violations.push({
                rule: "missing-signer",
                detail: `\`${name}\` must authorize the call but no doc line about authorization names it`,
            });
        }
    }
    if (signerParams.size === 0 && ep.signers.length > 0 && authLines.length === 0) {
        const who = ep.signers.map((s) => `\`${s.label}\``).join(", ");
        violations.push({
            rule: "missing-auth",
            detail: `requires authorization from ${who} but the doc does not say so`,
        });
    }

    for (const full of ep.errors) {
        if (!mentionsWord(docText, full.split("::")[1])) {
            violations.push({ rule: "missing-error", detail: `returns \`${full}\` but the doc does not list it` });
        }
    }

    for (const m of docText.matchAll(/\b([A-Z][A-Za-z0-9_]*)\s*::\s*([A-Z][A-Za-z0-9_]*)\b/g)) {
        if (errorEnums.has(m[1]) && !errorEnums.get(m[1]).has(m[2])) {
            violations.push({ rule: "unknown-error", detail: `doc names \`${m[1]}::${m[2]}\`, which does not exist` });
        }
    }
    return violations;
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

function parseArgs(argv) {
    const args = { report: null, list: false };
    for (let i = 0; i < argv.length; i++) {
        if (argv[i] === "--report") args.report = argv[++i];
        else if (argv[i].startsWith("--report=")) args.report = argv[i].slice("--report=".length);
        else if (argv[i] === "--list") args.list = true;
        else if (argv[i] === "-h" || argv[i] === "--help") {
            console.log("usage: node scripts/check-contract-docs.mjs [--report <file.md>] [--list]");
            process.exit(0);
        } else {
            console.error(`unknown argument: ${argv[i]}`);
            process.exit(2);
        }
    }
    return args;
}

function main() {
    const args = parseArgs(process.argv.slice(2));
    const crates = discoverCrates();

    // A crate can return a path dependency's error enum (for example
    // `common::guard::Error`), so those enums are known to it as well.
    const enumCache = new Map();
    const enumsOf = (dir) => {
        if (!enumCache.has(dir)) enumCache.set(dir, analyzeCrate(dir).errorEnums);
        return enumCache.get(dir);
    };
    const results = crates.map((dir) => {
        const shared = new Map();
        for (const dep of pathDependencies(dir)) {
            for (const [name, variants] of enumsOf(dep)) shared.set(name, variants);
        }
        return { dir, name: crateName(dir), entrypoints: analyzeCrate(dir, shared).entrypoints };
    });

    const rows = results
        .filter((r) => r.entrypoints.length > 0)
        .map((r) => {
            const documented = r.entrypoints.filter((e) => e.doc.length > 0).length;
            const clean = r.entrypoints.filter((e) => e.violations.length === 0).length;
            return { ...r, total: r.entrypoints.length, documented, clean };
        });

    const violations = rows.flatMap((r) => r.entrypoints.flatMap((e) => e.violations.map((v) => ({ ...v, ep: e }))));
    const total = rows.reduce((s, r) => s + r.total, 0);
    const documented = rows.reduce((s, r) => s + r.documented, 0);
    const clean = rows.reduce((s, r) => s + r.clean, 0);

    if (args.list) {
        for (const r of rows) {
            for (const e of r.entrypoints) {
                const status = e.violations.length === 0 ? "ok" : e.violations.map((v) => v.rule).join(",");
                console.log(`${e.file}:${e.line}\t${r.name}::${e.name}\t${status}`);
            }
        }
    }

    const pct = (a, b) => (b === 0 ? "100.0" : ((a / b) * 100).toFixed(1));
    const report = [];
    report.push("## Contract entrypoint documentation");
    report.push("");
    report.push(
        `${documented} of ${total} entrypoints documented (${pct(documented, total)}%), ` +
            `${clean} pass every rule (${pct(clean, total)}%).`,
    );
    report.push("");
    report.push("| Crate | Entrypoints | Documented | Pass every rule |");
    report.push("| --- | ---: | ---: | ---: |");
    for (const r of rows) {
        report.push(`| \`${r.name}\` | ${r.total} | ${r.documented} | ${r.clean} |`);
    }
    if (violations.length > 0) {
        report.push("");
        report.push("### Violations");
        report.push("");
        for (const v of violations) {
            report.push(`- \`${v.ep.file}:${v.ep.line}\` \`${v.ep.name}\` (${v.rule}): ${v.detail}`);
        }
    }
    const reportText = report.join("\n") + "\n";
    if (args.report) writeFileSync(args.report, reportText);

    console.log(
        `Contract entrypoint docs: ${documented}/${total} documented, ${clean}/${total} pass every rule across ${rows.length} crates.`,
    );
    if (violations.length > 0) {
        console.error("");
        console.error(`Contract doc check failed with ${violations.length} violation(s):`);
        for (const v of violations) {
            console.error(`  ${v.ep.file}:${v.ep.line} ${v.ep.name}: [${v.rule}] ${v.detail}`);
        }
        console.error("");
        console.error("Every #[contractimpl] entrypoint needs a /// doc comment that names who must sign,");
        console.error("lists the contract errors it returns, and names only error variants that exist.");
        console.error("See docs/contract-function-contribution-guide.md#4-document-the-entrypoint.");
        process.exit(1);
    }
}

main();
