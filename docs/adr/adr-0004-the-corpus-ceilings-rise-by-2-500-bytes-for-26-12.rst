ADR-0004: The corpus ceilings rise by 2,500 bytes for the 26.12 release
=======================================================================

:Status: Accepted
:Implementation: complete — the ceilings in tooling/validate.sh
:Verification: static — 2026-12-12; sh tooling/validate.sh passes with the new
  ceilings and the four renders, no runtime check
:Within: RFC-0018 (the standing-corpus ceiling as a release decision)
:Authors: Claude (Opus 5.5)
:Reviewers: none yet
:Implementers: Claude (Opus 5.5)
:Accepted: Hamin Sung (2026-12-12T08:45Z)
:Date: 2026-12-12
:Revised: none
:Depends: RFC-0018 (the constitution's article structure and the
  standing-corpus ceiling as a release decision)
:Supersedes: ADR-0001 (in part: the ceilings' values)
:Related: none
:Changes: none
:Description: Each kit's standing-corpus ceiling in validate.sh rises by 2,500
  bytes for the release that ships palette from its own repository, so the next
  rule text fits without another raise.

Context
-------

``validate.sh`` fails a render whose standing corpus, the manual and the rule
files a harness loads into every session, exceeds a ceiling per kit; raising a
ceiling is a release decision recorded in an ADR, since per-rule compliance
degrades as the corpus grows. RFC-0026 added to the palette rule what keeps
staging the whole contract and named the graph's read tools, and the renders
fit the ceilings only after that text was folded into the rule's existing
sentences. The release that ships palette from its own repository is the
release in which the ceilings are set, and the user decided to set them now.

Evidence
--------

- ``sh tooling/validate.sh`` at slate ``bbf257a`` with the kits rendered from
  it, 2026-12-12: claude 33,306 B (ceiling 34,000), codex 33,953 B (34,000),
  kimi 32,891 B (33,000), agy 33,374 B (34,000); codex is 47 bytes and kimi 109
  bytes under.
- ADR-0001 raised the ceilings by 2,500 bytes on 2026-10-13, to claude 34,000,
  codex 34,000 and kimi 33,000 bytes; RFC-0023 set agy's at 34,000.
- The user's decision of 2026-12-12: set the ceilings in this release by an
  ADR.

Decision
--------

The ceilings in ``tooling/validate.sh`` become claude 36,500, codex 36,500,
kimi 35,500 and agy 36,500 bytes. The check stays hard and its message
unchanged. A rule that grows the corpus still has to earn its bytes, and a
later rise needs another ADR.

Consequences
------------

- Each kit has about 2,500 to 3,200 bytes for the next phase's rule text.
- Every session of every kit may load up to 2,500 bytes more than the old
  ceiling allowed, once rule text fills them; the corpus itself does not grow
  by this decision.

Alternatives
------------

- Keeping the ceilings: the next rule text, of any length on codex, needs a
  raise or a cut of existing rules first.
- A smaller rise: leaves the next phase as close to the ceiling as this one.
- Soft ceilings that warn: the growth would land unnoticed, which ADR-0001 kept
  the hard check to prevent.

Verification
------------

``sh tooling/validate.sh`` passes with the kits rendered from the change and
reports the new ceilings when a render exceeds one.

References
----------

- ADR-0001: the ceilings this record raises.
- RFC-0018: the ceiling as a release decision.
- ``tooling/validate.sh``: the standing-corpus byte budgets.
