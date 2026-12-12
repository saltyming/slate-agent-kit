RFC-0027: The dispatch server is registered as slate-dispatch
=============================================================

:Status: Accepted
:Implementation: complete — shared/setup, shared/mcp-servers/dispatch, the
  dispatch rule, docs/spec
:Verification: runtime — 2026-12-13; workspace tests (640 passed, 0 failed),
  clippy -D warnings and fmt on rustc 1.100.1 on macOS, validate OK, palette
  check clean; in a scratch HOME the 26.12.1 installer and then this one with
  the real claude, codex and agy CLIs (Kimi Code by the tests only), and claude
  mcp list with dispatch denied; Linux and Windows not run until the three-OS CI,
  no live install
:Areas: installer; dispatch; rules; specs
:Authors: Claude (Opus 5.5)
:Reviewers: none yet
:Implementers: Claude (Opus 5.5)
:Accepted: Hamin Sung (2026-12-12T21:00Z)
:Date: 2026-12-13
:Revised: none
:Depends: RFC-0024 (the retirement of servers an earlier release registered)
:Supersedes: RFC-0022 (in part: the codex override and approvals name the
  dispatch entry ``dispatch``); RFC-0023 (in part: the Antigravity approvals
  name the server ``dispatch``)
:Related: none
:Changes: spec/installer.rst (Server registration; Legacy cleanup);
  spec/dispatch-server.rst (Re-entry)
:Description: Every harness registers the dispatch server as slate-dispatch, because the Claude desktop app keeps the name dispatch for its own feature and never starts a server registered under it; the binary keeps its name and an install retires the old registration.

Summary
-------

The installer registers the dispatch server as ``slate-dispatch`` in Claude
Code, Codex, Kimi Code and Antigravity, and writes its approvals under that
name; the binary, the release assets, the descriptor and the tool names stay
``dispatch``. A codex backend that dispatch starts receives its override under
the same name. An install, configure or ``slate-setup mcp`` run over a home
that registered ``dispatch`` retires that registration and its approvals and
keeps the binary. Claude Code sessions in the desktop app then start the
server, which they never did before.

Problem and context
-------------------

The Claude desktop app starts each Claude Code session with ``--settings``
whose ``deniedMcpServers`` names the servers of its own features, among them
``dispatch``. A user-scope server of that name is left out of the session: it
is neither started nor reported as failed. The kit registers dispatch under the
name of its binary, so dispatch and consultation are missing in every desktop
session, while the same configuration works in the CLI. The denial is the
app's; user settings cannot lift it.

Evidence
--------

- 2026-12-13, a desktop Code session (Claude Code 2.1.345): the session's
  ``claude`` process carried ``--settings`` with ``deniedMcpServers`` listing
  ``dispatch`` with ``computer-use``, ``scheduled-tasks``, ``cowork``,
  ``plugins``, ``skills``, the ``ccd_*`` servers and others; the user-scope
  ``palette`` server, registered the same way, was connected, ``dispatch`` was
  absent from the session's server list, the app's start record counted no
  failed server, and no ``dispatch`` process ran under the session.
