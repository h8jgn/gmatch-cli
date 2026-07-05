# gmatch-cli

`gmatch` matches relative paths against glob patterns after expanding
`{a,b}` brace groups. It began as a filter for ssh config trees, where the
question is usually "which files under this directory look like a config or
a known_hosts entry", so the rules stay close to what a shell would do with
the same pattern.

## Behaviour notes

- Braces expand before matching, and nesting works: `{a,b{1,2}}`.
- `*` stays inside one path segment; `**` matches zero or more segments.
- `?` matches a single character.
- `[a-f0-9]` matches a class, `[!0-9]` negates it.
- Paths are compared as `/`-separated relative strings; `--root` only decides
  where the walk starts.
- Results are sorted and de-duplicated, so overlapping patterns print once.
- Exit codes: `0` some match, `1` no match, `2` bad pattern or I/O error.

## Usage

gmatch 'ssh/**/config*' --root ~/.ssh

gmatch 'src/**/*.{rs,toml}' --root . --count

## Caveats

- No escaping yet: a literal `{` or `[` cannot be expressed.
- Symlinks are skipped rather than followed.
- Brace variants are capped so expansion cannot explode.

## Tests

cargo test
