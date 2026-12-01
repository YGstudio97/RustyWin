use std::{
    env,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    std::process::exit(dispatch(&args));
}

fn dispatch(args: &[String]) -> i32 {
    let Some(command) = args.first().map(String::as_str) else {
        print_help();
        return 0;
    };
    let rest = &args[1..];

    match command {
        "help" | "--help" | "-h" => {
            print_help();
            0
        }
        "version" | "--version" | "-V" => {
            println!("rustywin {VERSION}");
            0
        }
        "info" => info(),
        "doctor" | "diagnose" => doctor(),
        "report" => report(),
        "new" | "create" => new_project(rest.first().map(String::as_str)),
        "init" => init_project(),
        "generate" => generate(rest),
        "dev" | "run" | "start" | "preview" => cargo("run", rest),
        "build" | "compile" => cargo("build", rest),
        "check" => cargo("check", rest),
        "clean" => cargo("clean", rest),
        "optimize" => cargo("build", &prepend("--release", rest)),
        "test" => test(rest),
        "watch" => watch(rest),
        "target" => target(rest),
        "format" | "fmt" => cargo("fmt", rest),
        "lint" | "analyze" => cargo("clippy", rest),
        "fix" => cargo("fix", rest),
        "docs" => cargo("doc", rest),
        "package" => cargo("package", rest),
        "release" => cargo("build", &prepend("--release", rest)),
        "publish" => cargo("publish", rest),
        "update" => cargo("update", rest),
        "benchmark" => cargo("bench", rest),
        "debug" => debug(rest),
        "uninstall" => cargo("uninstall", rest),
        "git" => tool("git", rest),
        "script" => run_script(rest),
        "task" => task(rest),
        "system" => system(rest),
        "platform" => platform(rest),
        "toolchain" => toolchain(rest),
        "project" => project(rest),
        "cache" => cache(rest),
        "assets" | "fonts" | "images" | "resources" => resources(command, rest),
        "env" => env_check(),
        "config" | "settings" => config(rest),
        "secrets" => secrets(rest),
        "workflow" => workflow(rest),
        "ci" | "pipeline" => ci(rest),
        "locale" => locale(),
        "feature" | "experimental" => feature_list(),
        "security" => security(rest),
        "component" | "ui" | "layout" | "theme" | "style" | "animation" | "shader" | "graphics"
        | "installer" | "bundle" | "export" | "deploy" | "plugin" | "extension" | "marketplace"
        | "storage" | "database" | "network" | "server" | "api" | "permission" | "certificate"
        | "devtools" | "inspector" | "profiler" | "memory" | "gpu" | "migrate" | "disk" | "ai"
        | "media" | "audio" | "video" | "accessibility" | "coverage" | "advanced" => {
            unavailable(command)
        }
        _ => {
            eprintln!("unknown command: {command}\nRun `rustywin help` for available commands.");
            2
        }
    }
}

fn print_help() {
    println!(
        "RustyWin {VERSION}\n\nUSAGE:\n    rustywin <COMMAND> [ARGS...]\n\nPROJECT AND CARGO:\n    new/create NAME, init, generate example NAME\n    dev/run/start/preview, watch, build/compile, check, clean, optimize\n    test [unit|integration|all], package, release, publish, update\n    format, lint/analyze, fix, docs, benchmark\n\nSYSTEM AND WORKSPACE:\n    target list/add/remove/check, toolchain list, platform info\n    system info/cpu, project info, cache clean, env check, locale\n    assets|fonts|images|resources list/add FILE\n    config get/set/list, secrets check NAME...\n    workflow list/run, ci setup/run, pipeline run\n    git ARGS..., script run EXECUTABLE [ARGS...], task list/run\n    security audit, debug, uninstall\n\nGENERAL:\n    info, doctor/diagnose, report, feature/experimental, help, version\n\nOther commands in the roadmap report which RustyWin subsystem is missing."
    );
}

fn info() -> i32 {
    println!("RustyWin {VERSION} — Rust-first application library");
    println!("Implemented: native windows, basic window events, Cargo workflow CLI.");
    println!("Not implemented: renderer, widgets, reactive state, and advanced subsystems.");
    0
}

