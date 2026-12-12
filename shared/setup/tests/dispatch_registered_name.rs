//! An installation made before 26.12.2 registered the dispatch server as
//! `dispatch`; the next install registers it as `slate-dispatch` and retires the
//! old registration and its approvals, and keeps the binary.
//!
//! Each test installs with the current release, rewrites what that left in the
//! harness (registrations, approvals, the Kimi plugin, the manifest) back to the
//! old name, and installs again with the stand-in harness CLIs. Nothing touches
//! the real home.

mod support;

use slate_setup::binaries::exe_name;
use slate_setup::env::Harness;
use slate_setup::json::Json;
use slate_setup::manifest::Manifest;
use std::fs;
use std::path::{Path, PathBuf};
use support::{ReleaseServer, Sandbox, read};

const ALL: [Harness; 4] = [Harness::Claude, Harness::Codex, Harness::Kimi, Harness::Agy];

fn started(h: Harness) -> (Sandbox, ReleaseServer) {
    let mut sb = Sandbox::new(h);
    let server = ReleaseServer::start(&sb.env.platform(), None, true, true);
    sb.use_release(&server);
    (sb, server)
}

fn install(sb: &Sandbox) -> support::Outcome {
    // Kimi's plugin runtime starts servers outside any project, so a root is always given.
    let roots = sb.dir.path().to_string_lossy().into_owned();
    sb.run("install", &["--roots", roots.as_str()])
}

fn manifest(sb: &Sandbox) -> Manifest {
    Manifest::load(&sb.layout().manifest_dir, &sb.kit(), sb.harness)
        .unwrap()
        .expect("the kit manifest")
}

fn dispatch_bin(sb: &Sandbox) -> PathBuf {
    sb.bin_dir.join(exe_name(&sb.env.platform(), "dispatch"))
}

/// The files an install writes the registered name into: the manifest, the
/// harness configuration, agy's server registry and the Kimi plugin.
fn names_the_server(path: &Path) -> bool {
    let name = path.file_name().unwrap().to_string_lossy();
    name.ends_with("-manifest.toml")
        || [
            "settings.json",
            "config.toml",
            "mcp_config.json",
            "kimi.plugin.json",
        ]
        .contains(&name.as_ref())
        || (name == "SKILL.md" && path.components().any(|c| c.as_os_str() == "managed"))
}

/// Rewrites `slate-dispatch` to `dispatch` in every file under `dir` an
/// install writes the registered name into, as a release before 26.12.2 left them.
fn back_to_the_old_name(dir: &Path) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            back_to_the_old_name(&path);
        } else if names_the_server(&path) {
            let text = read(&path);
            if text.contains("slate-dispatch") {
                fs::write(&path, text.replace("slate-dispatch", "dispatch")).unwrap();
            }
        }
    }
}

/// The approvals in a JSON `permissions.allow` list.
fn allow_list(file: &Path) -> Vec<String> {
    if !file.exists() {
        return Vec::new();
    }
    let j = Json::parse(&read(file)).unwrap();
    match j.get("permissions").and_then(|p| p.get("allow")) {
        Some(Json::Array(items)) => items
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        _ => Vec::new(),
    }
}

/// Checks that the harness configuration names the server only as `slate-dispatch`.
fn assert_configured_under_the_new_name(sb: &Sandbox) {
    let h = sb.harness.name();
    match sb.harness {
        Harness::Claude => {
            let allow = allow_list(&sb.home().join("settings.json"));
            assert!(
                allow.contains(&"mcp__slate-dispatch__dispatch_consult".to_string()),
                "{h}: {allow:?}"
            );
            assert!(
                !allow.iter().any(|a| a.starts_with("mcp__dispatch__")),
                "{h}: {allow:?}"
            );
        }
        Harness::Codex => {
            let cfg: toml::Table = toml::from_str(&read(&sb.home().join("config.toml"))).unwrap();
            let servers = cfg["mcp_servers"].as_table().unwrap();
            assert!(servers.get("dispatch").is_none(), "{h}: {servers:?}");
            assert_eq!(
                servers["slate-dispatch"]["tools"]["dispatch_consult"]["approval_mode"].as_str(),
                Some("approve"),
                "{h}"
            );
        }
        Harness::Agy => {
            let gemini = sb.home();
            let allow = allow_list(&gemini.join("antigravity-cli").join("settings.json"));
            assert!(
                allow.contains(&"mcp(slate-dispatch/dispatch_consult)".to_string()),
                "{h}: {allow:?}"
            );
            assert!(
                !allow.iter().any(|a| a.starts_with("mcp(dispatch/")),
                "{h}: {allow:?}"
            );
            let registry =
                Json::parse(&read(&gemini.join("config").join("mcp_config.json"))).unwrap();
            let servers = registry.get("mcpServers").unwrap();
            assert!(servers.get("dispatch").is_none(), "{h}");
            assert!(servers.get("slate-dispatch").is_some(), "{h}");
        }
        Harness::Kimi => {
            let plugin = sb.home().join("plugins/managed/slate-agent-kit-mcp");
            let j = Json::parse(&read(&plugin.join("kimi.plugin.json"))).unwrap();
            let servers = j.get("mcpServers").unwrap();
            assert!(servers.get("dispatch").is_none(), "{h}");
            let command = servers
                .get("slate-dispatch")
                .and_then(|s| s.get("command"))
                .and_then(Json::as_str)
                .unwrap();
            assert_eq!(Path::new(command), dispatch_bin(sb), "{h}");
            let skill = read(&plugin.join("SKILL.md"));
            assert!(
                skill.contains("_slate-dispatch__dispatch_consult`"),
                "{h}: {skill}"
            );
        }
    }
}

