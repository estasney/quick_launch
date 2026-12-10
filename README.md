# About

Launch a GUI that reads a configurable directory, scans for executable files and presents these as buttons

## Windows

Files with the extensions `exe`, `cmd`, `bat`, `com` and `ps1` show as buttons.
A `ps1` file runs in PowerShell 7 (`pwsh`) if it is installed, otherwise in Windows PowerShell.
The other files run in `cmd`.
The default script directory is `%USERPROFILE%\quick_launch`.

Windows PowerShell blocks `ps1` files by default. The app does not bypass that policy.
Run this command one time to permit local scripts:

```powershell
Set-ExecutionPolicy -Scope CurrentUser RemoteSigned
```

## Releases

GitHub Actions builds the Linux binary and the Windows exe for each pull request and each push to `master`.

A merged pull request that changes the app publishes a GitHub release with both files.
The label on the pull request selects the version bump:

| Label               | Example        |
|---------------------|----------------|
| `major`             | 0.3.0 to 1.0.0 |
| `minor`             | 0.3.0 to 0.4.0 |
| `patch` or no label | 0.3.0 to 0.3.1 |

The workflow commits the new version to `master` and tags the commit.
A pull request that changes only the README or a workflow publishes nothing.

## Desktop

To create and install a .desktop file, run:

```bash
cargo make gen-desktop
```