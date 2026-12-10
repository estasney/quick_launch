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