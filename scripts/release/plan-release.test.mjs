// Run with: node --test "scripts/release/*.test.mjs"

import assert from "node:assert/strict"
import { describe, it } from "node:test"

import {
  ReleaseError,
  latestTag,
  parseVersion,
  planRelease,
} from "./plan-release.mjs"

/**
 * A fake repository: `commits` is the history of main, oldest first, so a commit is an ancestor
 * of every commit after it. `tags` maps tag name to commit.
 */
function fakeRepo({
  commits = ["c1", "c2", "c3"],
  tags = {},
  releases = Object.keys(tags),
} = {}) {
  const index = (ref) => commits.indexOf(tags[ref] ?? ref)
  return {
    head: () => commits.at(-1),
    resolveCommit: (ref) => (commits.includes(ref) ? ref : null),
    isAncestor: (a, b) => index(a) !== -1 && index(a) <= index(b),
    tags: () => Object.keys(tags),
    tagsAt: (sha) => Object.keys(tags).filter((tag) => tags[tag] === sha),
    releaseExists: (tag) => releases.includes(tag),
  }
}

const plan = (inputs, repo = fakeRepo()) =>
  planRelease({ refName: "main", ...inputs }, repo)

const rejects = (inputs, repo, message) =>
  assert.throws(() => plan(inputs, repo), {
    name: "ReleaseError",
    message,
  })

describe("parseVersion", () => {
  it("accepts only strict vX.Y.Z tags", () => {
    assert.deepEqual(parseVersion("v1.12.3"), { major: 1, minor: 12, patch: 3 })
    for (const tag of ["1.2.3", "v1.2", "v1.2.3-rc.1", "v1.2.3.4", "release"]) {
      assert.equal(parseVersion(tag), null, tag)
    }
  })
})

describe("latestTag", () => {
  it("compares numerically, not as text", () => {
    assert.equal(latestTag(["v0.9.0", "v0.10.0", "v0.2.0"]), "v0.10.0")
  })

  it("ignores tags that are not versions", () => {
    assert.equal(latestTag(["v2.0.0-rc.1", "nightly", "v0.1.0"]), "v0.1.0")
  })

  it("returns an empty string when nothing matches", () => {
    assert.equal(latestTag([]), "")
  })
})

describe("planRelease: first release", () => {
  it("minor gives v0.1.0", () => {
    assert.deepEqual(plan({ bump: "minor" }), {
      tag: "v0.1.0",
      version: "0.1.0",
      previous: "",
      sha: "c3",
      resume: false,
    })
  })

  it("major gives v1.0.0", () => {
    assert.equal(plan({ bump: "major" }).tag, "v1.0.0")
  })

  it("patch has nothing to patch", () => {
    rejects(
      { bump: "patch" },
      fakeRepo(),
      "Nothing to patch yet; run a minor or major release first.",
    )
  })
})

describe("planRelease: later releases", () => {
  const repo = () =>
    fakeRepo({
      commits: ["c1", "c2", "c3", "c4", "c5"],
      tags: { "v0.1.0": "c1", "v0.1.1": "c2" },
    })

  it("patch counts up from the newest tag", () => {
    assert.deepEqual(plan({ bump: "patch" }, repo()), {
      tag: "v0.1.2",
      version: "0.1.2",
      previous: "v0.1.1",
      sha: "c5",
      resume: false,
    })
  })

  it("minor resets the patch", () => {
    assert.equal(plan({ bump: "minor" }, repo()).tag, "v0.2.0")
  })

  it("major resets minor and patch", () => {
    assert.equal(plan({ bump: "major" }, repo()).tag, "v1.0.0")
  })

  it("must run from main", () => {
    rejects(
      { bump: "minor", refName: "feature/x" },
      repo(),
      "Run releases from main.",
    )
  })
})

describe("planRelease: releasing an older commit", () => {
  const repo = () =>
    fakeRepo({
      commits: ["c1", "c2", "c3", "c4", "c5"],
      tags: { "v0.1.0": "c2" },
    })

  it("ships the given commit instead of the head of main", () => {
    const result = plan({ bump: "minor", commit: "c4" }, repo())
    assert.equal(result.sha, "c4")
    assert.equal(result.tag, "v0.2.0")
  })

  it("refuses an unknown commit", () => {
    rejects(
      { bump: "minor", commit: "nope" },
      repo(),
      "nope is not a commit in this repository.",
    )
  })

  it("refuses a commit that is not on main", () => {
    const branched = repo()
    branched.resolveCommit = (ref) => ref
    rejects({ bump: "minor", commit: "side" }, branched, "side is not on main.")
  })

  it("refuses a commit from before the last release", () => {
    rejects(
      { bump: "minor", commit: "c1" },
      repo(),
      "c1 predates v0.1.0; pick a commit after the last release.",
    )
  })
})

describe("planRelease: rerun after the tag was pushed", () => {
  it("resumes a tag that has no GitHub release yet", () => {
    const repo = fakeRepo({
      tags: { "v0.1.0": "c1", "v0.1.1": "c2", "v0.2.0": "c3" },
      releases: ["v0.1.0", "v0.1.1"],
    })
    assert.deepEqual(plan({ bump: "minor" }, repo), {
      tag: "v0.2.0",
      version: "0.2.0",
      previous: "v0.1.1",
      sha: "c3",
      resume: true,
    })
  })

  it("resumes the first release with no previous tag", () => {
    const repo = fakeRepo({ tags: { "v0.1.0": "c3" }, releases: [] })
    const result = plan({ bump: "minor" }, repo)
    assert.equal(result.resume, true)
    assert.equal(result.previous, "")
  })

  it("refuses a commit that is already released", () => {
    rejects(
      { bump: "minor" },
      fakeRepo({ tags: { "v0.1.0": "c3" } }),
      "c3 is already released as v0.1.0.",
    )
  })
})

describe("planRelease: inputs", () => {
  it("rejects an unknown bump", () => {
    assert.throws(() => plan({ bump: "hotfix" }), ReleaseError)
  })
})
