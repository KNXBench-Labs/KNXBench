# ADR 0193: Beta exit catalogue accepted again; Q2-Q5 recorded as dated amendments

Date: 2026-11-29
Status: Accepted
Session: Owner decisions round 1 (grilling round, documentation package)

## Context

[ADR-0178](0178-rel01-catalogue-defines-the-beta-exit.md) already records the
acceptance of the 19-criterion REL-01 catalogue (B-01 to B-19) on 20 November
2026, and [OWN-01](../open-work/OWN-01-owner-decisions.md) records the five REL-01
sub-decisions of that date. On 29 November 2026 the owner answered a ten-question
grilling round with the collective answer "alles Empfehlung" (accept every
recommendation). Questions Q1 to Q5 concern the same catalogue and restate or
sharpen those decisions. This ADR records the 29 November answers so the
catalogue and its amendments have one dated, citable source; it does not claim
that any behaviour described below is newly implemented.

REL-01 and the Beta stage stay **paused** until the owner explicitly releases them.
Recording these decisions is not a Beta start.

## Decision

1. **Q1 (B-01): the 19-criterion catalogue is accepted.**
   [REL-01](../open-work/REL-01-beta-exit-criteria.md) stays the living
   checklist. Criteria change only through the amendments below (Q2 to Q5) or a
   later recorded owner decision.
2. **Q2 (B-11), amendment:** the ETS 5.7 evidence (three public samples) suffices
   for Beta. The supported ETS versions are listed in the release notes
   (accepted rule; the release-notes entry is not yet written).
3. **Q3 (B-06), amendment:** System-2 programming ships as experimental. No
   further root-cause hunt is commissioned. The existing UI wording and consent
   text are the current behaviour; this ADR changes none of it.
4. **Q4 (B-05/B-08), amendment:** declared families may be simulator-only. Each
   family is visibly labelled with its evidence class. Anything outside the
   declared list stays rejected with a reason. The per-family list itself is not
   yet written.
5. **Q5 (B-18), amendment:** the Docker prerelease channel is `next`. `latest`
   follows only the newest verified Stable release, from the first Stable on;
   during Beta the existing Alpha rule applies. This is the accepted policy; no
   tag or workflow change is made by this ADR.

Related decisions of the same round (recorded in OWN-01, not part of the
catalogue): Q6 Docker signing design accepted, implementation only at Stable
preparation; Q7 website/Evolution Story privacy review copy as its own package
(Should, no Beta blocker); Q8 no consent now, WP-12 stays Blocked; Q9 GATE-01
stays parked and becomes the first package of Beta preparation (B-16); Q10 LS-02
Reko branch to be finished and merged with review and package gate.

## Alternatives considered

- **Leave ADR-0178 as the only record:** rejected; the 29 November answers
  sharpen B-05, B-18 and B-08 (rejection reason, `latest` rule) and should be
  citable. ADR-0178 is not superseded: it keeps the definition of Beta.
- **Reopen the catalogue:** rejected; the owner accepted it unchanged.

## Consequences

- REL-01 cells B-01, B-05, B-06, B-08, B-11 and B-18 cite this ADR.
- No decision here authorises bus or device writes, a release, a Beta start or a
  deployment. Tagging `0.1.0-beta.1` still needs the Must cells of REL-01 to
  hold and an explicit owner release.
- Reopen conditions are listed in OWN-01 (new evidence or a new owner decision).