#[test]
fn an_install_under_the_old_name_is_registered_again_as_slate_dispatch_and_keeps_its_binary() {
    for h in ALL {
        let (sb, _server) = started(h);
        let name = h.name();
        let out = install(&sb);
        assert_eq!(out.code, 0, "{name}: {}", out.out);
        back_to_the_old_name(&sb.user_home);
        assert!(
            manifest(&sb)
                .registrations
                .iter()
                .all(|r| r.server != "slate-dispatch"),
            "{name}: the earlier release is in place"
        );

        sb.clear_log();
        let out = install(&sb);
        assert_eq!(out.code, 0, "{name}: {}", out.out);
        let how = if h == Harness::Kimi {
            "remove from the Kimi plugin"
        } else {
            "unregister"
        };
        assert!(
            out.out.contains(&format!(
                "{how} dispatch (registered as slate-dispatch from now on)"
            )),
            "{name}: {}",
            out.out
        );
        if h != Harness::Kimi {
            assert!(
                sb.removed_servers().contains(&"dispatch".to_string()),
                "{name}: {:?}",
                sb.cli_calls()
            );
            let added: Vec<String> = sb.added_servers().into_iter().map(|(n, _)| n).collect();
            assert_eq!(added, ["slate-dispatch", "palette"], "{name}");
        }
        // Install downloads the binaries after the retirement, so the file
        // alone would not show it was kept: neither the plan nor the run removes it.
        let bin = dispatch_bin(&sb).display().to_string();
        assert!(
            !out.out.contains(&format!("remove {bin}"))
                && !out.out.contains(&format!("removed {bin}")),
            "{name}: {}",
            out.out
        );
        assert!(dispatch_bin(&sb).is_file(), "{name}: the binary stays");
        let m = manifest(&sb);
        assert!(m.lists_binary(&dispatch_bin(&sb)), "{name}");
        assert!(
            m.registrations.iter().all(|r| r.server != "dispatch"),
            "{name}: {m:?}"
        );
        assert!(
            m.config
                .iter()
                .all(|c| !c.path.iter().any(|p| p == "dispatch")
                    && !c.added.iter().any(
                        |a| a.starts_with("mcp__dispatch__") || a.starts_with("mcp(dispatch/")
                    )),
            "{name}: {m:?}"
        );
        assert_configured_under_the_new_name(&sb);

        // A later run has nothing left to retire.
        let out = install(&sb);
        assert_eq!(out.code, 0, "{name}: {}", out.out);
        assert!(
            !out.out.contains("no longer registers"),
            "{name}: {}",
            out.out
        );
        assert_configured_under_the_new_name(&sb);
    }
}

#[test]
fn uninstall_after_the_upgrade_removes_the_new_registration_and_the_binary() {
    let (sb, _server) = started(Harness::Claude);
    assert_eq!(install(&sb).code, 0);
    back_to_the_old_name(&sb.user_home);
    assert_eq!(install(&sb).code, 0);
    sb.clear_log();
    let out = sb.run("uninstall", &[]);
    assert_eq!(out.code, 0, "{}", out.out);
    let removed = sb.removed_servers();
    assert!(
        removed.contains(&"slate-dispatch".to_string())
            && !removed.contains(&"dispatch".to_string()),
        "{removed:?}"
    );
    assert!(!dispatch_bin(&sb).exists());
    assert!(allow_list(&sb.home().join("settings.json")).is_empty());
}

