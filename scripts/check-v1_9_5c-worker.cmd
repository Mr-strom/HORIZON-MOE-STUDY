@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
cargo test --offline -j 2 --manifest-path artifacts\v1_9_5c\worker\Cargo.toml
if errorlevel 1 exit /b 1
cargo build --offline -j 2 --manifest-path artifacts\v1_9_5c\worker\Cargo.toml
if errorlevel 1 exit /b 1
cargo test --offline --release -j 2 --manifest-path artifacts\v1_9_5c\worker\Cargo.toml
if errorlevel 1 exit /b 1
cargo build --offline --release -j 2 --manifest-path artifacts\v1_9_5c\worker\Cargo.toml
exit /b %errorlevel%
