//! The `mcp` command: binaries and server registration for one or more
//! harnesses, without a kit.
//!
//! Owns the flow used by slate's `tooling/install-mcp.sh`: retire the servers
//! the harness's `mcp` manifest recorded and this release no longer ships (the
//! same step, order and summary an install runs, `retire`), obtain the dispatch
//! and palette binaries (and `agent-guard` beside them on Linux and
//! macOS; it is not a server and is never registered), register the servers
//! with each named harness, or unregister them. Registrations, edited keys and
//! the installed binaries are recorded in
//! `<home>/.slate-agent-kit-mcp-manifest.toml` so the reverse is exact and an
//! installed binary has an owner. It never touches instruction files, prefs or
//! the subagent configuration, and never removes a binary it installed.
//!
//! Main entry points: [`run`] and [`MCP_KIT`].

use crate::binaries::{self, HttpFetch, Mode, NoFetch};
use crate::created;
use crate::env::{Env, Harness};
use crate::error::{Error, Result};
use crate::harness::Ctx;
use crate::layout::Layout;
use crate::manifest::Manifest;
use crate::options::Options;
use crate::report::Report;
use crate::retire;
use crate::serve;
use crate::ui::Ui;
use crate::wizard::parse_roots;
use std::path::PathBuf;

/// One harness `mcp` installs into: its home and layout, its manifest, and
/// what retiring the servers that manifest recorded involves.
struct Target {
    harness: Harness,
    home: PathBuf,
    layout: Layout,
    /// The manifest as loaded, with every step's result recorded in it.
    manifest: Manifest,
    /// The retirement context and plan, made once for the summary and carried out as shown.
    retirement: retire::Context,
    plan: retire::Plan,
    /// The retired servers no longer registered with the harness, once the plan's first part ran.
    gone: Vec<String>,
    /// The registrations under an earlier name, split off `plan` when the run
    /// applies it; they go once the new name is registered.
    renames: retire::Plan,
}

/// The manifest name of the `mcp` command.
pub const MCP_KIT: &str = "slate-agent-kit-mcp";

/// The servers `manifest` records for `harness`, or `fallback` when it records none.
///
/// A manifest written by an earlier release may record servers that are no
/// longer known, such as aside; uninstalling unregisters them too.
fn recorded_servers(manifest: &Manifest, harness: Harness, fallback: &[String]) -> Vec<String> {
    let recorded: Vec<String> = manifest
        .registrations
        .iter()
        .filter(|r| r.harness == harness.name() && r.kind == "mcp")
        .map(|r| r.server.clone())
        .collect();
    if recorded.is_empty() {
        fallback.to_vec()
    } else {
        recorded
    }
}

/// [`recorded_servers`] of the manifest in `home`, for the summary; an unreadable manifest shows `fallback`.
fn recorded_or(home: &std::path::Path, harness: Harness, fallback: &[String]) -> Vec<String> {
    match Manifest::load(&Layout::new(harness, home).manifest_dir, MCP_KIT, harness) {
        Ok(Some(m)) => recorded_servers(&m, harness, fallback),
        _ => fallback.to_vec(),
    }
}

