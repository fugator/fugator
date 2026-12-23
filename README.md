# Fugator

Fuga is a general, visual and functional programming language, made with media installations in
mind: a program is text and graph at once. Fugator is the engine that runs it on CPU and GPU (Rust,
wgpu). Installations, shows, live coding and projection painting are applications of it.

This repository holds the design, a specification that runs, the engine, and the spikes that measure
on real hardware what the engine assumes. What it is for stands in `docs/product/PRD.md`.

- `docs/` is an Obsidian vault. Open the folder in Obsidian and start at `index`.
  The specification, the decisions and the product notes are written in German.
- `model/` runs the specification: `python model/spec.py check` (Python 3.11 or newer, CPython or PyPy, no packages).
  `python model/mcp_server.py` lets a chat application ask it over MCP; the head of the file says how to set it up.
- `engine/` is the engine in Rust, judged by that model; `engine/README.md` says what it computes so far.
- `AGENTS.md` says how coding agents work here; their procedures are in `.claude/skills/`.

## Try it

1. Python 3.11 or newer, CPython or PyPy, no packages: `python model/spec.py check` ends in `Result: ok`.
2. Obsidian: open `docs/` as a vault and start at `index`.
3. Claude Code 2.1.277 or newer, started in this folder: `/memory` lists `AGENTS.md`, and `/` offers the
   skills (`check-model`, `write-rule` and the others). `claude plugin validate .claude/skills` checks their form.
4. Worktrees need at least one commit; then `claude --worktree try`.
