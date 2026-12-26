@echo off
setlocal
cd /d "%~dp0" || exit /b 1
set "CARGO_HOME=%CD%\.build\cargo"
set "TEMP=%CD%\.build\tmp"
set "TMP=%TEMP%"
if not defined RUSTFLAGS if not defined CARGO_ENCODED_RUSTFLAGS set "CARGO_ENCODED_RUSTFLAGS=--remap-path-prefix=%CD%=PINKPEEK"
if not exist "%TEMP%" mkdir "%TEMP%"
cargo test --locked || exit /b 1
cargo build --release --locked || exit /b 1
target\release\PINKPEEK.exe --smoke || exit /b 1
copy /y "target\release\PINKPEEK.exe" "PINKPEEK.exe" >nul || exit /b 1
tar.exe -a -c -f PINKPEEK-portable.zip PINKPEEK.exe README.md assets/Nunito-LICENSE.txt assets/Rounded-JP-LICENSE.txt assets/QuickRes-LICENSE.txt || exit /b 1
echo Built PINKPEEK.exe and PINKPEEK-portable.zip
endlocal
