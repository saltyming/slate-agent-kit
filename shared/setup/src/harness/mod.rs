//! Server registration and native configuration, shared across the four harnesses.
//!
//! Owns the per-server environment, the name each server is registered under,
//! the command lines of the harness CLIs, and the types the install steps
//! exchange. The per-harness behaviour lives in the `claude`, `codex`, `kimi`
//! and `agy` submodules. It does not decide when to register; `install` and
//! `mcp` do.
//!
//! A server is named by its binary (`dispatch`, `palette`) in the descriptor,
//! the binaries step and [`Ctx::servers`]. Wherever a harness sees it (the
//! registration command lines, configuration keys and approval entries, the
//! Kimi plugin, the manifest's registration records and [`Outcome`]) it goes by
//! its registered name, [`registered_name`].
//!
//! Main entry points: [`Ctx`], [`server_env`], [`registered_name`],
//! [`DISPATCH_PREAPPROVED_TOOLS`], [`shell_quote`], [`Outcome`],
//! [`SubagentPrefs`] and [`run_cli`].

pub mod agy;
pub mod claude;
pub mod codex;
pub mod kimi;

use crate::config::Change;
use crate::env::{Env, Harness};
use crate::error::{Error, Result};
use crate::manifest::Registration;
use std::path::{Path, PathBuf};
use std::process::Output;

/// Inputs shared by registration and native configuration.
#[derive(Debug, Clone)]
pub struct Ctx {
    /// Target harness.
    pub harness: Harness,
    /// Resolved harness home.
    pub home: PathBuf,
    /// The harness's default home (`~/.claude` and so on).
    pub default_home: PathBuf,
    /// Binary folder.
    pub bin_dir: PathBuf,
    /// Workspace roots, as OS path strings.
    pub roots: Vec<String>,
    /// Servers to register.
    pub servers: Vec<String>,
    /// Version written into the Kimi plugin manifest.
    pub version: String,
}

impl Ctx {
    /// True when the home is the harness's default location.
    pub fn is_default_home(&self) -> bool {
        crate::util::same_path(&self.home, &self.default_home)
    }

    /// The roots joined as an OS path list, or `None` when no roots were given.
    pub fn roots_value(&self) -> Option<String> {
        if self.roots.is_empty() {
            return None;
        }
        std::env::join_paths(&self.roots)
            .ok()
            .map(|p| p.to_string_lossy().into_owned())
    }

    /// The folder dispatch keeps its state in.
    pub fn state_home(&self) -> PathBuf {
        self.layout().state_home
    }

    /// The layout of the harness home.
    pub fn layout(&self) -> crate::layout::Layout {
        crate::layout::Layout::new(self.harness, &self.home)
    }
}

/// The name the dispatch server is registered under in every harness.
///
/// The Claude desktop app keeps a list of server names for its own features
/// and starts Claude Code with that list as `deniedMcpServers`; `dispatch` is
/// on it, so a server registered as `dispatch` never starts in a desktop
/// session. The binary keeps its name. The dispatch server names its own entry
/// with the same value when it starts a codex backend
/// (`shared/mcp-servers/dispatch/src/backend.rs`).
pub const DISPATCH_REGISTERED_NAME: &str = "slate-dispatch";

/// The name `server`, a binary name, is registered under in a harness.
pub fn registered_name(server: &str) -> &str {
    match server {
        "dispatch" => DISPATCH_REGISTERED_NAME,
        other => other,
    }
}

/// The binary name of the server registered as `name`: the known server whose
/// [`registered_name`] it is, or `name` itself, which is how every server
/// retired before 26.12.2 was registered.
pub fn binary_name(name: &str) -> &str {
    crate::descriptor::KNOWN_SERVERS
        .iter()
        .find(|s| registered_name(s) == name)
        .copied()
        .unwrap_or(name)
}

