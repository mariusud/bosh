# Bosh

“Bish,bash,bosh”

```
cargo build
cargo run
```

Agent = model + harness

## Background

So I read this [article](https://ghuntley.com/agent/) by Geoffrey Huntley a while back and decided it was time for me to understand a little bit more of the dynamics happening in coding agents like Claude Code/Codex/Amp.

Why Bosh?

A read-only sandboxed agent

1. Minimalist - its simple

2. Rust-only - no execFile etc, learning. Library native(!) i.e. we spawn no external binaries/subprocesses. strong sanbox

3. A safe, simple, readable engine. Rust native, so we no external binaries/subprocesses. Sandbox

4. No shell. Claude code, codex allows invoking a

## Using Bosh

You can either run bosh as a terminal agent, or

## Tools

### Search

The search uses
