// Run with: node --test "scripts/release/*.test.mjs"

import assert from "node:assert/strict"
import { describe, it } from "node:test"

import { changeLines, releaseNotes } from "./release-notes.mjs"

describe("changeLines", () => {
  it("keeps feat and fix subjects, capitalised, with their PR numbers", () => {
    assert.deepEqual(
      changeLines([
        "feat: Tacticus Planner logo, Uninstall in the tray (#13)",
        "fix(tray): status line shows local time (#14)",
        "feat!: drop Windows 10 support (#15)",
      ]),
      [
        "- Tacticus Planner logo, Uninstall in the tray (#13)",
        "- Status line shows local time (#14)",
        "- Drop Windows 10 support (#15)",
      ],
    )
  })

  it("leaves out CI, docs, chores and dependency bumps", () => {
    assert.deepEqual(
      changeLines([
        "ci: release from the Actions tab (#10)",
        "docs: README sections (#8)",
        "chore: license under MIT (#5)",
        "build(deps): Bump sha2 (#3)",
        "fix(deps): bump tauri (#16)",
        "Merge branch 'main'",
      ]),
      [],
    )
  })
})

describe("releaseNotes", () => {
  it("links the comparison with the previous release", () => {
    const notes = releaseNotes({
      tag: "v0.2.0",
      previous: "v0.1.0",
      repository: "TacticusPlanner/tacticus-planner-link",
      subjects: ["feat: Uninstall in the tray (#13)", "ci: cache (#12)"],
    })
    assert.match(notes, /## What's new\n\n- Uninstall in the tray \(#13\)\n\n/)
    assert.match(notes, /## Install or update/)
    assert.match(
      notes,
      /\(https:\/\/github\.com\/TacticusPlanner\/tacticus-planner-link\/compare\/v0\.1\.0\.\.\.v0\.2\.0\)/,
    )
    assert.doesNotMatch(notes, /cache/)
  })

  it("says so when nothing player-facing changed, and links commits for a first release", () => {
    const notes = releaseNotes({
      tag: "v0.1.0",
      previous: "",
      repository: "o/r",
      subjects: ["ci: x"],
    })
    assert.match(notes, /Maintenance only/)
    assert.match(notes, /https:\/\/github\.com\/o\/r\/commits\/v0\.1\.0/)
  })
})