fn doctor() -> i32 {
    let mut healthy = true;
    for name in ["rustc", "cargo", "rustup"] {
        match Command::new(name).arg("--version").output() {
            Ok(output) if output.status.success() => {
                print!("{}", String::from_utf8_lossy(&output.stdout));
            }
            Ok(output) => {
                eprintln!("{name} returned {}", output.status);
                healthy = false;
            }
            Err(error) => {
                eprintln!("{name} is unavailable: {error}");
                healthy = false;
            }
        }
    }
    if healthy { 0 } else { 1 }
}

fn report() -> i32 {
    info();
    println!("Operating system: {}", env::consts::OS);
    println!("Architecture: {}", env::consts::ARCH);
    println!("Logical CPUs: {}", thread_count());
    doctor()
}

fn new_project(name: Option<&str>) -> i32 {
    let Some(name) = name else {
        eprintln!("usage: rustywin new <PROJECT_NAME>");
        return 2;
    };
    if !valid_project_name(name) {
        eprintln!("project name must contain only ASCII letters, digits, `-`, or `_`");
        return 2;
    }
    let path = match env::current_dir() {
        Ok(path) => path.join(name),
        Err(error) => return fail("cannot read current directory", error),
    };
    create_project(&path, name)
}

fn init_project() -> i32 {
    let path = match env::current_dir() {
        Ok(path) => path,
        Err(error) => return fail("cannot read current directory", error),
    };
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("rustywin-app");
    if path.join("Cargo.toml").is_file() {
        let manifest = path.join("Cargo.toml");
        let has_dependency =
            fs::read_to_string(&manifest).is_ok_and(|contents| has_rustywin_dependency(&contents));
        if !has_dependency {
            let Some(framework_path) = framework_path() else {
                return 1;
            };
            let code = tool(
                "cargo",
                &[
                    "add".to_owned(),
                    "rustywin".to_owned(),
                    "--path".to_owned(),
                    framework_path,
                ],
            );
            if code != 0
                && !fs::read_to_string(&manifest)
                    .is_ok_and(|contents| has_rustywin_dependency(&contents))
            {
                return code;
            }
        }
        let source = path.join("src/main.rs");
        if !source.exists() {
            if let Err(error) = fs::create_dir_all(source.parent().unwrap_or(Path::new("src"))) {
                return fail("cannot create src directory", error);
            }
            let contents = "use rustywin::prelude::*;\n\nfn main() -> Result<(), RustyWinError> {\n    let mut app = Application::new();\n    app.add_window(Window::new(\"My RustyWin app\").size(900, 600));\n    app.run()\n}\n";
            if let Err(error) = write_new(&source, contents.as_bytes()) {
                return fail("cannot create src/main.rs", error);
            }
        }
        println!("Initialized RustyWin in {}", path.display());
        return 0;
    }
    create_project(&path, name)
}

fn has_rustywin_dependency(manifest: &str) -> bool {
    let mut in_dependencies = false;
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            in_dependencies = line == "[dependencies]";
        } else if in_dependencies && line.starts_with("rustywin ") {
            return true;
        }
    }
    false
}

fn framework_path() -> Option<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)?
        .join("crates/rustywin");
    if path.join("Cargo.toml").is_file() {
        Some(toml_path_string(&path))
    } else {
        eprintln!(
            "cannot locate the RustyWin library checkout: {}",
            path.display()
        );
        None
    }
}

fn create_project(path: &Path, name: &str) -> i32 {
    let manifest_path = path.join("Cargo.toml");
    let source_path = path.join("src/main.rs");
    if manifest_path.exists() || source_path.exists() {
        eprintln!(
            "project files already exist at {}; refusing to overwrite",
            path.display()
        );
        return 1;
    }
    let Some(framework_path) = framework_path() else {
        return 1;
    };
    if let Err(error) = fs::create_dir_all(path.join("src")) {
        return fail("cannot create project directory", error);
    }
    let package_name = name.replace('_', "-").to_ascii_lowercase();
    let manifest = format!(
        "[package]\nname = \"{package_name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nrustywin = {{ path = \"{framework_path}\" }}\n\n[workspace]\n"
    );
    let source = "use rustywin::prelude::*;\n\nfn main() -> Result<(), RustyWinError> {\n    let mut app = Application::new();\n    app.add_window(Window::new(\"My RustyWin app\").size(900, 600));\n    app.run()\n}\n";
    if let Err(error) = write_new(&manifest_path, manifest.as_bytes()) {
        return fail("cannot write Cargo.toml", error);
    }
    if let Err(error) = write_new(&source_path, source.as_bytes()) {
        return fail("cannot write src/main.rs", error);
    }
    println!("Created RustyWin project at {}", path.display());
    println!("The dependency points to this RustyWin checkout; it is not published yet.");
    0
}

