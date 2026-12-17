# Contributing

## Commit conventions

Use Conventional Commits with an English, imperative subject.

```text
type(scope): short description
```

The scope is optional. Prefer a recognizable area such as `ui`, `openapi`, `cli`, `nix`, or `scripts`. Keep the full subject around 72 characters or fewer. Do not end it with a period.

| Type | Use |
| --- | --- |
| `feat` | New user-facing capability |
| `fix` | Bug fix |
| `docs` | Documentation only |
| `refactor` | Internal restructuring without a behavior change |
| `test` | Test-only changes |
| `perf` | Performance improvement |
| `build` | Build system or dependency changes |
| `ci` | Continuous integration changes |
| `chore` | Repository maintenance |
| `style` | Formatting without a behavior change |
| `revert` | Revert a previous commit |

Examples

```text
feat(ui): add request preview tabs
fix(openapi): preserve path parameters
docs: document API flow examples
fix(storage)!: change the session format
```

For breaking changes, add `!` before the colon and a `BREAKING CHANGE:` footer explaining the impact and migration. Add a body when the reason or trade-offs are not clear from the subject.

## Before committing

1. Keep each commit focused on one logical change. Include its tests and documentation.
2. Review `git status`, `git diff`, and `git diff --cached`. Stage only the intended files.
3. Run relevant checks, such as `cargo fmt --all -- --check` and `cargo test --workspace --locked`. Record any existing failures or checks you could not run.
4. Check for credentials, private collections, local databases, generated build output, and personal configuration. Keep them out of commits.
5. Preserve unrelated changes. Coordinate before rewriting shared history or force-pushing.

Keep the product independent of individual identities. Use generic examples and project-level links. Preserve required copyright and license notices for third-party code and assets.

## Guía en español

Usa Conventional Commits en inglés, con un verbo en imperativo y un alcance opcional. Por ejemplo, `fix(ui): align request tabs`. Mantén el asunto cerca de 72 caracteres o menos, sin punto final.

Agrupa los cambios por objetivo e incluye sus pruebas y documentación. Revisa el diff preparado, evita incluir secretos o datos personales y comunica las pruebas que fallen o no se puedan ejecutar. Para cambios incompatibles usa `!` y explica la migración con `BREAKING CHANGE:`. Coordina cualquier reescritura del historial compartido.
