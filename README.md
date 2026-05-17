# deadweight

A fast, zero-config CLI tool that scans codebases for TODOs, FIXMEs, hardcoded secrets, debug prints, and other code smells. Prints a clean, colour-coded report.

Built in Rust.

```
  deadweight
  ────────────────────────────────────────────────────────────

  ▸ ./src/auth.ts
    line   12  [HIGH]  hardcoded secret  const API_KEY = "sk-prod-abc123xyz"
    line   47   [MED]  TODO              // TODO: validate token expiry
    line   89   [LOW]  debug print       console.log("user object:", user)

  ▸ ./src/payments.py
    line    3  [HIGH]  FIXME             # FIXME: this breaks on leap years
    line   91   [MED]  empty catch       except Exception: pass

  ────────────────────────────────────────────────────────────
  18 files scanned   0 skipped   5 total findings
  ● 2 high  ● 2 medium  ● 1 low
```

---

## Install

### From source (requires Rust)

```bash
git clone https://github.com/V3lCryn/deadweight
cd deadweight
cargo build --release
./target/release/deadweight --help
```

### Run without installing

```bash
cargo run -- /path/to/your/project
```

---

## Usage

```bash
# Scan current directory
deadweight

# Scan a specific path
deadweight /path/to/project

# High-severity findings only
deadweight --severity high

# Summary table (no per-line detail)
deadweight --format summary

# JSON output (pipe to jq, scripts, CI)
deadweight --format json | jq '.findings[] | select(.severity == "HIGH")'

# Only scan specific file types
deadweight --extensions rs,ts,py

# CI mode — exits with code 1 if any findings exist
deadweight --ci

# Ignore extra directories
deadweight --ignore node_modules,.git,vendor,mydir
```

---

## What it detects

| Pattern | Severity | Description |
|---|---|---|
| `FIXME`, `HACK`, `XXX` | HIGH | Known broken or dangerous code |
| `NOCOMMIT` | HIGH | Code explicitly flagged to not be committed |
| Hardcoded secrets | HIGH | `password = "..."`, `api_key = "..."` etc |
| `TODO` | MED | Unfinished work |
| `DEPRECATED` | MED | Deprecated code still in use |
| `TEMP` / `temporary` | MED | Temporary workarounds |
| `unwrap()` / `panic!()` | MED | Unhandled errors in Rust |
| Empty catch blocks | MED | Swallowed exceptions |
| `console.log`, `dbg!`, `var_dump` | LOW | Debug prints left in |
| Commented-out code | LOW | Dead code blocks |
| Bare print statements | LOW | Leftover print debugging |

---

## Output formats

| Flag | Description |
|---|---|
| `--format pretty` | Default — coloured, per-file detail |
| `--format summary` | Table of counts per file |
| `--format json` | Full structured JSON — pipe to scripts or CI |

---

## Options

```
ARGS:
  [path]  Directory to scan [default: .]

OPTIONS:
  -e, --extensions <EXT>   Comma-separated file extensions to scan
                           [default: rs,py,js,ts,go,c,cpp,java,cs,rb,php,swift,kt]
  -f, --format <FORMAT>    Output format: pretty | summary | json [default: pretty]
      --severity <LEVEL>   Filter by severity: all | high | medium | low [default: all]
      --max-kb <KB>        Skip files larger than this size in KB [default: 500]
      --ignore <DIRS>      Comma-separated directories to ignore
                           [default: node_modules,.git,target,dist,build,.next,vendor]
  -s, --summary            Print summary only (no per-line detail)
      --ci                 Exit with code 1 if any findings exist (for CI pipelines)
  -h, --help               Print help
  -V, --version            Print version
```

---

## CI integration

deadweight works as a pre-commit check or CI step. With `--ci`, it exits `1` if any findings are detected.

**GitHub Actions example:**

```yaml
- name: Run deadweight
  run: |
    cargo install --path .
    deadweight --severity high --ci
```

**Pre-commit hook:**

```bash
#!/bin/sh
deadweight --severity high --ci
```

---

## Licence

MIT
