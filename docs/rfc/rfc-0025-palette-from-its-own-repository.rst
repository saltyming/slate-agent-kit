RFC-0025: slate builds palette from its own repository
======================================================

:Status: Accepted
:Implementation: complete — the submodule, the builds, the render and validate
  scripts, the installer's source build, the documents
:Verification: build — 2026-12-12; workspace tests (630 passed), clippy and
  fmt, the four kit renders and validate.sh on macOS with the submodule at
  palette 11b4abf, the three-OS CI and the release workflow have not run
:Areas: palette; build; release; installer; render
:Authors: Claude (Opus 5.5)
:Reviewers: none yet
:Implementers: Claude (Opus 5.5)
:Accepted: Hamin Sung (2026-12-12T08:00Z)
:Date: 2026-12-12
:Revised: none
:Depends: none
:Supersedes: RFC-0004 (in part: the server's source in shared/mcp-servers/palette and its templates in shared/workflows/palette/templates)
:Related: none
:Changes: spec/palette-server.rst (Scope and authority; Definitions and model; Project; Families and locations; Templates as schema; Records and relations; Changesets and staging; Contract; Lint rules; Read tools; Write tools; Command line; Errors and edge cases; Ownership and ordering; Compatibility; Conformance; References); spec/installer.rst (Binaries; Conformance); design/architecture.rst (Sources; Render; Interfaces and dependencies); AGENTS.md (where the palette server and templates live); README.md (the palette sources and the release)
:Description: slate takes palette from its own repository as the submodule shared/palette, builds the palette binary from it in CI, the release and the installer, renders the kits' templates from it, and keeps no copy of the palette crate, its templates or its specification.

Summary
-------

palette moved to its own repository (github.com/saltyming/palette), where it is
now a library and an MCP server with a document graph, project rules and
modules, and license headers. slate still builds the copy it kept in
``shared/mcp-servers/palette`` and renders the templates it kept in
``shared/workflows/palette/templates/``, so every kit ships the old server.
slate takes the repository as the submodule ``shared/palette``, pinned like the
kits, and builds and renders from it: CI, the release workflow,
``render-kit.sh``, ``validate.sh`` and the installer's source build. The copies
are removed. slate's ``spec/palette-server.rst`` keeps its sections, which
slate's records name, and each points to the same section of the palette
repository's specification. The palette rule and skills stay in
``shared/workflows/palette/``, since they are slate's.

Problem and context
-------------------

Two copies of palette now exist and diverge. The palette repository holds the
crates, the templates and the specification, and gained, under its own records,
a library crate, a graph with search and summaries, project rules and
executable modules, edit bases with edit checks, and license headers. slate
builds none of it: its workspace builds ``shared/mcp-servers/palette``, its
release packages that binary, its kits render
``shared/workflows/palette/templates/``, and its installer's
``--binaries build`` runs ``cargo build -p palette`` in a slate checkout. A fix
made in one copy is missing from the other, and the agents the kits install run
the older server.

The palette repository is its own Cargo workspace. A package inside it belongs
to that workspace, so slate's workspace cannot list it as a member; the binary
is built through the repository's own manifest.

Evidence
--------

- palette (github.com/saltyming/palette, revision ``9a9b637``), 2026-12-12: the
  workspace ``Cargo.toml`` lists ``crates/palette`` (the library) and
  ``crates/palette-server`` (the server, whose binary is ``palette``);
  ``templates/`` holds sixteen templates, ``checks.rst`` among them;
  ``docs/spec/palette-server.rst`` is the contract. CI passed on Linux, macOS
  and Windows for that revision.
- slate (revision ``bcb3d5c``): ``Cargo.toml`` lists
  ``shared/mcp-servers/palette``; ``.github/workflows/release.yml`` builds
  ``-p dispatch -p palette -p slate-setup`` and packages
  ``target/<target>/release/palette``; ``.github/workflows/ci.yml`` builds the
  workspace and, for ``validate.sh``, ``cargo build --release -p palette``;
  ``tooling/render-kit.sh`` renders
  ``shared/workflows/palette/templates/*.rst`` into each kit's
  ``palette-init/templates/``; ``tooling/validate.sh`` requires
  ``shared/mcp-servers/palette/Cargo.toml`` and
  ``shared/workflows/palette/templates/house-style.rst``;
  ``shared/setup/src/binaries.rs`` (``run_build``) runs
  ``cargo build --release -p dispatch -p palette`` in ``--slate-dir`` and reads
  the binaries from its ``target/release``.
- RFC-0004 places the server in ``shared/mcp-servers/palette`` and has it embed
  ``shared/workflows/palette/templates/``.
- ``palette check`` of the palette revision above on slate's documents: no
  error and no warning, 2026-12-12.

Goals and non-goals
-------------------

Goals: one source of palette, the submodule; every build of the binary, every
rendered template and the contract read from it; slate's records and the
sections they name kept.

Non-goals: changing palette itself; changing the palette rule or skills (a
later record); the release of a new version, which follows the last change of
the phase; moving either repository.

Requirements and invariants
---------------------------

1. slate MUST take palette only from the submodule ``shared/palette``, pinned
   to a commit of the palette repository's ``main``, and MUST keep no copy of
   its crates, its templates or its specification.
2. Every build of the ``palette`` binary that slate makes, in CI, in the
   release workflow and in the installer's ``--binaries build``, MUST build the
   ``palette-server`` package through ``shared/palette/Cargo.toml`` into
   slate's target folder, so packaging, ``validate.sh`` and the installer read
   it where they read it now.
3. ``render-kit.sh`` MUST render every template under
   ``shared/palette/templates/``, and ``validate.sh`` MUST check the rendered
   kits against them.
4. Every checkout that builds or renders, in CI and in the release, MUST fetch
   the submodule; the installer's source build MUST refuse, saying how to fetch
   it, a checkout without it.
5. Every section of ``spec/palette-server.rst`` that slate's records name MUST
   remain, so their ``Changes`` entries keep resolving.
6. A release of slate MUST carry the palette pinned in that commit, and the
   palette repository's commit MUST carry the same ``YY.MM.N`` tag.

Design
------

**Submodule.** ``shared/palette`` is a submodule of
``https://github.com/saltyming/palette.git``, as the kits are of theirs. Its
pin moves in the slate commit that needs the newer palette, as kit pins move
with the change that produced them. The palette rule and skills stay in
``shared/workflows/palette/``; ``shared/workflows/palette/templates/`` and
``shared/mcp-servers/palette`` are removed, and ``Cargo.toml`` and
``Cargo.lock`` drop the crate.

**Builds.** The binary is built with
``cargo build --release --manifest-path shared/palette/Cargo.toml --target-dir target -p palette-server``,
with ``--target <triple>`` in the release, and ``cargo zigbuild`` in the
release's Linux jobs as now. CI builds it on Linux, macOS and Windows in the
job that builds slate's workspace, and again in the ``validate.sh`` job;
palette's own tests run in the palette repository's CI. The jobs that build or
render check out with ``submodules: recursive``, and the path filter that
decides whether the Rust jobs run counts the ``shared/palette`` pin. The
packaging steps are unchanged, since the binary lands where they read it.

**Render and validate.** ``render-kit.sh`` renders
``shared/palette/templates/*.rst``; a kit's ``palette-init/templates/`` thereby
gains ``checks.rst``. ``validate.sh`` requires ``shared/palette/Cargo.toml``
and ``shared/palette/templates/house-style.rst`` in place of the removed paths,
and its palette check finds the binary in ``target/release`` as now.

**Installer.** ``--binaries build`` builds ``dispatch`` from slate's workspace
as now and ``palette`` through the submodule's manifest with ``--target-dir``
set to the folder it reads (``CARGO_TARGET_DIR``, else ``<slate-dir>/target``).
A ``--slate-dir`` without ``shared/palette/Cargo.toml`` fails before building,
saying to run ``git submodule update --init shared/palette``.

**Documents.** ``spec/palette-server.rst`` keeps every section;
``Scope and authority`` says the contract is the palette repository's
``docs/spec/palette-server.rst`` at the revision ``shared/palette`` pins, and
every other section says it is that specification's section of the same name.
``design/architecture.rst`` (Sources, Render, Interfaces and dependencies),
``spec/installer.rst`` (Binaries, Conformance), ``AGENTS.md`` and ``README.md``
name the submodule. slate's palette records stay as the history of the
decisions made here.

**Release.** A slate tag ``vYY.MM.N`` builds the palette of its pin; the pinned
palette commit gets the same tag in the palette repository, and its crates
carry that version.

Impact and compatibility
------------------------

The kits' contract number does not change: the server keeps every tool and
input and gains tools and one optional input, and a kit gains one template. A
slate checkout needs ``git submodule update --init`` (or a recursive clone) to
build or render; the installer's prebuilt path is unchanged. A palette fix
reaches the kits only through a pin bump in slate.

Implementation and transition
-----------------------------

One slate change adds the submodule, removes the copies and switches every
build, script and document; CI on the change proves the builds on three
operating systems before it lands.

Verification strategy
---------------------

On the change: CI's Rust job on Linux, macOS and Windows and its
``validate.sh`` job; ``render-kit.sh`` for each kit with ``checks.rst`` in the
rendered templates; ``cargo test -p slate-setup``, with a case for the source
build's command line and for the refusal without the submodule;
``palette check`` on slate's documents with the submodule's binary; an install
with ``--binaries build`` from the checkout. The release workflow runs on the
release tag.

Alternatives and costs
----------------------

- Keeping the copy in slate and porting palette's changes into it: two sources
  that diverge again with the next change.
- A Cargo git dependency on the palette repository: it would build the library,
  not the binary, and slate's builds would fetch from the network.
- Downloading palette's own release binaries in the installer: two release
  pipelines and two sets of checksums for one install, and a kit could pin a
  palette the release never built.
- Deleting ``spec/palette-server.rst``: the ``Changes`` entries of slate's
  palette records would no longer resolve (P006).

Open questions
--------------

None.

References
----------

- RFC-0004: the palette server's placement this record replaces.
- palette revision ``9a9b637``: ``Cargo.toml``, ``templates/``,
  ``docs/spec/palette-server.rst``.
