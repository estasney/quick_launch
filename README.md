# About

Launch a GUI that reads a configurable directory, scans for executable files and presents these as buttons

## Windows

Files with the extensions `exe`, `cmd`, `bat`, `com` and `ps1` show as buttons.
A `ps1` file runs in PowerShell 7 (`pwsh`) if it is installed, otherwise in Windows PowerShell.
The other files run in `cmd`.
The default script directory is `%LOCALAPPDATA%\quick_launch`.

## Releases

GitHub Actions builds the Linux binary and the Windows exe for each pull request and each push to `master`.
A pushed tag that starts with `v` also publishes a GitHub release with both files:

```bash
git tag v0.4.0
git push origin v0.4.0
```

## Desktop

To create and install a .desktop file, run:

```bash
cargo make gen-desktop
```