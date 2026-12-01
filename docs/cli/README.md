# RustyWin CLI

Run from a RustyWin project with `cargo run -p rustywin-cli -- <COMMAND>`.

## Working commands

| Command | Behavior |
|---|---|
| `new NAME`, `create NAME`, `generate example NAME` | Creates a Rust binary project with a path dependency on this checkout. Refuses existing project files. |
| `init` | Adds RustyWin to a Cargo project and creates a starter `src/main.rs` when absent. |
| `dev`, `run`, `start`, `preview` | Runs the selected Cargo package. At the RustyWin virtual workspace root, defaults to the hello-world example. |
| `watch` | Invokes Cargo's `watch` subcommand; requires `cargo-watch`. |
| `build`, `compile`, `check`, `clean`, `test` | Forwards to Cargo. |
| `test unit`, `test integration`, `test all` | Runs the matching Cargo workspace filters. |
| `target list`, `add TARGET`, `remove TARGET`, `check [TARGET]` | Lists/changes rustup targets or checks a Cargo target. |
| `format`, `lint`, `analyze`, `fix`, `docs`, `package`, `release`, `publish`, `update`, `benchmark` | Forwards to Cargo (`release` and `optimize` build with `--release`). |
| `git ARGS...`, `script run EXECUTABLE ARGS...` | Runs the requested external command and returns its exit status. |
| `system info`, `system cpu`, `platform info`, `toolchain list`, `project info` | Reports host/project data or installed toolchains. |
| `cache clean` | Runs `cargo clean`. |
| `assets`, `fonts`, `images`, `resources list/add FILE` | Lists or copies files in the matching project directory; existing destinations are preserved. |
| `config list/get/set` | Stores non-secret project settings in ignored `.rustywin/config`. Secret-like keys are rejected/redacted. |
| `secrets check ENV_NAME...` | Reports whether named environment variables are set, without printing values. |
| `workflow list`, `workflow run`, `ci setup/run`, `pipeline run` | Lists GitHub workflows, runs fmt/check/test, or creates a Windows CI workflow without overwriting an existing file. |
| `env check`, `locale`, `feature list`, `security audit`, `debug`, `uninstall`, `task list/run` | Checks the local toolchain, reports environment data, runs Cargo/security tooling, or runs a selected project task. `security audit` requires `cargo-audit`. |
| `info`, `doctor`/`diagnose`, `report`, `help`, `version` | Reports capabilities, checks tools, or displays CLI information. |

`task run` currently maps to `cargo run`; pass Cargo arguments such as
`-p rustywin-example-hello_world` to select a package. `script run` executes a
program directly, so only run scripts you trust.

## Not yet available

Commands that require unimplemented RustyWin systems (widgets, rendering,
layout, themes, animations, graphics, packaging, plugins, media, database,
accessibility, profiling, and similar features) return a nonzero status with a
message naming the missing subsystem. `test ui`, `visual`, `performance`,
`accessibility`, and `coverage` also remain unavailable because those test
harnesses do not exist.
