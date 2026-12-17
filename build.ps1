# Build the daemon and the configuration window.
#
# SDL3 is compiled from source, so CMake is required. If CMake is not on PATH
# this script looks for the copy installed by `python -m pip install cmake`.
# The GUI is a Vue + Vite app under crates/gui/web, so Node.js and pnpm are
# needed at build time. End users still need neither.
$ErrorActionPreference = "Stop"
Push-Location $PSScriptRoot
try {
    function Find-Cmake {
        $cmd = Get-Command cmake -ErrorAction SilentlyContinue
        if ($cmd) { return $cmd.Source }
        if ($env:CMAKE -and (Test-Path $env:CMAKE)) { return $env:CMAKE }

        $pipCmake = $null
        try {
            $pipCmake = & python -c "import cmake, os; print(os.path.join(os.path.dirname(cmake.__file__), 'data', 'bin', 'cmake.exe'))" 2>$null
        } catch { }
        if ($pipCmake -and (Test-Path $pipCmake)) { return $pipCmake }

        $globs = @(
            (Join-Path $env:APPDATA "Python\*\site-packages\cmake\data\bin\cmake.exe"),
            (Join-Path $env:LOCALAPPDATA "Python\*\site-packages\cmake\data\bin\cmake.exe"),
            (Join-Path $env:LOCALAPPDATA "Programs\Python\*\Lib\site-packages\cmake\data\bin\cmake.exe")
        )
        foreach ($g in $globs) {
            $hit = Get-ChildItem $g -ErrorAction SilentlyContinue | Select-Object -First 1
            if ($hit) { return $hit.FullName }
        }
        return $null
    }

    $cmake = Find-Cmake
    if (-not $cmake) {
        Write-Error "CMake not found. Install it with: python -m pip install cmake"
    }

    $env:CMAKE = $cmake
    $env:PATH = (Split-Path $cmake) + ";" + $env:PATH
    Write-Host "Using cmake: $cmake"

    # Build the Vue frontend first; Tauri embeds crates/gui/web/dist into the
    # release executable at compile time.
    if (-not (Get-Command node -ErrorAction SilentlyContinue) -or -not (Get-Command pnpm -ErrorAction SilentlyContinue)) {
        Write-Error "Node.js and pnpm are required to build the GUI frontend. Install Node.js 22+ and pnpm, then rerun .\build.ps1."
    }
    Push-Location (Join-Path $PSScriptRoot "crates\gui\web")
    try {
        Write-Host "Building frontend (crates\gui\web)..."
        pnpm install --frozen-lockfile
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        pnpm build
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    } finally {
        Pop-Location
    }

    cargo build --release -p cool-gamepad-daemon -p cool-gamepad
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    # Sandboxed workspaces (and some corporate profiles) inherit a "Low"
    # mandatory integrity label on new files. Windows UIPI drops SendInput
    # from a Low process to normal Medium-integrity applications, which would
    # make the mapper silently do nothing. Raise each exe to Medium only when
    # it inherited Low; elevated runs are unaffected.
    foreach ($name in @("cool-gamepad.exe", "cool-gamepad-daemon.exe")) {
        $exe = Join-Path $PSScriptRoot "target\release\$name"
        if (Test-Path $exe) {
            try {
                $acl = (icacls $exe 2>$null | Out-String)
                if ($acl -match 'Low Mandatory Level') {
                    icacls $exe /setintegritylevel Medium 2>$null | Out-Null
                    Write-Host "Raised output integrity label: $name Low -> Medium (required for SendInput)"
                }
            } catch {
                Write-Warning "Could not adjust the integrity label of ${name}: $_"
            }
        }
    }

    Write-Host ""
    Write-Host "Built:"
    Write-Host "  target\release\cool-gamepad-daemon.exe  (background mapper)"
    Write-Host "  target\release\cool-gamepad.exe         (configuration window)"
    Write-Host ""
    Write-Host "Run the daemon once, then open the configuration window. Enable"
    Write-Host "autostart in Settings, or run:"
    Write-Host "  target\release\cool-gamepad-daemon.exe --install-autostart"
} finally {
    Pop-Location
}