/// The dispatch tools pre-approved where the harness grants approval per tool:
/// the consultation, which runs its backend read-only, and the tools that only
/// read the run store. Submitting, steering and cancelling keep the harness's
/// own approval.
pub const DISPATCH_PREAPPROVED_TOOLS: [&str; 5] = [
    "dispatch_consult",
    "dispatch_status",
    "dispatch_list",
    "dispatch_logs",
    "dispatch_backends",
];

/// The environment variables a server is registered with.
///
/// dispatch gets `SLATE_HARNESS`, which picks the harness whose session log a
/// consultation forwards, and `KIMI_CODE_HOME` for a Kimi home that is not the
/// default, where that log lives.
pub fn server_env(ctx: &Ctx, server: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let kimi_custom = ctx.harness == Harness::Kimi && !ctx.is_default_home();
    match server {
        "dispatch" => {
            out.push((
                "SLATE_AGENT_STATE_HOME".to_string(),
                ctx.state_home().to_string_lossy().into_owned(),
            ));
            out.push(("SLATE_HARNESS".to_string(), ctx.harness.name().to_string()));
            if let Some(r) = ctx.roots_value() {
                out.push(("DISPATCH_EXTRA_ROOTS".to_string(), r));
            }
            if kimi_custom {
                out.push((
                    "KIMI_CODE_HOME".to_string(),
                    ctx.home.to_string_lossy().into_owned(),
                ));
            }
        }
        "palette" => {
            if let Some(r) = ctx.roots_value() {
                out.push(("PALETTE_EXTRA_ROOTS".to_string(), r));
            }
        }
        _ => {}
    }
    out
}

/// The prefix that sets `var` to `value` for one command, in the shell the platform's
/// users run: `VAR='value' ` in a POSIX shell, `$env:VAR='value'; ` in PowerShell.
pub fn env_prefix(platform: &str, var: &str, value: &str) -> String {
    if platform.contains("windows") {
        format!("$env:{var}='{}'; ", value.replace('\'', "''"))
    } else {
        format!("{var}={} ", shell_quote(value))
    }
}

/// Quotes `s` for display in the shell the platform's users run: PowerShell on
/// Windows, a POSIX shell elsewhere.
pub fn arg_quote(platform: &str, s: &str) -> String {
    if platform.contains("windows") {
        let plain = !s.is_empty()
            && s.chars().all(|c| {
                c.is_ascii_alphanumeric()
                    || matches!(
                        c,
                        '/' | '.' | '_' | '-' | '=' | ':' | ',' | '+' | '@' | '\\'
                    )
            });
        if plain {
            s.to_string()
        } else {
            format!("'{}'", s.replace('\'', "''"))
        }
    } else {
        shell_quote(s)
    }
}