fn generate(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("example") => new_project(args.get(1).map(String::as_str)),
        _ => {
            eprintln!("usage: rustywin generate example <PROJECT_NAME>");
            2
        }
    }
}

fn valid_project_name(name: &str) -> bool {
    name.chars()
        .next()
        .is_some_and(|ch| ch.is_ascii_alphanumeric())
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
}

fn write_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)
}

fn toml_path_string(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .replace('"', "\\\"")
}

fn test(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        None => cargo("test", &[]),
        Some("unit") => cargo_test_filter("--lib"),
        Some("integration") => cargo_test_filter("--tests"),
        Some(kind @ ("ui" | "visual" | "performance" | "accessibility" | "coverage")) => {
            eprintln!("test {kind} is unavailable: RustyWin has no {kind} test harness yet");
            1
        }
        Some("all") => cargo("test", &["--workspace".to_owned()]),
        Some(_) => cargo("test", &args[1..]),
    }
}

fn cargo_test_filter(filter: &str) -> i32 {
    if is_virtual_workspace_root() {
        cargo("test", &["--workspace".to_owned(), filter.to_owned()])
    } else {
        cargo("test", &[filter.to_owned()])
    }
}

fn target(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("list") => tool(
            "rustup",
            &[
                "target".to_owned(),
                "list".to_owned(),
                "--installed".to_owned(),
            ],
        ),
        Some("add") => required_target_arg("add", args).map_or(2, |name| {
            tool(
                "rustup",
                &["target".to_owned(), "add".to_owned(), name.to_owned()],
            )
        }),
        Some("remove") => required_target_arg("remove", args).map_or(2, |name| {
            tool(
                "rustup",
                &["target".to_owned(), "remove".to_owned(), name.to_owned()],
            )
        }),
        Some("check") => {
            if let Some(name) = args.get(1) {
                cargo("check", &["--target".to_owned(), name.clone()])
            } else {
                cargo("check", &[])
            }
        }
        _ => {
            eprintln!("usage: rustywin target <list|add TARGET|remove TARGET|check [TARGET]>");
            2
        }
    }
}

fn required_target_arg<'a>(action: &str, args: &'a [String]) -> Option<&'a str> {
    match args.get(1) {
        Some(target) => Some(target),
        None => {
            eprintln!("usage: rustywin target {action} <TARGET>");
            None
        }
    }
}

fn system(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("info") | None => {
            println!("OS: {}", env::consts::OS);
            println!("Architecture: {}", env::consts::ARCH);
            println!("Logical CPUs: {}", thread_count());
            0
        }
        Some("cpu") => {
            println!("Logical CPUs: {}", thread_count());
            0
        }
        Some("memory" | "gpu" | "storage" | "devices" | "requirements") => {
            unavailable(&format!("system {}", args[0]))
        }
        _ => {
            eprintln!("usage: rustywin system <info|cpu|memory|gpu|storage|devices>");
            2
        }
    }
}

fn thread_count() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}

fn platform(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("info") | None => {
            println!("Build host: {}-{}", env::consts::OS, env::consts::ARCH);
            println!("Only Windows has been runtime-exercised by this project.");
            0
        }
        _ => unavailable("platform management (cross-target builds are not certified)"),
    }
}

fn toolchain(args: &[String]) -> i32 {
    if args.first().is_none_or(|arg| arg == "list") {
        tool("rustup", &["toolchain".to_owned(), "list".to_owned()])
    } else {
        unavailable("toolchain install/remove management")
    }
}

fn project(args: &[String]) -> i32 {
    if args.first().is_some_and(|arg| arg == "info") {
        let path = match env::current_dir() {
            Ok(path) => path,
            Err(error) => return fail("cannot read current directory", error),
        };
        println!("Project directory: {}", path.display());
        if path.join("Cargo.toml").is_file() {
            println!("Cargo.toml: found");
            0
        } else {
            println!("Cargo.toml: not found");
            1
        }
    } else {
        eprintln!("usage: rustywin project info");
        2
    }
}

fn cache(args: &[String]) -> i32 {
    if args.first().is_some_and(|arg| arg == "clean") {
        cargo("clean", &args[1..])
    } else {
        eprintln!("usage: rustywin cache clean");
        2
    }
}

