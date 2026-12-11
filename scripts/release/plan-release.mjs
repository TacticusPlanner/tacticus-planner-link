// Decides what a Release workflow run ships. Pure: every fact about the repository comes from
// the `repo` argument, so the rules are unit-tested without git (see plan-release.test.mjs).
// Adapted from tacticus-planner-apps and tacticus-planner-api, without their release branches and
// four-part hotfix tags: Cargo and Windows installers need a three-part version, and Link ships a
// fix as the next patch from main.

const VERSION_TAG = /^v(\d+)\.(\d+)\.(\d+)$/
const BUMPS = ["major", "minor", "patch"]

export class ReleaseError extends Error {
  name = "ReleaseError"
}

/** Parses a strict vX.Y.Z tag, or returns null for anything else. */
export function parseVersion(tag) {
  const match = VERSION_TAG.exec(tag)
  if (!match) {
    return null
  }
  const [major, minor, patch] = match.slice(1, 4).map(Number)
  return { major, minor, patch }
}

export function compareVersions(a, b) {
  return a.major - b.major || a.minor - b.minor || a.patch - b.patch
}

/**
 * Returns the highest version tag for which `filter(version, tag)` is true, or "" when none is.
 */
export function latestTag(tags, filter = () => true) {
  let best = ""
  let bestVersion = null
  for (const tag of tags) {
    const version = parseVersion(tag)
    if (
      version &&
      filter(version, tag) &&
      (!bestVersion || compareVersions(version, bestVersion) > 0)
    ) {
      best = tag
      bestVersion = version
    }
  }
  return best
}

/**
 * Plans a release: tags a commit on main (its head unless `commit` is given) as the next version.
 *
 * @param {{ bump: "major" | "minor" | "patch", refName: string, commit?: string }} inputs
 * @param {{
 *   head(): string,
 *   resolveCommit(ref: string): string | null,
 *   isAncestor(ancestor: string, descendant: string): boolean,
 *   tags(): string[],
 *   tagsAt(sha: string): string[],
 *   releaseExists(tag: string): boolean,
 * }} repo
 * @returns {{ tag: string, version: string, previous: string, sha: string, resume: boolean }}
 */
export function planRelease({ bump, refName, commit = "" }, repo) {
  if (!BUMPS.includes(bump)) {
    throw new ReleaseError(`Unknown bump "${bump}".`)
  }
  if (refName !== "main") {
    throw new ReleaseError("Run releases from main.")
  }
  const tags = repo.tags()
  const sha = resolveTarget(commit, repo, tags)

  // An earlier run pushed the tag but did not publish the release (for example the installer
  // build failed): finish that one instead of cutting a new version.
  const existing = repo.tagsAt(sha).find((tag) => parseVersion(tag))
  if (existing) {
    if (repo.releaseExists(existing)) {
      throw new ReleaseError(`${sha} is already released as ${existing}.`)
    }
    const version = parseVersion(existing)
    const previous = latestTag(tags, (v) => compareVersions(v, version) < 0)
    return {
      tag: existing,
      version: existing.slice(1),
      previous,
      sha,
      resume: true,
    }
  }

  const previous = latestTag(tags)
  if (bump === "patch" && !previous) {
    throw new ReleaseError(
      "Nothing to patch yet; run a minor or major release first.",
    )
  }
  // With no tags yet, count from 0.0.0: the first minor release is v0.1.0.
  const last = previous
    ? parseVersion(previous)
    : { major: 0, minor: 0, patch: 0 }
  const { major, minor, patch } = nextVersion(bump, last)
  const version = `${major}.${minor}.${patch}`
  return { tag: `v${version}`, version, previous, sha, resume: false }
}

// An older commit on main can be released instead of its head.
function resolveTarget(commit, repo, tags) {
  if (!commit) {
    return repo.head()
  }
  const sha = repo.resolveCommit(commit)
  if (!sha) {
    throw new ReleaseError(`${commit} is not a commit in this repository.`)
  }
  if (!repo.isAncestor(sha, repo.head())) {
    throw new ReleaseError(`${commit} is not on main.`)
  }
  const lastRelease = latestTag(tags, (_, tag) =>
    repo.isAncestor(tag, repo.head()),
  )
  if (lastRelease && !repo.isAncestor(lastRelease, sha)) {
    throw new ReleaseError(
      `${commit} predates ${lastRelease}; pick a commit after the last release.`,
    )
  }
  return sha
}

function nextVersion(bump, last) {
  switch (bump) {
    case "major":
      return { major: last.major + 1, minor: 0, patch: 0 }
    case "minor":
      return { major: last.major, minor: last.minor + 1, patch: 0 }
    default:
      return { major: last.major, minor: last.minor, patch: last.patch + 1 }
  }
}