/// Quotes `s` for display in a POSIX shell command line.
pub fn shell_quote(s: &str) -> String {
    let plain = !s.is_empty()
        && s.chars().all(|c| {
            c.is_ascii_alphanumeric()
                || matches!(
                    c,
                    '/' | '.' | '_' | '-' | '=' | ':' | ',' | '+' | '@' | '\\'
                )
        });
    if plain {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

/// What a registration step did.
#[derive(Debug, Default)]
pub struct Outcome {
    /// Registrations made.
    pub registered: Vec<Registration>,
    /// Facts for the report.
    pub notes: Vec<String>,
    /// Commands the user has to run because the installer could not.
    pub manual: Vec<String>,
    /// Servers that ended up registered, or removed, by their registered names.
    pub servers_done: Vec<String>,
    /// Backups made while registering, as `(original, backup)`.
    pub backups: Vec<(PathBuf, PathBuf)>,
    /// Removals the harness CLI ran and refused, as `(server, its message)`.
    pub refused: Vec<(String, String)>,
    /// A registration that failed after earlier ones succeeded; those stay recorded.
    pub failure: Option<Error>,
}

/// The subagent default from `subagent-prefs.md`; a blank field means "not set".
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubagentPrefs {
    /// Default subagent model.
    pub model: String,
    /// Default subagent reasoning effort.
    pub effort: String,
}

/// The changes one file edit made, plus refusals that left parts of it untouched.
#[derive(Debug, Default)]
pub struct EditOutcome {
    /// Keys that changed.
    pub changes: Vec<Change>,
    /// Edits that were refused, each naming what to fix.
    pub refusals: Vec<Error>,
    /// Records of earlier edits that were undone (because the value is now unset).
    pub undone: Vec<Vec<String>>,
}

/// Runs a harness CLI and returns its output.
pub fn run_cli(
    env: &Env,
    program: &str,
    args: &[String],
    extra_env: &[(String, String)],
    remove_env: &[&str],
) -> Result<Output> {
    let mut cmd = env.command(program);
    cmd.args(args);
    for (k, v) in extra_env {
        cmd.env(k, v);
    }
    for k in remove_env {
        cmd.env_remove(k);
    }
    cmd.output().map_err(|e| {
        Error::command(format!("cannot run `{program}`: {e}"))
            .with_fix(format!("check that `{program}` is installed and on PATH"))
    })
}

/// The stderr of a failed command, trimmed to a readable size.
pub fn stderr_text(out: &Output) -> String {
    let text = String::from_utf8_lossy(&out.stderr);
    let text = text.trim();
    let mut s: String = text.chars().take(600).collect();
    if text.chars().count() > 600 {
        s.push_str("...");
    }
    s
}

/// The binary path of `server` in `bin_dir`.
pub fn server_binary(env: &Env, bin_dir: &Path, server: &str) -> PathBuf {
    crate::binaries::binary_path(env, bin_dir, server)
}

#[cfg(test)]
pub(crate) fn test_ctx(harness: Harness, home: &str, default_home: &str) -> Ctx {
    Ctx {
        harness,
        home: PathBuf::from(home),
        default_home: PathBuf::from(default_home),
        bin_dir: PathBuf::from("/bin"),
        roots: Vec::new(),
        servers: vec!["dispatch".into(), "palette".into()],
        version: "13.0.0".into(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn arg_quote_follows_the_platform_shell() {
        assert_eq!(
            super::arg_quote("x86_64-unknown-linux-gnu", "it's"),
            "'it'\\''s'"
        );
        assert_eq!(
            super::arg_quote("x86_64-pc-windows-msvc", "C:\\a b"),
            "'C:\\a b'"
        );
        assert_eq!(
            super::arg_quote("x86_64-pc-windows-msvc", "C:\\O'Brien"),
            "'C:\\O''Brien'"
        );
        assert_eq!(
            super::arg_quote("x86_64-pc-windows-msvc", "C:\\plain"),
            "C:\\plain"
        );
    }

    #[test]
    fn env_prefix_follows_the_platform_shell() {
        assert_eq!(
            super::env_prefix("aarch64-apple-darwin", "V", "/a b"),
            "V='/a b' "
        );
        assert_eq!(
            super::env_prefix("x86_64-pc-windows-msvc", "V", "C:\\a's"),
            "$env:V='C:\\a''s'; "
        );
    }

    use super::*;

    fn get<'a>(env: &'a [(String, String)], k: &str) -> Option<&'a str> {
        env.iter()
            .find(|(key, _)| key == k)
            .map(|(_, v)| v.as_str())
    }

    #[test]
    fn claude_environment_per_server() {
        let mut ctx = test_ctx(Harness::Claude, "/h/.claude", "/h/.claude");
        assert!(
            server_env(&ctx, "aside").is_empty(),
            "a retired server gets nothing"
        );
        let d = server_env(&ctx, "dispatch");
        assert_eq!(get(&d, "SLATE_AGENT_STATE_HOME"), Some("/h/.claude"));
        assert_eq!(get(&d, "SLATE_HARNESS"), Some("claude"));
        assert_eq!(get(&d, "DISPATCH_EXTRA_ROOTS"), None);
        assert!(server_env(&ctx, "palette").is_empty());
        let sep = if cfg!(windows) { ";" } else { ":" };
        ctx.roots = vec!["/w/a".into(), "/w/b".into()];
        assert_eq!(
            get(&server_env(&ctx, "dispatch"), "DISPATCH_EXTRA_ROOTS"),
            Some(format!("/w/a{sep}/w/b").as_str())
        );
        assert_eq!(
            get(&server_env(&ctx, "palette"), "PALETTE_EXTRA_ROOTS"),
            Some(format!("/w/a{sep}/w/b").as_str())
        );
    }

    #[test]
    fn codex_and_kimi_keep_state_under_the_kit_folder() {
        let ctx = test_ctx(Harness::Codex, "/h/.codex", "/h/.codex");
        let d = server_env(&ctx, "dispatch");
        assert_eq!(
            Path::new(get(&d, "SLATE_AGENT_STATE_HOME").unwrap()),
            Path::new("/h/.codex").join("slate-agent-kit")
        );
        assert_eq!(get(&d, "SLATE_HARNESS"), Some("codex"));
        assert_eq!(get(&d, "KIMI_CODE_HOME"), None);
        let ctx = test_ctx(Harness::Kimi, "/h/.kimi-code", "/h/.kimi-code");
        assert_eq!(
            get(&server_env(&ctx, "dispatch"), "SLATE_HARNESS"),
            Some("kimi")
        );
    }

    #[test]
    fn kimi_passes_its_home_only_when_it_is_not_the_default() {
        let ctx = test_ctx(Harness::Kimi, "/h/.kimi-code", "/h/.kimi-code");
        assert_eq!(get(&server_env(&ctx, "dispatch"), "KIMI_CODE_HOME"), None);
        let ctx = test_ctx(Harness::Kimi, "/x/kimi", "/h/.kimi-code");
        assert_eq!(
            get(&server_env(&ctx, "dispatch"), "KIMI_CODE_HOME"),
            Some("/x/kimi")
        );
        assert_eq!(get(&server_env(&ctx, "palette"), "KIMI_CODE_HOME"), None);
    }

    /// The `deniedMcpServers` names the Claude desktop app passed to a Claude
    /// Code session on 2026-12-13 (Claude Code 2.1.345).
    const DESKTOP_DENIED: [&str; 26] = [
        "claude browser",
        "claude code android emulator",
        "claude code ios simulator",
        "claude preview",
        "claude for chrome",
        "framebuffer",
        "window halo",
        "ccd connectors",
        "ccd session",
        "ccd settings",
        "ccd turn",
        "ccd view",
        "claude in chrome",
        "computer use",
        "cowork",
        "cowork onboarding",
        "dev debug",
        "dispatch",
        "mcp registry",
        "plugins",
        "remote devices",
        "scheduled tasks",
        "session info",
        "skills",
        "ccd host",
        "ccd window",
    ];

    #[test]
    fn registered_names_stay_off_the_desktop_app_list_and_map_back() {
        assert_eq!(registered_name("dispatch"), "slate-dispatch");
        assert_eq!(registered_name("palette"), "palette");
        assert_eq!(registered_name("aside"), "aside");
        for s in crate::descriptor::KNOWN_SERVERS {
            let name = registered_name(s);
            let spaced = name.to_lowercase().replace(['-', '_'], " ");
            assert!(!DESKTOP_DENIED.contains(&spaced.as_str()), "{name}");
            assert_eq!(binary_name(name), s);
        }
        assert_eq!(binary_name("dispatch"), "dispatch");
        assert_eq!(binary_name("aside"), "aside");
    }

    #[test]
    fn quoting_for_display() {
        assert_eq!(shell_quote("/a/b-c_d.e"), "/a/b-c_d.e");
        assert_eq!(shell_quote("a b"), "'a b'");
        assert_eq!(shell_quote("it's"), "'it'\\''s'");
        assert_eq!(shell_quote(""), "''");
    }
}
