# Contributing guide

## Branching Model

- **`main`** — Stable branch. Updated by merging tested changes from `dev`.
- **`dev`** — Active integration branch. **All feature and fix PRs must target `dev`.**
- **`feat/<name>` / `fix/<name>` / `docs/<name>`** — Short-lived branches created off `dev` for individual tasks.

## Step-by-Step Workflow

### 1. Start from an up-to-date `dev`

```bash
git checkout dev
git pull origin dev
```

### 2. Create a new branch

```bash
git checkout -b feat/short-description
# or
git checkout -b fix/short-description
```

### 3. Implement your changes and run local checks

Run the same checks enforced by [CI](.github/workflows/ci.yml) before committing:

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -W clippy::pedantic -D warnings
cargo test --workspace
```

### 4. Make atomic, Conventional Commits

Use [Conventional Commits](https://www.conventionalcommits.org/) (`feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `style:`, `chore:`, `ci:`):

```bash
git add <files>
git commit -m "feat: add short description"
```

### 5. Push your branch

```bash
git push -u origin feat/short-description
```

### 6. Open a Pull Request to `dev`

- Open a PR on GitHub (or with `gh pr create --base dev`).
- **Make sure the base branch is `dev`**, not `main`.
- Include a short summary of what changed and why, and link any related issue (e.g., `Closes #12`).
- Wait for all CI checks (`Format`, `Clippy`, `Test`) to pass and address any review comments.

### 7. Clean up after merging

```bash
git checkout dev
git pull origin dev
git branch -d feat/short-description
```

## Keeping Your Branch Up to Date

If `dev` moves ahead while you are still working on your branch:

```bash
git fetch origin
git merge origin/dev
# Resolve any conflicts, re-run the local checks, then:
git push
```