fn resources(group: &str, args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        None | Some("list") => {
            let dir = Path::new(group);
            if !dir.exists() {
                println!("No {} directory in this project.", group);
                return 0;
            }
            match fs::read_dir(dir) {
                Ok(entries) => {
                    for entry in entries.flatten() {
                        println!("{}", entry.path().display());
                    }
                    0
                }
                Err(error) => fail("cannot list project resources", error),
            }
        }
        Some("add") => {
            let Some(source) = args.get(1) else {
                eprintln!("usage: rustywin {group} add <FILE>");
                return 2;
            };
            let source = Path::new(source);
            let Some(file_name) = source.file_name() else {
                eprintln!("source must name a file");
                return 2;
            };
            if let Err(error) = fs::create_dir_all(group) {
                return fail("cannot create resource directory", error);
            }
            let destination = Path::new(group).join(file_name);
            if destination.exists() {
                eprintln!(
                    "{} already exists; refusing to overwrite",
                    destination.display()
                );
                return 1;
            }
            match fs::copy(source, destination) {
                Ok(_) => 0,
                Err(error) => fail("cannot add resource", error),
            }
        }
        _ => {
            eprintln!("usage: rustywin {group} <list|add FILE>");
            2
        }
    }
}

fn env_check() -> i32 {
    let rustc = Command::new("rustc").arg("--version").status();
    let cargo_status = Command::new("cargo").arg("--version").status();
    if rustc.is_ok_and(|status| status.success())
        && cargo_status.is_ok_and(|status| status.success())
    {
        0
    } else {
        eprintln!("Rust toolchain is incomplete; run `rustywin doctor` for details.");
        1
    }
}

fn config(args: &[String]) -> i32 {
    let file = Path::new(".rustywin/config");
    match args.first().map(String::as_str) {
        None | Some("list") => {
            let contents = match fs::read_to_string(file) {
                Ok(contents) => contents,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    println!("No local settings. Use `rustywin config set KEY VALUE`.");
                    return 0;
                }
                Err(error) => return fail("cannot read local settings", error),
            };
            for line in contents.lines() {
                if let Some((key, value)) = line.split_once('=') {
                    println!(
                        "{key}={}",
                        if sensitive_key(key) {
                            "<redacted>"
                        } else {
                            value
                        }
                    );
                }
            }
            0
        }
        Some("get") => {
            let Some(key) = args.get(1) else {
                eprintln!("usage: rustywin config get <KEY>");
                return 2;
            };
            if !valid_config_key(key) || sensitive_key(key) {
                eprintln!("invalid or secret-like setting key");
                return 2;
            }
            match fs::read_to_string(file) {
                Ok(contents) => match config_value(&contents, key) {
                    Some(value) => {
                        println!("{value}");
                        0
                    }
                    None => {
                        eprintln!("setting `{key}` is not set");
                        1
                    }
                },
                Err(error) => fail("cannot read local settings", error),
            }
        }
        Some("set") => {
            let (Some(key), Some(value)) = (args.get(1), args.get(2)) else {
                eprintln!("usage: rustywin config set <KEY> <VALUE>");
                return 2;
            };
            if !valid_config_key(key) || sensitive_key(key) || value.contains(['\n', '\r']) {
                eprintln!("invalid key/value; do not store secrets in project settings");
                return 2;
            }
            let mut lines = match fs::read_to_string(file) {
                Ok(contents) => contents
                    .lines()
                    .filter(|line| {
                        line.split_once('=')
                            .is_none_or(|(existing, _)| existing != key)
                    })
                    .map(str::to_owned)
                    .collect::<Vec<_>>(),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
                Err(error) => return fail("cannot read local settings", error),
            };
            lines.push(format!("{key}={value}"));
            if let Err(error) = fs::create_dir_all(file.parent().unwrap_or(Path::new("."))) {
                return fail("cannot create settings directory", error);
            }
            match fs::write(file, lines.join("\n") + "\n") {
                Ok(()) => 0,
                Err(error) => fail("cannot write local settings", error),
            }
        }
        _ => {
            eprintln!("usage: rustywin config <list|get KEY|set KEY VALUE>");
            2
        }
    }
}

fn config_value(contents: &str, key: &str) -> Option<String> {
    contents.lines().find_map(|line| {
        let (candidate, value) = line.split_once('=')?;
        (candidate == key).then(|| value.to_owned())
    })
}