#[test]
fn configure_retires_the_old_registration_without_touching_the_binary() {
    for h in ALL {
        let (sb, _server) = started(h);
        let name = h.name();
        assert_eq!(install(&sb).code, 0, "{name}");
        back_to_the_old_name(&sb.user_home);
        let before = fs::read(dispatch_bin(&sb)).unwrap();
        let roots = sb.dir.path().to_string_lossy().into_owned();
        let out = sb.run("configure", &["--roots", roots.as_str()]);
        assert_eq!(out.code, 0, "{name}: {}", out.out);
        assert!(
            out.out
                .contains("dispatch (registered as slate-dispatch from now on)"),
            "{name}: {}",
            out.out
        );
        assert_eq!(
            fs::read(dispatch_bin(&sb)).unwrap(),
            before,
            "{name}: configure keeps the installed binary"
        );
        assert!(manifest(&sb).lists_binary(&dispatch_bin(&sb)), "{name}");
        assert_configured_under_the_new_name(&sb);
    }
}

#[test]
fn the_mcp_command_retires_the_old_registration_and_keeps_the_binary() {
    for h in [Harness::Claude, Harness::Codex, Harness::Agy] {
        let (sb, _server) = started(h);
        let name = h.name();
        let roots = sb.dir.path().to_string_lossy().into_owned();
        let args = [
            "--harness",
            name,
            "--roots",
            roots.as_str(),
            "--slate-version",
            "0.7.0",
        ];
        let out = sb.run("mcp", &args);
        assert_eq!(out.code, 0, "{name}: {}", out.out);
        back_to_the_old_name(&sb.user_home);
        let before = fs::read(dispatch_bin(&sb)).unwrap();

        sb.clear_log();
        let mut skip = args.to_vec();
        skip.extend(["--binaries", "skip"]);
        let out = sb.run("mcp", &skip);
        assert_eq!(out.code, 0, "{name}: {}", out.out);
        assert!(
            out.out
                .contains("unregister dispatch (registered as slate-dispatch from now on)"),
            "{name}: {}",
            out.out
        );
        assert!(
            sb.removed_servers().contains(&"dispatch".to_string()),
            "{name}"
        );
        assert_eq!(fs::read(dispatch_bin(&sb)).unwrap(), before, "{name}");
        assert!(
            out.out.contains("Register slate-dispatch, palette"),
            "{name}: {}",
            out.out
        );
    }
}

/// True when the harness still has the server under its old name: a recorded
/// registration, or for Kimi an entry of the installer's plugin.
fn still_registered_as_dispatch(sb: &Sandbox) -> bool {
    if sb.harness == Harness::Kimi {
        let plugin = sb
            .home()
            .join("plugins/managed/slate-agent-kit-mcp/kimi.plugin.json");
        let j = Json::parse(&read(&plugin)).unwrap();
        return j.get("mcpServers").unwrap().get("dispatch").is_some();
    }
    manifest(sb)
        .registrations
        .iter()
        .any(|r| r.server == "dispatch")
}

#[test]
fn an_install_that_skips_the_binaries_leaves_the_old_registration_in_place() {
    for h in ALL {
        let (sb, _server) = started(h);
        let name = h.name();
        assert_eq!(install(&sb).code, 0, "{name}");
        back_to_the_old_name(&sb.user_home);

        sb.clear_log();
        let roots = sb.dir.path().to_string_lossy().into_owned();
        let out = sb.run(
            "install",
            &["--roots", roots.as_str(), "--binaries", "skip"],
        );
        assert_eq!(out.code, 0, "{name}: {}", out.out);
        assert!(
            !out.out.contains("registered as slate-dispatch from now on"),
            "{name}: a run that registers nothing does not move the registration: {}",
            out.out
        );
        assert!(
            !sb.removed_servers().contains(&"dispatch".to_string()),
            "{name}: {:?}",
            sb.cli_calls()
        );
        assert!(still_registered_as_dispatch(&sb), "{name}");
        assert!(dispatch_bin(&sb).is_file(), "{name}");
    }
}

#[test]
fn a_failed_download_leaves_the_old_registration_in_place() {
    for h in ALL {
        let (mut sb, _server) = started(h);
        let name = h.name();
        assert_eq!(install(&sb).code, 0, "{name}");
        back_to_the_old_name(&sb.user_home);

        let bad = ReleaseServer::start(&sb.env.platform(), Some("dispatch"), true, true);
        sb.use_release(&bad);
        sb.clear_log();
        let out = install(&sb);
        assert_eq!(out.code, 1, "{name}: {}", out.out);
        assert!(out.out.contains("checksum mismatch"), "{name}: {}", out.out);
        assert!(
            !sb.removed_servers().contains(&"dispatch".to_string()),
            "{name}: {:?}",
            sb.cli_calls()
        );
        assert!(still_registered_as_dispatch(&sb), "{name}");
        assert!(dispatch_bin(&sb).is_file(), "{name}");
    }
}
