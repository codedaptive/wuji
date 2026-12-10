# 0059: a remote behind or diverged from the local origin is refused, not stuck

- Date: 2026-12-08
- Decided by: creator #11192 (codeteam-jj's first publish failed), Orc-Wuji's diagnosis (#27545) and
  recommendation (#11193), for release 0.9.3. The forms below are Designer-Wuji's, written while Bob is away.
- Spec changed:
  - SPEC-land 04: a refused push judges the remote's value against the expected one: OriginMoved only when the
    remote contains it; RemoteBehind and RemoteDiverged otherwise, each moving nothing; `catch_up` pushes a
    remote that is behind.
  - SPEC-cli 06: publish's two new refusals and `--catch-up`; a protected ref's refusal printed plainly.
  - 2026-12-09: SPEC-land 11 and SPEC-cli 06 and 08, publish-hotfix's judging and `--catch-up` (below).
  - 2026-12-09: SPEC-land 04, 10 and 11 and SPEC-cli 06, the recorded forms as built (below).

## Why
- **Every team's first push after the switch can hit it.** codeteam-jj's remote main (0154bf4e) was an ancestor
  of its local main (fb55a1d4), because jj-era landings never pushed. The push leased at the local value was
  refused, and publish read that as OriginMoved. It then fast-forwarded the local origin "to the remote", which
  was a rewind, and the op log refused it as Protected. The landing could go neither forward nor back.
- **OriginMoved was written for a remote that moved ahead.** Fetching and fast-forwarding is right only when the
  remote contains the expected commit. Behind and diverged are other cases, and each now has its own answer.
- **Publish never pushes commits nobody chose to push.** A remote behind the local origin may be behind on
  purpose: a gated line whose pushes come from a checker's clone. So publish refuses. Orc's suggested next step,
  a plain `git push`, would be refused by Wuji's own guard, whose pre-push lets the origin branch move only under
  a Wuji intent. So the choice is made in Wuji: `ccwuji publish --catch-up` pushes the unpushed commits with the
  batch, under publish's own intent, leasing at the remote's value. The commits it carries are already on the
  local origin, each moved there under the guard's evidence check.
- **A diverged remote is a person's call.** Wuji moves origin only forward and never force-pushes, so it names
  both commits and moves nothing.
- **Refined 2026-12-09: publish-hotfix judges its remote too, with its own `catch_up`** (Coord-land #11785 for
  land's order after 0.9.3, Orc #11781; SPEC-land 11 "Step 1", SPEC-cli 06's publish-hotfix row). Today a hotfix
  whose push is refused fetches the remote and fast-forwards the local origin to it. With a remote behind, that
  is a rewind, and the op log refuses it (land catch_up_origin.rs:33-47), which is the stuck state this ADR
  removed from publish. So a hotfix judges `found` against O as publish judges it against expected, with publish's
  names: RemoteBehind (absent included), RemoteDiverged, and OriginMoved only when the remote contains O.
  Coord-land proposed no `catch_up` for a hotfix. Taken instead: publish-hotfix takes `--catch-up` with publish's
  meaning. Publish's catch-up cannot serve a hotfix, since with no landing in flight publish answers
  NothingToPublish without reading the remote (land publish_with_gate.rs:20). Without it, a hotfix meeting a
  remote behind could reach the remote only after the next batch publishes, and a hotfix is the publish that
  cannot wait. The choice stays explicit, as here: nothing is pushed that nobody chose to push.
- **Refined 2026-12-09: the recorded forms, as land built them** (Coord-land #11835). A push not recorded (SPEC-land
  04) and the hotfix's judging come through two new entry points beside the old ones, so cli's matches on
  PublishError and on the hotfix's answer still build until cli moves:
  - publish_with_push_judged_recorded answers `Result<PublishJudged, PublishRecordedError>`, where
    PublishRecordedError is `Publish(PublishError)` or `PushNotRecorded {op_id, pushed}`;
  - publish_hotfix_recorded answers `Result<HotfixJudged, PublishRecordedError>`.
  Once cli calls them, publish_with_push_judged and publish_hotfix_checked have no caller and go. The recorded
  forms keep their names, as the settling forms keep theirs (ADR 0066), so cli is not changed twice. SPEC-land 04
  called PushNotRecorded a PublishError arm (Coord-land #11785). As built it is PublishRecordedError's, and an arm
  added to PublishError would have broken cli's build from land's lane. Taken as Coord-land picked: a repeat that fails to
  close an intent an earlier run left open answers the op log's error, not PushNotRecorded, since that run pushed
  nothing. "Nothing is pushed, fetched or moved" now reads "fetched into the origin", since judging fetches into
  `refs/wuji/fetched`.
- **The Protected refusal said nothing useful.** cli printed every op-log refusal but git's as "the op log could
  not be read or written", which hid the cause here. A protected ref's refusal now names the ref, who protects
  it and the move it refused.