fn valid_config_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.'))
}

fn sensitive_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    ["secret", "token", "password", "credential", "private_key"]
        .iter()
        .any(|needle| key.contains(needle))
}

fn secrets(args: &[String]) -> i32 {
    if args.first().is_none_or(|arg| arg != "check") || args.len() < 2 {
        eprintln!("usage: rustywin secrets check <ENV_NAME>...");
        return 2;
    }
    let mut missing = false;
    for name in &args[1..] {
        if env::var_os(name).is_some() {
            println!("{name}: set");
        } else {
            println!("{name}: missing");
            missing = true;
        }
    }
    if missing { 1 } else { 0 }
}

fn workflow(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        None | Some("list") => {
            let directory = Path::new(".github/workflows");
            if !directory.exists() {
                println!("No local workflow files.");
                return 0;
            }
            match fs::read_dir(directory) {
                Ok(entries) => {
                    for entry in entries.flatten() {
                        println!("{}", entry.path().display());
                    }
                    0
                }
                Err(error) => fail("cannot list workflow files", error),
            }
        }
        Some("run") => ci(&["run".to_owned()]),
        _ => {
            eprintln!("usage: rustywin workflow <list|run>");
            2
        }
    }
}

fn ci(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("run") => {
            for (subcommand, extra) in [
                (
                    "fmt",
                    vec!["--all".to_owned(), "--".to_owned(), "--check".to_owned()],
                ),
                ("check", vec!["--workspace".to_owned()]),
                ("test", vec!["--workspace".to_owned()]),
            ] {
                let mut command = Command::new("cargo");
                command.arg(subcommand).args(extra);
                let code = run(command, "cargo");
                if code != 0 {
                    return code;
                }
            }
            0
        }
        Some("setup") => {
            let path = Path::new(".github/workflows/rustywin.yml");
            if path.exists() {
                eprintln!("{} already exists; refusing to overwrite", path.display());
                return 1;
            }
            let workflow = [
                "name: RustyWin",
                "on:",
                "  push:",
                "  pull_request:",
                "jobs:",
                "  check:",
                "    runs-on: windows-latest",
                "    steps:",
                "      - uses: actions/checkout@v4",
                "      - uses: dtolnay/rust-toolchain@stable",
                "      - run: cargo fmt --all -- --check",
                "      - run: cargo check --workspace",
                "      - run: cargo test --workspace",
                "",
            ]
            .join("\n");
            if let Err(error) = fs::create_dir_all(path.parent().unwrap_or(Path::new("."))) {
                return fail("cannot create workflow directory", error);
            }
            match write_new(path, workflow.as_bytes()) {
                Ok(()) => {
                    println!("Created {}", path.display());
                    0
                }
                Err(error) => fail("cannot write workflow file", error),
            }
        }
        _ => {
            eprintln!("usage: rustywin ci <setup|run>");
            2
        }
    }
}

fn debug(args: &[String]) -> i32 {
    let mut command = Command::new("cargo");
    command.env("RUST_BACKTRACE", "1").arg("run");
    if is_virtual_workspace_root() && !has_package_arg(args) {
        command.args(["-p", "rustywin-example-hello_world"]);
    }
    command.args(args);
    run(command, "cargo")
}

fn locale() -> i32 {
    let value = env::var("LC_ALL")
        .or_else(|_| env::var("LC_MESSAGES"))
        .or_else(|_| env::var("LANG"));
    println!("Locale: {}", value.unwrap_or_else(|_| "not set".to_owned()));
    0
}

fn feature_list() -> i32 {
    println!("Available: native windows, window configuration, basic window events.");
    println!("Planned: rendering, widgets, layout, state, animation, media, plugins.");
    0
}

fn security(args: &[String]) -> i32 {
    if args.first().is_none_or(|arg| arg == "audit") {
        cargo("audit", &args[1..])
    } else {
        unavailable("security integrations other than `security audit`")
    }
}

fn task(args: &[String]) -> i32 {
    if args.first().is_some_and(|arg| arg == "run") {
        cargo("run", &args[1..])
    } else if args.first().is_some_and(|arg| arg == "list") {
        println!("Built-in tasks: check, test, build, run, format, lint, docs");
        0
    } else {
        eprintln!("usage: rustywin task <list|run [CARGO_ARGS...]>");
        2
    }
}

