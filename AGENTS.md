# Repository instructions

## Commits

- Follow the commit conventions in [CONTRIBUTING.md](CONTRIBUTING.md#commit-conventions).
- Use English Conventional Commit messages, for example `fix(openapi): preserve path parameters`.
- Keep each commit focused on one logical change. Include related tests and documentation.
- Before committing, inspect `git status` and the staged diff. Stage only files belonging to the task.
- Never commit credentials, private collection data, local databases, build output, or personal configuration.
- Run relevant checks and report failures or checks that could not run. Do not hide existing failures.
- Preserve other people's changes. Do not amend published commits, rewrite shared history, or push without authorization.

## Person-neutral repository

- Keep product UI, documentation, package metadata, and installation identifiers independent of individual names and accounts.
- Use generic example identities and reserved domains in fixtures. Keep required third-party copyright and license notices intact.

## AI-assisted development

### Start with the existing state

- Read this file and the relevant part of `CONTRIBUTING.md` before changing repository policy or release workflows.
- Run `git status --short` before editing. Treat every existing modification as user work: inspect it, preserve it, and do not reset, overwrite, stage, or reformat it unless the task explicitly includes it.
- Search for the requested behavior before implementing it. Check current call sites, state, messages, translations, and tests so an existing feature is refined instead of duplicated.
- Make the smallest coherent change that fixes the observed issue. Avoid broad cleanup, speculative refactors, and new dependencies in a focused task.

### Put changes in the right layer

- Keep rendering in `src/ui`, view/session state in `src/state`, message handling and orchestration in `src/app`, domain rules in `src/domain`, and reusable infrastructure in the matching workspace crate.
- Keep network, persistence, and domain behavior out of UI rendering code. Send user actions through the existing message/update flow.
- Treat imports, exports, serialized models, SQLite data, and collection files as compatibility surfaces. Preserve existing user data and formats; use an explicit migration when a schema change requires one.
- Do not place real API credentials, private collections, or user-specific data in fixtures, examples, logs, or screenshots committed to the repo.

### UI changes

- Before changing a shared widget, use `rg` to find every caller and inspect the screens it affects. For example, request and response panes reuse tab components; a request-only task should not silently restyle the response pane.
- Reuse `Tokens`, `Palette`, and the spacing and control-size constants in `src/ui/theme.rs`. Avoid one-off colors and dimensions when the value belongs to the shared design system. Check both light and dark FetchRelay themes when changing shared colors.
- Use the existing `tr(...)`/`src/ui/i18n.rs` path for visible text. Add English and Spanish strings together.
- For visual parity work, compare the supplied reference and FetchRelay at the same theme, scale, and relevant pane size. Write down the concrete mismatch before editing; do not claim pixel-level parity unless the app was actually inspected at that size.
- Keep visual-only changes in presentation code. If an apparent UI defect is caused by response or request data, correct the data/state representation too instead of hiding it with styling.

### Rust changes and validation

- Follow the workspace edition, lints, and formatting. `unsafe` is forbidden. Prefer existing crates and patterns over adding dependencies or parallel abstractions.
- Validate only what the change needs. Start with `git diff --check`; when formatting or behavioral verification is requested, use the narrowest relevant formatter, package check, or test before considering a workspace-wide run.
- Check whether the required Rust tools are available before promising a build or test result. Report exactly what ran and what could not run; never describe an unbuilt change as compiled or verified.
- Before finishing, review the complete diff and `git status --short`. Confirm unrelated modifications remain untouched and report any shared-screen effects or remaining limitations.
- Distinguish source changes from rebuilding, installing, or launching the desktop app. Claim an app update only after that operation actually succeeds.
