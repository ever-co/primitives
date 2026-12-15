# Engineering rules

- Give each library one purpose, its own version, public API, example, tests and changelog.
- Keep primitives deterministic and portable. Pass clocks and identifiers in. No network, framework, product code or Node built-ins in a primitive. Maintain the spec and portable JSON vectors together.
- Declare each dependency and use only public package exports. Keep the graph acyclic.
- Never include credentials, tenant data, private notes or comparisons in a source file, test, public document or commit.
- Run `pnpm check` before proposing a change. Inspect generated API changes and the package tarball. Breaking changes require an upgrade note.
- Never publish to a public registry from this workspace.
