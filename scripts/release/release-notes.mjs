#!/usr/bin/env node

// Writes the player-facing notes for a Link release: the feat/fix commits since the previous tag
// (squash-merge subjects, so one line per PR) plus how to install or update. CI, docs, chores and
// dependency bumps stay out; GitHub's generated list showed all of them.
//   TAG=v0.2.0 PREVIOUS=v0.1.0 SHA=<commit> node scripts/release/release-notes.mjs > notes.md

import { spawnSync } from "node:child_process"
import { pathToFileURL } from "node:url"

const PLAYER_FACING = /^(feat|fix)(\([^)]*\))?!?:\s*(.+)$/

/** The player-facing lines from commit subjects, newest first as git lists them. */
export function changeLines(subjects) {
  return subjects
    .map((subject) => PLAYER_FACING.exec(subject.trim()))
    .filter((match) => match && !/^\(deps/.test(match[2] ?? ""))
    .map((match) => {
      const text = match[3].trim()
      return `- ${text.charAt(0).toUpperCase()}${text.slice(1)}`
    })
}

/** The release body in Markdown. */
export function releaseNotes({ tag, previous, repository, subjects }) {
  const lines = changeLines(subjects)
  const changes = lines.length
    ? lines.join("\n")
    : "- Maintenance only: no changes you'll notice."
  const compare = previous
    ? `https://github.com/${repository}/compare/${previous}...${tag}`
    : `https://github.com/${repository}/commits/${tag}`
  return `## What's new

${changes}

## Install or update

Download the \`.exe\` installer below and run it. It installs for your Windows user only, without admin rights, and updates an existing Link in place. Until releases are code-signed, Windows may warn about an unknown publisher: choose **More info**, then **Run anyway**.

[All changes](${compare})
`
}

function commitSubjects(previous, sha) {
  const range = previous ? `${previous}..${sha}` : sha
  const result = spawnSync("git", ["log", "--format=%s", range], {
    encoding: "utf8",
  })
  if (result.status !== 0) {
    throw new Error(`git log failed: ${result.stderr.trim()}`)
  }
  return result.stdout.split("\n").filter(Boolean)
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const { TAG, PREVIOUS = "", SHA, GITHUB_REPOSITORY } = process.env
  process.stdout.write(
    releaseNotes({
      tag: TAG,
      previous: PREVIOUS,
      repository: GITHUB_REPOSITORY ?? "TacticusPlanner/tacticus-planner-link",
      subjects: commitSubjects(PREVIOUS, SHA ?? TAG),
    }),
  )
}
