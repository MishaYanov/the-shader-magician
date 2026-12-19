# Game project hooks

Use Python 3.10+ and Git. On Windows put python on PATH. On macOS and Linux use python3.

Open the game folder as a trusted Codex project. Use Review hooks or /hooks to review the commands and the Python script. Hook trust belongs to each user.

- SessionStart shows the design agenda and a short Git snapshot.
- PreToolUse denies patches outside the repo and protects Editor locks, recovery data, generated world assets, revision files and the asset catalog. Shell command matching is a best-effort guard for common write commands. It cannot intercept every script, tool or Editor action.
- PostToolUse gives feedback after patches and common shell writes. It checks project JSON, scene and catalog paths, and local design links.
- Stop runs the same checks. On failure it requests one follow-up, with a loop guard. These checks cannot verify gameplay.
- The Git pre-commit hook checks the index, including asset hashes and accidentally staged local files. Stage the complete game for its first commit. On a new checkout run git config --local core.hooksPath .agents/hooks and ensure pre-commit is executable on Unix.

From the project root run `python -B .agents/hooks/project_hooks.py check` for working files or `python -B .agents/hooks/project_hooks.py staged` for the index. Use `git hook run pre-commit` to test the actual Git hook.

The five private model directories under assets/models keep their GLBs outside Git. Both checks verify each local model against the catalog size and SHA-256 fingerprint. Staging these models fails validation. On a new checkout, restore them from your private asset library before running checks.
