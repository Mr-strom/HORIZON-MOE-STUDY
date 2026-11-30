@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
cargo run --offline -j 2 -p horizon-cache-prototype --features latency-analysis --bin latency_analysis
