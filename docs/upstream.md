# Upstream history and commit hashes

This repository is a fork, and its prose cites earlier work by commit hash:
`(upstream 0b35b7f)`, `From fxceless fork c36971b2`, and so on. Those hashes
belong to the historical upstream repository, which is archived separately and
is not linked from here. They are kept exactly as written so that a citation
can still be followed by anyone who has the archive; no hash names a file or a
revision in this tree.

The same goes for the bare issue and pull-request numbers in `docs/` (for
example `#1103`, `#609`, `#479`): they are references into that archive, not
links, and they are cited without an owner, a repository or a URL.

Two checks keep this honest, both run by CI and by the pre-commit hook:

- `cargo xtask identity` refuses a tracked file or path that carries the
  archived project's name, its owner, or a link to a mod this project does not
  ship. It has no exemption list, so a citation has to name a hash and a bare
  number rather than a brand.
- `cargo xtask policy` (see `docs/asset-policy.md`) keeps the repository
  text-only, whatever the citation.