fn run_script(args: &[String]) -> i32 {
    if args.first().is_none_or(|arg| arg != "run") || args.len() < 2 {
        eprintln!("usage: rustywin script run <EXECUTABLE> [ARGS...]");
        return 2;
    }
    tool(&args[1], &args[2..])
}

fn prepend(first: &str, rest: &[String]) -> Vec<String> {
    std::iter::once(first.to_owned())
        .chain(rest.iter().cloned())
        .collect()
}

fn cargo(subcommand: &str, args: &[String]) -> i32 {
    let mut command = Command::new("cargo");
    command.arg(subcommand);
    if subcommand == "run" && is_virtual_workspace_root() && !has_package_arg(args) {
        command.args(["-p", "rustywin-example-hello_world"]);
    }
    command.args(args);
    run(command, "cargo")
}

fn watch(args: &[String]) -> i32 {
    let run_command = if is_virtual_workspace_root() && !has_package_arg(args) {
        "run -p rustywin-example-hello_world"
    } else {
        "run"
    };
    tool(
        "cargo",
        &["watch".to_owned(), "-x".to_owned(), run_command.to_owned()],
    )
}

fn has_package_arg(args: &[String]) -> bool {
    args.iter()
        .any(|arg| arg == "-p" || arg == "--package" || arg.starts_with("--package="))
}

fn is_virtual_workspace_root() -> bool {
    let Ok(manifest) = fs::read_to_string("Cargo.toml") else {
        return false;
    };
    manifest.contains("[workspace]") && !manifest.contains("[package]")
}

fn tool(program: &str, args: &[String]) -> i32 {
    let mut command = Command::new(program);
    command.args(args);
    run(command, program)
}

fn run(mut command: Command, label: &str) -> i32 {
    match command.status() {
        Ok(status) => exit_code(status),
        Err(error) => {
            eprintln!("could not run {label}: {error}");
            1
        }
    }
}

fn exit_code(status: ExitStatus) -> i32 {
    status.code().unwrap_or(1)
}

fn unavailable(command: &str) -> i32 {
    eprintln!(
        "`{command}` is not available yet because its RustyWin subsystem is not implemented."
    );
    1
}

fn fail(context: &str, error: impl std::fmt::Display) -> i32 {
    eprintln!("{context}: {error}");
    1
}

#[cfg(test)]
mod tests {
    use super::{
        config_value, create_project, has_rustywin_dependency, sensitive_key, valid_config_key,
        valid_project_name,
    };
    use std::{fs, path::PathBuf, time::SystemTime};

    #[test]
    fn project_names_reject_paths_and_empty_values() {
        assert!(valid_project_name("my-app_1"));
        assert!(!valid_project_name(""));
        assert!(!valid_project_name("../other"));
        assert!(!valid_project_name("has space"));
        assert!(!valid_project_name("-starts-with-dash"));
    }

    #[test]
    fn config_values_keep_equals_and_secret_keys_are_flagged() {
        assert_eq!(
            config_value("theme=dark\nurl=https://host/?a=b", "url").as_deref(),
            Some("https://host/?a=b")
        );
        assert!(valid_config_key("window.width"));
        assert!(!valid_config_key("../outside"));
        assert!(sensitive_key("api_token"));
        assert!(!sensitive_key("window.width"));
    }

    #[test]
    fn detects_rustywin_only_in_the_dependencies_section() {
        assert!(has_rustywin_dependency(
            "[dependencies]\nrustywin = { path = '../lib' }"
        ));
        assert!(!has_rustywin_dependency(
            "[package]\nrustywin = 'not-a-dependency'"
        ));
    }

    #[test]
    fn new_project_writes_a_buildable_source_scaffold_without_overwriting() {
        let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .unwrap()
            .to_path_buf();
        let target_dir = workspace.join("target");
        let unique = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let destination =
            target_dir.join(format!("rustywin-cli-test-{}-{unique}", std::process::id()));
        assert!(destination.starts_with(&target_dir));

        assert_eq!(create_project(&destination, "smoke-test"), 0);
        assert!(destination.join("Cargo.toml").is_file());
        let source = fs::read_to_string(destination.join("src/main.rs")).unwrap();
        assert!(source.contains("use rustywin::prelude::*"));
        assert_eq!(create_project(&destination, "smoke-test"), 1);

        fs::remove_dir_all(destination).unwrap();
    }
}
