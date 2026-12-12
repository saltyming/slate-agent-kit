slate-agent-kit design
======================

:Status: Maintained
:Date: 2026-09-29

Purpose and scope
-----------------

slate-agent-kit is the single source of the agent kits for Claude Code, Codex,
Kimi Code and the Antigravity CLI: their rules, skills, document templates and
prefs templates; the shared MCP servers (dispatch, palette); and the installer.
Each harness kit is a git submodule under ``kits/`` whose installable content
is rendered from this repository. The kits do not vendor slate;
synchronization is driven from here.

Architecture
------------

Sources
~~~~~~~

``shared/rules/constitution.md``
  The constitution: the preamble and the articles, in six parts. It is the
  manual a kit installs as its primary file.

``shared/rules/implementing/``
  The implementing rules: execution, delegation, model choice and git, which
  hold only what the articles do not imply, and under ``mcp/`` when to
  consult and when to dispatch. The model-choice file, ``models.md``, carries
  the choice rules common to the harnesses and takes its table of the harness
  vendor's own models from the ``models-table`` insert.

``shared/workflows/palette/``
  The palette rule and the palette skills.

``shared/palette/``
  The palette repository (github.com/saltyming/palette) as a submodule: the
  palette library and server, which slate builds as the binary ``palette``
  through its own ``Cargo.toml``, the document templates, which are also the
  schema the server checks against, and the server's contract. Its pin moves
  with the slate change that needs a newer palette.

``shared/workflows/memory/``
  The memory-triage skill.

``shared/prefs/``
  The templates of the user-owned prefs files.

``adapters/<harness>/``
  ``tokens.sed`` (render-time values, including the kit version),
  ``inserts/*.md`` (harness-specific text for each insert marker, including
  ``models-table.md``, the models of that harness's vendor) and ``surface.md``,
  the harness's surface rule: how it loads the rules, the harness defaults the
  user's preferences settle, and how it reaches the servers. The constitution
  carries no insert, so it renders to the same text in every kit apart from
  file names. The four adapters are ``claude``, ``codex``, ``kimi`` and
  ``agy`` (the Antigravity CLI).

``shared/crates/``
  The Rust libraries the servers share: agent-exec (one headless backend
  process invocation, from binary lookup to a run record with normalized
  token usage; codex and claude take the prompt verbatim on stdin and are
  judged by their exit status, agy takes it as a stream-json event and is
  judged by the ``result`` event its output stream carries) and harness-log
  (session location and usage parsing for each backend's own output).

``shared/mcp-servers/``
  The Rust MCP servers: dispatch (consultation on codex and claude; external
  execution on codex, claude, opencode and agy; every run asynchronous with a
  ``wait`` subcommand). dispatch runs codex, claude and agy through agent-exec
  with parameters that
  differ by kind and backend; its opencode runner is its own and reports
  through agent-exec's event types.

``shared/setup/``
  The Rust installer, ``slate-setup``: one module per harness, each giving the
  layout (manual, rules, skills, state and native-configuration paths) the
  shared steps consult.

``tooling/``
  ``render-kit.sh`` (renders a kit), ``validate.sh`` (checks sources and
  renders), ``install-mcp.sh`` (builds the servers and registers them through
  the installer), ``slate-version`` (the slate release a kit's binaries come
  from), and ``kit-scripts/`` (the entry-point and maintainer templates).

Render
~~~~~~

``tooling/render-kit.sh <harness>`` expands each insert marker from the
harness's inserts, substitutes the tokens, and writes the kit's ``dist/``: the
manual, the rule files in load order, the skills with the palette templates
from ``shared/palette/templates/``,
the prefs templates, and the ``kit.toml`` descriptor. For the Antigravity kit
it also prepends to every rule and prefs file the YAML frontmatter block
Antigravity's rules folder requires (``trigger: always_on``, a quoted
``description``), in front of the kit signature; the sources carry no such
block, so the other renders are unchanged. It also renders the kit's
``install.sh``, ``install.ps1``, ``Makefile`` and the maintainer ``AGENTS.md``
at the kit root, and removes paths of the earlier layout. A missing insert file
is a hard error.

Install
~~~~~~~

A kit's entry point obtains ``slate-setup`` (prebuilt for the platform from the
slate release the descriptor names, or built from a slate checkout) and runs it
on the kit's ``dist/``. ``slate-setup`` asks its questions, shows a summary, and
then installs the files, the binaries and the server registrations, writes the
prefs and the harness's native configuration, and records everything in a
manifest. Each harness has a layout the installer consults for its manual,
rules, skills, state and native-configuration paths. Claude Code and
Antigravity load their rules folder file by file (Antigravity only files that
open with the frontmatter block the render supplies); Codex and Kimi load one
``AGENTS.md``, which the installer writes as the manual followed by the rule
files and the user's custom rules. Antigravity's home is ``~/.gemini`` and has
no override, so the installer accepts no other ``--home`` for it.

Ownership and state
-------------------

- Rendered files (each kit's ``dist/`` and entry points) are never edited by
  hand; their sources are in this repository.
- A kit repository owns only its ``README.md``, ``CHANGELOG.md`` and
  ``LICENSE.md``.
- In a harness home, files whose first line carries the ``-custom:`` signature
  (prefs, custom rules) belong to the user; install and uninstall keep them
  unless the user chooses otherwise.
- A project's ``_palette/`` holds the user's internal palette documents; the
  palette server writes only there and at the project paths its layout names.

Execution and concurrency
-------------------------

- Each harness session starts its own stdio MCP server processes.
- Every dispatch run, a consultation or an execution, returns an id at once;
  the harness waits on it by running ``dispatch wait`` with its own
  background means, so no tool call blocks for a backend's run.
- dispatch allows one active execution per working directory unless told
  otherwise; a consultation takes no slot.
- The palette server serializes writes to one project with a lock and applies
  each write to every affected file or to none.
- The installer replaces a binary by renaming a new file over it, so a server
  that is running keeps its old file.

Failure and recovery
--------------------

- Render stops on a missing insert or an unreadable source instead of writing a
  truncated file.
- ``validate.sh`` checks required sources, render completeness, insert
  integrity, harness leaks, retired terms, article identifiers, standing-corpus
  byte budgets, the entry points and descriptors, and this repository's own
  palette documents.
- Uninstall reverses what the manifest records and restores each configuration
  value only while it is still the one the installer wrote.

Interfaces and dependencies
---------------------------

- The installer's contract is ``spec/installer.rst`` and ``spec/prefs.rst``; the
  dispatch server's is ``spec/dispatch-server.rst``; the palette server's is the
  palette repository's ``docs/spec/palette-server.rst`` at the pinned revision,
  to which ``spec/palette-server.rst`` points; the backend execution layer's is
  ``spec/agent-exec.rst``; what each harness supports is
  `spec/support-matrix.rst <../spec/support-matrix.rst>`_.
- The Rust crates use ``rmcp`` for MCP over stdio and cross-build for every
  Linux target with cargo-zigbuild; the shared crates carry no C dependency,
  while dispatch alone carries the bundled SQLite and the TLS stack of its
  opencode client.

References
----------

- `glossary.rst <../glossary.rst>`_
- ``CLAUDE.md`` and ``AGENTS.md`` at the repository root (working on this
  repository, the release train)
