//! Dedicated-only entry for the headless server.
//!
//! This owns the startup steps that do not need a `Game`: argument validation, EULA/properties,
//! vanilla player lists and the server state container. The game loop is not ported yet; this
//! module fails loudly rather than pretending to run a server.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use horizon_perf_format::v1::HorizonOptions;

use crate::{
    config::{self, Setup},
    lists::Lists,
    state::ServerState,
};

/// Parse an upstream-style dedicated argument (`--key value` or `--key=value`).
pub fn option_value(args: &[String], name: &str) -> Option<String> {
    let mut iterator = args.iter();
    while let Some(argument) = iterator.next() {
        if argument == name {
            return iterator.next().cloned();
        }
        if let Some(value) = argument.strip_prefix(&format!("{name}=")) {
            return Some(value.to_owned());
        }
    }
    None
}

/// What startup needs from the operator before a world can be opened.
#[derive(Debug, PartialEq, Eq)]
pub struct DedicatedStartup {
    pub universe: PathBuf,
    pub resources: PathBuf,
    pub level_name: String,
    pub port: Option<u16>,
}

/// Validate the private internal argv and the operator's explicit EULA acceptance.
pub fn prepare(args: &[String]) -> Result<DedicatedStartup, String> {
    let universe = PathBuf::from(option_value(args, "--universe").unwrap_or_else(|| ".".to_owned()));
    let resources = PathBuf::from(
        option_value(args, "--resources")
            .ok_or("headless engine requires a verified --resources directory")?,
    );
    if !args.iter().any(|argument| argument == "--dedicated") {
        return Err("headless engine requires --dedicated".to_owned());
    }
    let eula = fs::read_to_string(universe.join("eula.txt")).map_err(|error| {
        format!("cannot read {}/eula.txt: {error}; the EULA must be accepted explicitly", universe.display())
    })?;
    if !eula.lines().any(|line| line.trim() == "eula=true") {
        return Err(format!(
            "{}/eula.txt does not contain eula=true; the EULA must be accepted explicitly",
            universe.display()
        ));
    }
    if !resources.is_dir() {
        return Err(format!(
            "verified resources directory does not exist: {}",
            resources.display()
        ));
    }
    let properties_path = universe.join("server.properties");
    let level_name = if properties_path.is_file() {
        let properties = horizon_server_files::properties::ServerProperties::from_file(
            &properties_path,
            &mut horizon_server_files::properties::SystemEntropy::default(),
        )
        .map_err(|error| format!("server.properties: {error}"))?;
        properties.level_name.clone()
    } else {
        "world".to_owned()
    };
    let port = option_value(args, "--port")
        .and_then(|value| value.parse::<u16>().ok())
        .or_else(|| option_value(args, "--port").map(|_| 25565));
    Ok(DedicatedStartup {
        universe,
        resources,
        level_name,
        port,
    })
}

/// Validate startup and build the portable state. The game loop is still missing.
pub fn run(args: &[String]) -> Result<(), String> {
    let startup = prepare(args)?;
    run_with(&startup)
}

fn run_with(startup: &DedicatedStartup) -> Result<(), String> {
    run_with_input(startup, None)
}

/// Run the portable console/lifecycle shell. `input` lets tests drive commands without stdin.
fn run_with_input(startup: &DedicatedStartup, input: Option<Vec<String>>) -> Result<(), String> {
    let lists = Arc::new(Mutex::new(Lists::load()));
    let (_console_tx, console_rx) = std::sync::mpsc::channel();
    let mut state = ServerState::new(lists, console_rx, HorizonOptions::default());
    state.view = (10, 10);
    let properties_path = startup.universe.join("server.properties");
    let props = horizon_server_files::properties::ServerProperties::from_file(
        &properties_path,
        &mut horizon_server_files::properties::SystemEntropy::default(),
    )
    .map_err(|error| format!("server.properties: {error}"))?;
    config::set_setup(Setup {
        props,
        universe: startup.universe.clone(),
        level_name: startup.level_name.clone(),
        port: startup.port,
        started: std::time::Instant::now(),
        allow_missing_mods: false,
    });
    // Console thread: the dedicated loop's stdin handling, without Game/command dispatch.
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop_flag = stop.clone();
    let commands = input.unwrap_or_else(|| {
        use std::io::BufRead;
        std::io::stdin()
            .lock()
            .lines()
            .map_while(Result::ok)
            .collect()
    });
    std::thread::Builder::new()
        .name("Server console".to_owned())
        .spawn(move || {
            for line in commands {
                let line = line.trim();
                if line.eq_ignore_ascii_case("stop") || line.eq_ignore_ascii_case("/stop") {
                    log::info!("Stopping server");
                    stop_flag.store(true, std::sync::atomic::Ordering::Relaxed);
                    break;
                }
                if line.eq_ignore_ascii_case("help") || line.eq_ignore_ascii_case("/help") {
                    log::info!("Available headless console commands: stop, help, status");
                } else if line.eq_ignore_ascii_case("status") {
                    log::info!("headless console shell: gameplay engine is not ported yet");
                } else if !line.is_empty() {
                    log::warn!("unknown headless console command: {line}");
                }
            }
        })
        .map_err(|error| format!("cannot start console thread: {error}"))?;
    while !stop.load(std::sync::atomic::Ordering::Relaxed) {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    log::info!("Saving players");
    log::info!("Saving worlds");
    Err(concat!(
        "headless gameplay loop is not ported yet: the console/lifecycle shell ran, but the ",
        "dedicated tick loop still lives on the Game type"
    )
    .to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str, accepted: bool) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "horizon-headless-entry-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("resources")).unwrap();
        fs::write(
            dir.join("eula.txt"),
            if accepted { "eula=true\n" } else { "# not accepted\n" },
        )
        .unwrap();
        fs::write(dir.join("server.properties"), "level-name=world\n").unwrap();
        dir
    }

    #[test]
    fn prepare_requires_explicit_eula_and_resources() {
        let dir = fixture("refused", false);
        let args = vec![
            "--resources".to_owned(),
            dir.join("resources").display().to_string(),
            "--dedicated".to_owned(),
            "--universe".to_owned(),
            dir.display().to_string(),
        ];
        assert!(prepare(&args).unwrap_err().contains("eula=true"));
        fs::write(dir.join("eula.txt"), "eula=true\n").unwrap();
        let startup = prepare(&args).unwrap();
        assert_eq!(startup.level_name, "world");
        assert_eq!(startup.universe, dir);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn run_reports_the_unported_loop_instead_of_pretending() {
        let dir = fixture("loop", true);
        let startup = prepare(&[
            "--resources".to_owned(),
            dir.join("resources").display().to_string(),
            "--dedicated".to_owned(),
            "--universe".to_owned(),
            dir.display().to_string(),
        ])
        .unwrap();
        let error = run_with_input(&startup, Some(vec!["help".to_owned(), "stop".to_owned()]))
            .unwrap_err();
        assert!(error.contains("gameplay loop is not ported yet"), "{error}");
        fs::remove_dir_all(&dir).unwrap();
    }
}
