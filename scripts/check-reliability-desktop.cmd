@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
cargo build --offline -j 2 -p horizon-core --features reliability-tests --bin horizon-fixture --bin horizon-inference-worker
if errorlevel 1 exit /b 1
cargo build --offline -j 2 -p horizon-desktop --features custom-protocol,reliability-tests
