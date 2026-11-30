@echo off
call "C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul
if errorlevel 1 exit /b 1
cargo test --offline -j 2 -p horizon-cache-prototype --features real-moe-study,native-seam,file-latency,validation-study -- --test-threads=1
if errorlevel 1 exit /b 1
cargo build --offline -j 2 -p horizon-cache-prototype --features real-moe-study --bin real_moe
exit /b %errorlevel%