- The same ``~/.claude.json`` entry starts in a CLI session.
- ``shared/setup`` at slate revision ``4f92a35``: the registered name is the
  binary name in every harness (``claude mcp add <server>``, ``codex mcp add
  <server>``, the Kimi plugin's ``mcpServers`` keys, ``agy mcp add``), the
  approvals are ``mcp__dispatch__<tool>``, ``[mcp_servers.dispatch.tools.*]``
  and ``mcp(dispatch/<tool>)``, and retirement takes a server's binary to have
  its registered name.

Goals and non-goals
-------------------

Goals: dispatch starts in desktop sessions; one registered name in every
harness; an existing installation moves to it on its next install, configure
or ``mcp`` run without losing the binary.

Non-goals: renaming the binary, the release assets, the tools, the prefs files
or the product; renaming palette, which the app does not deny today.

Requirements and invariants
---------------------------

1. Every harness MUST register the dispatch server as ``slate-dispatch``, and
   every approval the installer writes for its tools MUST use that name.
2. The binary MUST stay ``dispatch``; the descriptor's ``servers``, the
   binaries step and the release assets MUST keep naming it ``dispatch``.
3. The manifest's registrations MUST record the registered name, so that
   uninstall removes what was registered.
4. A run over a home whose manifest records ``dispatch`` and that registers
   ``slate-dispatch`` MUST unregister ``dispatch`` and restore its recorded
   keys after ``slate-dispatch`` is registered, and MUST NOT remove the
   ``dispatch`` binary or drop it from the manifest, in ``install``,
   ``configure`` and ``mcp``. A run that registers no server
   (``install --binaries skip``) or fails before registering MUST leave the
   ``dispatch`` registration and its keys in place.
5. The codex override that dispatch passes to a codex execution backend MUST
   name the entry ``slate-dispatch``.
6. The registered name of a known server MUST NOT be on the desktop app's
   ``deniedMcpServers`` list as last observed.

Design
------

**Names.** ``harness::registered_name`` maps a binary name to its registered
name (``dispatch`` to ``slate-dispatch``, any other to itself) and
``harness::binary_name`` maps back, falling back to the name itself, which is
how every server retired before this release was registered. ``Ctx::servers``,
the descriptor, retirement's ``keep`` and the binaries go by binary name; the
harness modules, ``Outcome``, the manifest's registrations, the codex
``Opts::servers`` and the configuration keys go by registered name.

**Registration.** ``claude``, ``codex`` and ``agy`` add and remove the
registered name; the Kimi plugin keys each server by it and its ``SKILL.md``
names the prefixes with it; the approvals are
``mcp__slate-dispatch__<tool>``, ``[mcp_servers.slate-dispatch.tools.<tool>]``
and ``mcp(slate-dispatch/<tool>)``.

**Retirement.** The names a run retires are the recorded registrations and
plugin entries not among the registered names it keeps, and the recorded
binaries not among the binaries it keeps. For each retired name the binary is
its ``binary_name``; when that binary is kept, the retired server has no binary
plan and carries ``renamed_to``, and the summary prints ``unregister dispatch
(registered as slate-dispatch from now on)``. The summary heading becomes
"Servers the new release no longer registers". A recorded binary whose binary
name a retired name already maps to adds no second entry, and two retired names
of one binary plan it once and keep it while either is still registered.

**Order.** ``Plan::split_renamed`` separates the renamed registrations from the
servers that are gone. Install and ``mcp`` retire the gone ones before the
binaries step, as before, and the renamed ones after ``serve``, keeping only
those whose new name ``serve`` registered (``Plan::keeping_renames_to``); one
left over is reported and stays for the next run. The install plan drops the
renamed registrations whose new name the run does not register, so the
summary of ``install --binaries skip`` shows none.

**dispatch.** ``backend::REGISTERED_NAME`` is ``slate-dispatch`` and names the
``Isolation::ServerEnv`` entry of a codex execution backend.

**Rule.** The dispatch rule says the server is registered as
``slate-dispatch``; the tool names it cites do not change.

Impact and compatibility
------------------------

Tool names change in every harness from the ``dispatch`` server to the
``slate-dispatch`` one (``mcp__slate-dispatch__dispatch_consult`` in Claude
Code). Approvals the installer wrote move with the registration; a user's own
references to the old names (hooks, permission entries, rules of their own) do
not and keep pointing at a server that no longer exists. The descriptor and
the manifest format are unchanged, so the contract number stays 1. A codex
configuration still registering ``dispatch`` with a new dispatch binary gets a
second, complete entry from the override; the old entry's tools stay
unapproved under ``-a never``.

Implementation and transition
-----------------------------

One slate release, 26.12.2, carries the installer, the server and the
rendered rule together; the kits move with it. The next install, configure or
``mcp`` run after upgrading performs the migration; until then the old
registration keeps working in the CLI and stays denied in the desktop app.

Verification strategy
---------------------

- Unit tests: ``registered_name`` and ``binary_name`` round-trip for the known
  servers, and no registered name is on the denied list observed on
  2026-12-13; the retirement plan for a manifest recording ``dispatch``
  retires the registration and its ``mcp__dispatch__`` entry and plans no
  binary.
- ``tests/dispatch_registered_name.rs``: in all four harnesses an install
  over a home rewritten to the old name unregisters ``dispatch``, registers
  ``slate-dispatch``, leaves no old approval, never plans or performs the
  binary's removal, and a later run retires nothing; ``configure`` does the
  same and leaves the binary's bytes unchanged; ``mcp`` with ``--binaries
  skip`` does the same for Claude Code, Codex and Antigravity; uninstall
  afterwards removes ``slate-dispatch`` and the binary; ``install --binaries
  skip`` and an install whose download fails its checksum leave ``dispatch``
  registered in all four harnesses. Removing the kept-binary check, retiring
  the renamed registration before the binaries step, or planning it when
  nothing is registered each makes a test fail.
- Unit tests for ``split_renamed``, ``keeping_renames_to`` and a binary
  retired under two names.
- An independent review of the diff before the release (a Claude Opus
  subagent), whose two reproduced defects (a skip install and a failed
  download each left dispatch unregistered) and two rule passages on the old
  name were fixed before the tag.
- The existing flow tests, updated to the registered name.
- A scratch ``HOME`` with the real ``claude``, ``codex`` and ``agy`` CLIs: an
  install with the 26.12.1 installer and payloads, then with this release's,
  leaves ``slate-dispatch`` and ``palette`` registered and approved, no
  ``dispatch`` entry and the binary in place, and a second install retires
  nothing; ``codex mcp get slate-dispatch`` accepts the backend's ``-c``
  overrides under the new name; with ``deniedMcpServers`` naming ``dispatch``,
  ``claude mcp list`` connects ``slate-dispatch`` and ``claude mcp add
  dispatch`` is refused as blocked by policy.

Alternatives and costs
----------------------

- Renaming in Claude Code only: the conflict is the desktop app's, and the
  other harnesses would keep ``dispatch``; it costs a per-harness name and two
  names for one server in the rules and the documentation.
- Renaming the binary too: changes the release assets, the checksums, the
  guard's pairing and every entry point for no gain in the harnesses.
- Leaving the name: dispatch stays unavailable in every desktop session.

Open questions
--------------

None.

References
----------

- RFC-0022: dispatch absorbs consultation; the codex override.
- RFC-0023: the Antigravity approvals.
- RFC-0024: retirement of servers an earlier release registered.
- ``spec/installer.rst`` (Server registration, Legacy cleanup);
  ``spec/dispatch-server.rst`` (Re-entry).
