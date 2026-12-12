RFC-0026: The palette rule and skills keep staging the whole contract
=====================================================================

:Status: Accepted
:Implementation: complete — the palette rule, the palette skills, the design
  template's guidance (palette 11b4abf)
:Verification: static — 2026-12-12; the four kit renders and validate.sh on
  macOS within the standing-corpus budgets, the rule and skills read against
  requirements 1 to 7, no agent run yet
:Areas: palette; rules; skills
:Authors: Claude (Opus 5.5)
:Reviewers: none yet
:Implementers: Claude (Opus 5.5)
:Accepted: Hamin Sung (2026-12-12T08:00Z)
:Date: 2026-12-12
:Revised: none
:Depends: RFC-0025 (direct use of the palette the kits ship from the submodule, whose tools and rules the skills name)
:Supersedes: none
:Related: none
:Changes: none
:Description: The palette rule and skills teach an agent to take staging as the contract, find what bears on a question with the graph before deciding, write a changeset with every acceptance and check it against all of staging, never mark text unimplemented, answer the edit check, and leave consent to run a project's code to the user.

Summary
-------

Staging, the maintained documents with every accepted changeset applied, is the
whole contract the source is to reach; the maintained documents say only what
is implemented. The palette rule and skills do not say so, and an agent
following them wrote changesets that left staging contradicting itself, marked
unimplemented text in maintained documents, and judged a design by the code.
The rule now names staging as the contract and the source as evidence of what
is implemented; ``palette-record`` writes a changeset with each acceptance,
reads each target as staged before replacing it, searches all of staging for
what the record contradicts, writes no unimplemented marker and answers P021;
``palette-resume`` reports the staging rules' findings and modules not run; the
helper skills keep unimplemented decisions out of maintained documents; and the
rule leaves ``palette allow`` to the user. The design template drops its
instruction to mark unimplemented structure.

Problem and context
-------------------

The palette rule says a maintained document states only what the source
implements, and ``palette-record`` says a changeset holds the edits the source
does not implement yet. Neither says that staging is the reference for what the
contract is, that a record's edits must fit every staged section it bears on
and not only those its ``Changes`` names, or that a replace edit must keep what
its target says now. The design template tells an author to mark accepted but
unimplemented structure in the maintained document, the opposite of the
changeset model. Nothing tells an agent to search the documents before it
decides, and the skills name no tool for it.

palette's latest revision checks most of this (P018 to P021), finds what bears
on a section (``palette_search``, ``palette_related``, ``palette_read``), and
runs a project's own modules under the user's consent. A rule that does not
teach the habit leaves the agent to learn it from refused writes.

Evidence
--------

- SaltyOS (saltyming.dev:saltyarn/saltyos/saltyos, revision ``196242fb03``),
  checked with palette ``9a9b637`` on 2026-12-12: 560 lines of changeset text
  and 392 lines of maintained documents say "not yet implemented" (P018); 37
  accepted records with unimplemented parts have no changeset (P019); two
  withdrawn records keep changesets (P020); 293 replace edits drop sentences of
  their targets (P021), one of them reverting a section added after the edit
  was written.
- On 2026-12-12 an agent in that project wrote six changesets that changed only
  the sections each record's ``Changes`` named, leaving
  ``docs/staging/design/fluxd.rst`` (Personality daemons) contradicting the
  edited Daemon replacement, marked its own edit text "Accepted and not yet
  implemented", and framed its investigation by the current code; the user
  corrected each.
- ``shared/workflows/palette/rules.md`` and ``skills/palette-record/SKILL.md``
  at slate revision ``bcb3d5c``: no mention of staging as the reference, of
  searching the documents, of markers or of edit checks. palette
  ``templates/design.rst`` line 16: "Mark accepted but not yet implemented
  structure as such".

Goals and non-goals
-------------------

Goals: the habit that keeps staging whole, taught where an agent reads it; the
new read tools named where a decision is made; consent left to the user.

Non-goals: new palette rules or tools; enforcing the habit beyond what the lint
already checks; changing the work families.

Requirements and invariants
---------------------------

1. The rule MUST say that staging is the contract and the maintained documents
   and the source are evidence of what is implemented, and that a question
   about the design is answered from staging.
2. The rule MUST name ``palette_search``, ``palette_related`` and
   ``palette_read`` among the pre-approved read tools and say to use them to
   find what bears on a decision before making or proposing it.
