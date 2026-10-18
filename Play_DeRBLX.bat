@echo off
setlocal
cd /d "%~dp0"
title DeRBLX One-Click Place Player (.rbxl / .rbxlx)

echo ============================================================================
echo   DeRBLX One-Click Player (.rbxl / .rbxlx)
echo   - Tip: Drag and drop any .rbxl or .rbxlx file onto Play_DeRBLX.bat,
echo          or click "OPEN .RBXL/.RBXLX" / "PLACES" inside the player window!
echo ============================================================================

if not "%~1"=="" (
    echo Loading and playing "%~1"...
    if exist "target\release\derblx.exe" (
        "target\release\derblx.exe" "%~1"
    ) else if exist "target\debug\derblx.exe" (
        "target\debug\derblx.exe" "%~1"
    ) else (
        cargo run -- "%~1"
    )
    goto :eof
)

if exist "target\release\derblx.exe" (
    "target\release\derblx.exe" --launcher
) else if exist "target\debug\derblx.exe" (
    "target\debug\derblx.exe" --launcher
) else (
    cargo run -- --launcher
)
