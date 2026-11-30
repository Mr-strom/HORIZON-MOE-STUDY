@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
cargo test --offline -j 2 -p horizon-cache-prototype --features file-latency,validation-study
if errorlevel 1 exit /b 1
cargo build --offline -j 2 -p horizon-cache-prototype --features file-latency --bin file_latency