3. ``palette-record`` MUST say: write the changeset when the record is
   accepted, for every document its ``Changes`` names that a changeset may
   edit; read each target as staged before replacing it and keep every sentence
   that still holds; search all of staging for sections the record contradicts
   and edit them in the same changeset, adding them to ``Changes`` before
   acceptance; write no unimplemented marker; answer a P021 finding by
   rewriting the edit from the target as it stands; promote when the
   implementation lands.
4. ``palette-resume`` MUST report P018 to P021 findings as drift and a module
   not run (P024) with its reason.
5. The helper skills that write design and specification documents MUST put an
   accepted, unimplemented decision in its record's changeset, never in the
   maintained document.
6. The rule MUST leave ``palette allow`` and ``palette revoke`` to the user: an
   agent reports a module not run and never runs them.
7. A summary MUST be written only from the section's text as read, and a stale
   one (P026) rewritten from the text.

Design
------

**Rule** (``shared/workflows/palette/rules.md``). A bullet on the contract:
staging is the maintained documents with every accepted changeset applied and
is the whole contract; the maintained documents state what is implemented; the
source is evidence of what is implemented, not of what is decided; a design
question is answered from staging (``palette_read`` with ``as: staged``, or the
staging folder). The read-tools sentence lists ``palette_search``,
``palette_related`` and ``palette_read`` and says to find what bears on a
decision with them first: the record, its changed sections, the edits that
target them, the terms they use. A bullet on project rules: the checks document
is the project's; its modules run only under the user's consent, which the
agent never grants or withdraws; a module not run (P024) is reported with its
reason. Summaries: written through ``palette_summarize`` from the section as
read; a stale one is rewritten, not left.

**palette-record.** The changeset section gains the steps of acceptance: before
a record is accepted, its changeset holds an edit for every unimplemented part
of every document its ``Changes`` names that a changeset may edit (P019); each
target is read as staged before the edit is written, and a ``Replace:`` keeps
every sentence that still holds and restates the subsections that stay; the
record's terms are searched across staging and every staged section it
contradicts is edited too, and named in ``Changes``; no edit says the text is
unimplemented (P018), since staging already shows it; ``palette_lint`` runs
before acceptance and its P018 to P021 findings in the record's changeset are
resolved; a P021 finding on an accepted edit is answered by reading the target
as it stands and rewriting the edit, which records its base anew; promotion
follows the implementation, and a refused promotion is answered the same way.

**palette-resume.** The read step adds ``palette_search`` for the user's
question when one is given; the drift list names P018 to P021 findings and
modules not run.

**palette-state.** Two staged sections that disagree are a discrepancy.

**Helper skills** (``palette-spec``, ``palette-rules``, ``palette-ux``,
``palette-ui``). Their placement paragraph says that a decision accepted but
not implemented goes into its record's changeset, and the maintained document
they write states what is implemented.

**Template.** palette's ``templates/design.rst`` replaces "Mark accepted but
not yet implemented structure as such" with "State the structure the source
implements; an accepted change it does not implement yet is in its record's
changeset", in the palette repository, and the submodule pin moves with it.

Impact and compatibility
------------------------

The kits' rule and skill text changes; no tool, input or contract number does.
An agent following the new text writes changesets the lint accepts, and stops
at the user for consent where palette would refuse anyway.

Implementation and transition
-----------------------------

Lands after RFC-0025, so the kits render the palette whose tools the text
names; the rule and skills change in one slate commit with the pin of the
palette commit that changes the template.

Verification strategy
---------------------

``render-kit.sh`` for each kit and ``validate.sh``, which checks the rendered
rule and skills; ``palette check`` on slate's documents; a reading of each
rendered skill against requirements 1 to 7.

Alternatives and costs
----------------------

- Relying on the lint alone: an agent learns from refused writes after it has
  written the wrong text, and P021 cannot tell an intended rewrite from a
  reversion.
- A new skill for staging: the habit belongs where records and changesets are
  written, and a separate skill would not be loaded at that moment.

Open questions
--------------

None.

References
----------

- RFC-0025: the palette the kits ship.
- palette revision ``9a9b637``: ``docs/spec/palette-server.rst`` (Graph and
  summaries, Staging rules, Project rules), ``templates/design.rst``.
