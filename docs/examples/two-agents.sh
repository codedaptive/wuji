#!/bin/sh
# A harness for two agents on one repository, driving Wuji's seven agent verbs.
# Needs git and ccwuji 0.9.4 or later. It works in a new temporary folder and touches nothing else.
set -eu
cd "$(mktemp -d)"; echo "working in $PWD"
git init -q --bare origin.git && git init -q -b main repo && cd repo && git remote add origin ../origin.git
mkdir src docs && echo "hello" > src/app.txt && echo "notes" > docs/notes.txt
git add . && git commit -qm start && git push -q origin main && git branch integration
ccwuji init --actor harness --origin main --integration integration --remote origin --zone app=. --require-none
ccwuji folder zone app ../zone --actor harness
ccwuji folder request app alice ../alice --paths src --actor harness   # one folder per agent
ccwuji folder request app bob ../bob --paths src --actor harness
alice() { (cd ../alice && ccwuji "$@"); }   # what alice's agent runs, inside its folder
bob() { (cd ../bob && ccwuji "$@"); }
alice status
echo "alice was here" > ../alice/src/app.txt && alice save "alice: greet"
echo "alice fixed this" >> ../alice/src/app.txt && alice absorb   # the fix goes into her own commit
alice join                                                        # the zone takes alice's work
echo "bob was here" > ../bob/src/app.txt && bob save "bob: greet"
echo "scratch" > ../bob/src/scratch.txt && bob save "bob: a mistake" && bob undo
rm ../bob/src/scratch.txt
bob need docs                                       # a path outside bob's own, recorded as a gap
bob join || true                                    # both changed src/app.txt: a conflict, exit 1
bob resolve || true                                 # writes both sides into the file, with markers, exit 1
printf 'alice was here\nalice fixed this\nbob was here\n' > ../bob/src/app.txt
bob resolve                                         # bob's agent fixed the file; resolve carries on
bob join
squash=$(ccwuji squash app --actor harness | sed -n 's/.*: commit \([0-9a-f]*\)$/\1/p')   # one commit for the zone
ccwuji would-merge "$squash" --actor harness && ccwuji land "$squash" --actor harness
ccwuji publish --actor harness                      # after the integration tests pass; main moves forward
git log --oneline -3 main