/// Runs the `mcp` command and returns its report.
pub fn run(env: &Env, ui: &mut Ui, opts: &Options) -> Result<Report> {
    let mut harnesses = opts.harnesses.clone();
    harnesses.sort();
    harnesses.dedup();
    if opts.home.is_some() && harnesses.len() != 1 {
        return Err(Error::usage(
            "`--home` applies to exactly one `--harness`; use CLAUDE_CONFIG_DIR, CODEX_HOME or KIMI_CODE_HOME for several (agy always uses .gemini under the process home)",
        ));
    }
    if let (Some(home), [h]) = (&opts.home, harnesses.as_slice()) {
        crate::layout::check_home(env, *h, home)?;
    }
    if opts.uninstall && harnesses.is_empty() {
        return Err(Error::usage(
            "`mcp --uninstall` needs at least one `--harness`",
        ));
    }
    let bin_dir = opts
        .bin_dir
        .clone()
        .unwrap_or_else(|| env.default_bin_dir());
    let servers: Vec<String> = crate::descriptor::KNOWN_SERVERS
        .iter()
        .map(|s| s.to_string())
        .collect();
    // The names the harnesses know the servers by, for the summary and for an
    // uninstall whose manifest records no registration.
    let registered: Vec<String> = servers
        .iter()
        .map(|s| crate::harness::registered_name(s).to_string())
        .collect();
    let home_of = |h: Harness| opts.home.clone().unwrap_or_else(|| env.harness_home(h));

    let roots = match &opts.roots {
        Some(raw) => parse_roots(raw).map_err(|e| Error::usage(format!("--roots: {e}")))?,
        None if !opts.uninstall && !harnesses.is_empty() && ui.interactive() => {
            let sep = if cfg!(windows) { ';' } else { ':' };
            let raw = ui.ask_text(&format!("Workspace roots for dispatch and palette, separated by '{sep}' (none: no roots)"), "");
            parse_roots(&raw).map_err(|e| Error::usage(format!("workspace roots: {e}")))?
        }
        None => Vec::new(),
    };

    let mode = opts.binaries.unwrap_or(Mode::Prebuilt);
    let request = binaries::Request {
        mode,
        names: servers.clone(),
        guard: true,
        bin_dir: bin_dir.clone(),
        slate_version: opts
            .slate_version
            .clone()
            .unwrap_or_else(|| "latest".to_string()),
        slate_dir: opts.slate_dir.clone(),
    };
    if !opts.uninstall && mode == Mode::Build && request.slate_dir.is_none() {
        return Err(
            Error::usage("`--binaries build` needs `--slate-dir <slate checkout>`")
                .with_state("nothing was changed"),
        );
    }

    // Each harness's manifest is read, and the servers it recorded that this
    // release no longer ships are planned for retirement, before anything is
    // shown or changed: an unreadable manifest stops the run here.
    // The manifests of the whole run are one owner of a binary: a retired
    // server's binary that only they list goes, and one anything else lists stays.
    let mut targets: Vec<Target> = Vec::new();
    if !opts.uninstall {
        let run_manifests: Vec<PathBuf> = harnesses
            .iter()
            .map(|h| Layout::new(*h, &home_of(*h)).manifest_path(MCP_KIT))
            .collect();
        for h in &harnesses {
            let home = home_of(*h);
            let layout = Layout::new(*h, &home);
            let prior = Manifest::load(&layout.manifest_dir, MCP_KIT, *h)?;
            let others: Vec<PathBuf> = run_manifests
                .iter()
                .filter(|m| **m != layout.manifest_path(MCP_KIT))
                .cloned()
                .collect();
            let retirement =
                retire::Context::for_mcp(*h, &home, &layout, prior.clone(), &servers, &others);
            let plan = retire::plan(env, &retirement);
            targets.push(Target {
                harness: *h,
                home,
                layout,
                manifest: prior.unwrap_or_else(|| Manifest::new(MCP_KIT)),
                retirement,
                plan,
                gone: Vec::new(),
                renames: retire::Plan::default(),
            });
        }
    }

    ui.blank();
    ui.title("Summary");
    if opts.uninstall {
        for h in &harnesses {
            let home = home_of(*h);
            let names = recorded_or(&home, *h, &registered);
            ui.line(&format!(
                "  Unregister {} from {} ({})",
                names.join(", "),
                h.product(),
                home.display()
            ));
        }
    } else {
        if mode != Mode::Skip {
            ui.line(&format!(
                "  Binaries ({}) into {}: {}",
                mode.name(),
                bin_dir.display(),
                request.installed_names(&env.platform()).join(", ")
            ));
        }
        for t in &targets {
            ui.line(&format!(
                "  Register {} with {} ({})",
                registered.join(", "),
                t.harness.product(),
                t.home.display()
            ));
            retire::print_summary(ui, &t.plan);
        }
        if harnesses.is_empty() && mode == Mode::Skip {
            ui.line("  Nothing to do.");
        }
    }
    if opts.dry_run {
        ui.blank();
        ui.line("Dry run: nothing was changed.");
        return Ok(Report::default());
    }
    if !ui.confirm("Apply these changes?") {
        return Err(
            Error::new(crate::error::Kind::Aborted, "cancelled").with_state("nothing was changed")
        );
    }

    let mut report = Report::default();
    ui.blank();
    ui.title("Applying");
    if opts.uninstall {
        for h in &harnesses {
            let home = home_of(*h);
            let layout = Layout::new(*h, &home);
            let manifest = Manifest::load(&layout.manifest_dir, MCP_KIT, *h)?
                .unwrap_or_else(|| Manifest::new(MCP_KIT));
            let names = recorded_servers(&manifest, *h, &registered);
            serve::unserve(env, ui, *h, &home, &names, &manifest, &mut report)?;
            Manifest::delete(&layout.manifest_dir, MCP_KIT, *h)?;
            created::remove_empty(ui, &manifest.created_dirs);
        }
        return Ok(report);
    }

    // Retired servers go first, as in an install, and each manifest is
    // written with the result before the binaries and registrations follow.
    // The servers of every harness are unregistered before any retired
    // binary is removed, so that a harness that still has one registered keeps
    // it for the whole run.
    for t in &mut targets {
        let (now, renames) = t.plan.split_renamed();
        t.plan = now;
        t.renames = renames;
    }
    for t in &mut targets {
        if t.plan.is_empty() {
            continue;
        }
        ui.blank();
        ui.line(t.harness.product());
        let retired = retire::apply_servers(
            env,
            ui,
            &t.retirement,
            &t.plan,
            &mut t.manifest,
            &mut report,
        );
        t.manifest.save(&t.layout.manifest_dir)?;
        t.gone = retired?;
    }
    let needed: Vec<Vec<PathBuf>> = targets
        .iter()
        .map(|t| retire::needed_binaries(&t.plan, &t.gone))
        .collect();
    for (i, t) in targets.iter_mut().enumerate() {
        if t.plan.is_empty() {
            continue;
        }
        let held: Vec<PathBuf> = needed
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .flat_map(|(_, paths)| paths.iter().cloned())
            .collect();
        retire::apply_binaries(
            ui,
            &t.retirement,
            &t.plan,
            &t.gone,
            &held,
            &mut t.manifest,
            &mut report,
        );
        t.manifest.save(&t.layout.manifest_dir)?;
    }

    let mut installed: Vec<PathBuf> = Vec::new();
    if mode != Mode::Skip {
        let fetch: Box<dyn binaries::Fetch> = if mode == Mode::Prebuilt {
            Box::new(HttpFetch::new()?)
        } else {
            Box::new(NoFetch)
        };
        let got = binaries::install(env, ui, &request, fetch.as_ref())?;
        for p in &got.paths {
            ui.ok(&format!("installed {}", p.display()));
        }
        installed.clone_from(&got.paths);
        for n in got.notes {
            report.note(n);
        }
        report.done(
            "binaries",
            got.paths
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", "),
        );
    }
    for t in &mut targets {
        let (h, home, layout) = (t.harness, &t.home, &t.layout);
        let ctx = Ctx {
            harness: h,
            home: home.clone(),
            default_home: env.default_home(h),
            bin_dir: bin_dir.clone(),
            roots: roots.clone(),
            servers: servers.clone(),
            version: env!("CARGO_PKG_VERSION").to_string(),
        };
        let input = serve::Input {
            config_file: layout.config_file.clone(),
            ctx: &ctx,
            subagent: None,
        };
        let watch = created::watch_install(
            layout,
            &created::Targets {
                rules: false,
                skills: false,
                bin_dir: Some(&bin_dir),
                servers: true,
            },
        );
        for p in &installed {
            t.manifest.record_binary(p);
        }
        let manual_before = report.manual.len();
        ui.blank();
        ui.line(h.product());
        let registered = serve::serve(env, ui, &input, &mut t.manifest, &mut report)?;
        let (renames, left) = t.renames.keeping_renames_to(&registered);
        if !renames.is_empty() {
            retire::apply(
                env,
                ui,
                &t.retirement,
                &renames,
                &mut t.manifest,
                &mut report,
            )?;
        }
        for (old, new) in left {
            report.note(format!(
                "{old} stays registered with {} because {new} was not registered in this run; the next run moves it",
                h.product()
            ));
        }
        if report.manual.len() > manual_before {
            report.problems.push(
                Error::command(format!(
                    "the servers could not be registered with {}",
                    h.product()
                ))
                .with_state("the binaries are installed; nothing is registered")
                .with_fix("run the commands listed below, or fix the cause and re-run"),
            );
        } else {
            report.done(h.name(), format!("registered in {}", home.display()));
        }
        watch.record(&mut t.manifest);
        t.manifest.roots = roots.clone();
        t.manifest.version = env!("CARGO_PKG_VERSION").to_string();
        t.manifest.save(&layout.manifest_dir)?;
    }
    Ok(report)
}
